"""Phantom voice service.

POST /speak  {"text", "voice", "speed"} -> {"sample_rate", "audio_b64" (16-bit WAV), "duration", "words": [{word,start,end}]}
GET  /voices -> list of Kokoro voice ids
GET  /health

Speech comes from Kokoro-82M (ONNX, GPU). Word timings come from running
faster-whisper large-v3 over the generated audio, so captions land exactly
on the spoken words.
"""

from __future__ import annotations

import base64
import io
import os
import site
import threading
from pathlib import Path

# Make the pip-installed CUDA libraries visible to onnxruntime / ctranslate2.
for sp in site.getsitepackages():
    for sub in ("nvidia/cublas/lib", "nvidia/cudnn/lib"):
        p = Path(sp) / sub
        if p.is_dir():
            os.environ["LD_LIBRARY_PATH"] = f"{p}:{os.environ.get('LD_LIBRARY_PATH', '')}"

import ctypes  # noqa: E402

for sp in site.getsitepackages():
    for lib in sorted(Path(sp).glob("nvidia/*/lib/*.so*")):
        try:
            ctypes.CDLL(str(lib), mode=ctypes.RTLD_GLOBAL)
        except OSError:
            pass

import numpy as np  # noqa: E402
import soundfile as sf  # noqa: E402
from fastapi import FastAPI, HTTPException  # noqa: E402
from pydantic import BaseModel  # noqa: E402

MODELS = Path(os.environ.get("PHANTOM_MODELS", Path.home() / ".local/share/phantom/models"))
WHISPER_MODEL = os.environ.get("PHANTOM_WHISPER", "large-v3")

IDLE_UNLOAD_SECS = float(os.environ.get("PHANTOM_VOICE_IDLE", "45"))

app = FastAPI(title="Phantom voice")
_lock = threading.Lock()  # one GPU job at a time
_kokoro = None
_whisper = None
_last_used = 0.0


def _unload_when_idle():
    """Free VRAM after a quiet spell so the LLM can have the whole GPU."""
    import gc
    import time

    global _kokoro, _whisper
    while True:
        time.sleep(5)
        with _lock:
            if (_kokoro or _whisper) and time.time() - _last_used > IDLE_UNLOAD_SECS:
                _kokoro = _whisper = None
                gc.collect()


threading.Thread(target=_unload_when_idle, daemon=True).start()


@app.post("/unload")
def unload():
    global _kokoro, _whisper
    with _lock:
        _kokoro = _whisper = None
    import gc

    gc.collect()
    return {"ok": True}


def kokoro():
    global _kokoro
    if _kokoro is None:
        import onnxruntime as ort
        from kokoro_onnx import Kokoro

        sess = ort.InferenceSession(
            str(MODELS / "kokoro-v1.0.onnx"),
            providers=["CUDAExecutionProvider", "CPUExecutionProvider"],
        )
        _kokoro = Kokoro.from_session(sess, str(MODELS / "voices-v1.0.bin"))
    return _kokoro


def whisper():
    global _whisper
    if _whisper is None:
        from faster_whisper import WhisperModel

        _whisper = WhisperModel(WHISPER_MODEL, device="cuda", compute_type="float16",
                                download_root=str(MODELS / "whisper"))
    return _whisper


class SpeakReq(BaseModel):
    text: str
    voice: str = "af_heart"
    speed: float = 1.0
    lang: str = "en-us"


class TranscribeReq(BaseModel):
    path: str
    lang: str = "en"


@app.post("/transcribe")
def transcribe(req: TranscribeReq):
    """Word-timed transcript of a local audio/video file (used by Phantom's post-render audit)."""
    import subprocess

    global _last_used
    import time

    p = Path(req.path)
    if not p.is_file():
        raise HTTPException(404, "no such file")
    pcm = subprocess.run(["ffmpeg", "-v", "error", "-i", str(p), "-vn", "-ac", "1", "-ar", "16000", "-f", "f32le", "-"],
                         capture_output=True, check=True).stdout
    audio = np.frombuffer(pcm, dtype=np.float32)
    with _lock:
        _last_used = time.time()
        segments, _ = whisper().transcribe(audio, language=req.lang, word_timestamps=True, beam_size=5)
        words = [{"word": w.word.strip(), "start": round(w.start, 3), "end": round(w.end, 3)}
                 for seg in segments for w in (seg.words or [])]
        _last_used = time.time()
    return {"words": words, "duration": len(audio) / 16000}


@app.get("/health")
def health():
    import onnxruntime as ort

    return {"ok": True, "providers": ort.get_available_providers(), "whisper": WHISPER_MODEL}


@app.get("/voices")
def voices():
    return sorted(kokoro().get_voices())


@app.post("/speak")
def speak(req: SpeakReq):
    text = req.text.strip()
    if not text:
        raise HTTPException(400, "empty text")
    global _last_used
    import time

    with _lock:
        _last_used = time.time()
        try:
            samples, sr = kokoro().create(text, voice=req.voice, speed=req.speed, lang=req.lang)
        except Exception as e:  # unknown voice etc.
            raise HTTPException(400, f"tts failed: {e}") from e
        samples = np.asarray(samples, dtype=np.float32)
        # Whisper wants 16 kHz mono.
        audio16 = np.interp(
            np.linspace(0, len(samples), int(len(samples) * 16000 / sr), endpoint=False),
            np.arange(len(samples)), samples,
        ).astype(np.float32)
        segments, _ = whisper().transcribe(
            audio16, language=req.lang.split("-")[0], word_timestamps=True,
            initial_prompt=text, beam_size=5, vad_filter=False,
        )
        words = [
            {"word": w.word.strip(), "start": round(w.start, 3), "end": round(w.end, 3)}
            for seg in segments for w in (seg.words or [])
        ]
        _last_used = time.time()
    buf = io.BytesIO()
    sf.write(buf, samples, sr, format="WAV", subtype="PCM_16")
    return {
        "sample_rate": sr,
        "duration": len(samples) / sr,
        "audio_b64": base64.b64encode(buf.getvalue()).decode(),
        "words": words,
    }
