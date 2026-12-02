# 👻 Phantom

**Make polished short vertical videos with AI that runs entirely on your own hardware.**
Native Rust, no Electron, no cloud required.

Phantom is the open-source rewrite of *Krypt Marketo* (v1.5.1).

## What it does

Type an idea, get a finished 1080×1920 MP4:

1. **Script.** A local LLM (default `qwen3:14b` through Ollama) writes a hook-first, 25–45 s voiceover.
2. **Voice.** Kokoro-82M reads it on your GPU.
3. **Word timing.** Whisper large-v3 times every spoken word.
4. **Captions.** Word-by-word captions with a thick outline: the spoken word pops in yellow and `*marked*` words stay green.
5. **Mix and encode.** The captions are composited over a random clip from your backgrounds folder (or an animated gradient), with music ducked under the voice. The audio is normalised to −14 LUFS, then encoded with x264 `slow`/CRF 16, or NVENC `p7` if you want speed.

| | |
|---|---|
| 🧠 **Any AI** | Local (Ollama, LM Studio, llama.cpp, vLLM) or Anthropic, OpenAI, OpenRouter. Reasoning models' `<think>` blocks are stripped. |
| 🖥 **Headless or desktop** | `phantom serve` web UI for a server, `phantom make` CLI, or the egui desktop app. |
| 🎛 **GPU-aware** | One job at a time. The LLM and the voice models hand the GPU to each other, so a 12 GB card is enough. |
| 💾 **Crash-safe** | One JSON file, written atomically. |

## Server install (Ubuntu + NVIDIA)

Needs `ffmpeg` and [Ollama](https://ollama.com) installed. Everything else installs into your home folder:

```bash
git clone https://github.com/ZigZagBoi1/phantom ~/phantom
cd ~/phantom && bash deploy/install.sh
```

Then open `http://<server-ip>:7860`. To keep it running after you log out and start it at boot, run once:

```bash
sudo loginctl enable-linger $USER
```

| Path | What |
|---|---|
| `~/.local/share/phantom/backgrounds/` | drop background clips here (mp4/mov/webm) |
| `~/.local/share/phantom/music/` | drop music here (mp3/wav/m4a…) |
| `~/.local/share/phantom/media/` | finished videos |
| `~/.local/share/phantom/phantom.json` | settings and reels |

```bash
phantom make "why octopuses are smarter than you think"   # one video from the CLI
phantom doctor                                            # check ffmpeg, Ollama, voice
systemctl --user status phantom phantom-voice
journalctl --user -u phantom -f
```

The web UI has no login. Keep port 7860 on your LAN; don't forward it to the internet.

### Tested on
RTX 3060 12 GB, Ubuntu 24.04: a 22 s video takes about 47 s from idea to MP4 (qwen3:14b script, Kokoro voice, Whisper timing, x264 `slow` render).

## Desktop app (Windows / macOS / Linux)

```powershell
cargo run --release -p phantom-app
```

Point **Settings → Server URL** at a local Ollama, LM Studio (`:1234`) or llama.cpp (`:8080`) server.
Voice needs the voice service (`services/voice`) running somewhere it can reach.

## Workspace layout

```
crates/
├── phantom-core     data model, script parser, settings, atomic JSON store
├── phantom-ai       Provider trait · OpenAI-compatible + Anthropic clients · voice-service client
├── phantom-render   Preset trait · text · ffmpeg compositor/encoder · presets
├── phantom-engine   the pipeline: script → voice → word timeline → render
├── phantom-server   `phantom` binary: web UI (web/index.html), HTTP API, CLI
└── phantom-app      egui desktop app
services/voice       Kokoro TTS + faster-whisper (Python, FastAPI, CUDA)
deploy/              install.sh, systemd user units
docs/                architecture, roadmap, v1.5.1 feature inventory
```

## Development

```bash
cargo test --workspace
cargo clippy --workspace --all-targets
cargo run -p phantom-render --example smoke -- out.mp4 [background.mp4]
```

Add a video style by implementing `phantom_render::Preset` and registering it in `presets::all()`.

## License

MIT. See [LICENSE](LICENSE). Kokoro-82M (Apache-2.0), Whisper (MIT), Anton font (OFL) and Qwen3 (Apache-2.0) are downloaded at install time under their own licenses.
