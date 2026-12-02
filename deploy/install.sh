#!/usr/bin/env bash
# Phantom — one-shot install for an Ubuntu server with an NVIDIA GPU.
# Installs everything in the current user's home (no sudo needed, except that
# ffmpeg and Ollama must already be installed system-wide), then starts:
#   phantom-voice.service  Kokoro TTS + Whisper word timing   127.0.0.1:8765
#   phantom.service        web UI + API                        0.0.0.0:7860
# Re-run any time to update.
set -euo pipefail

REPO_DIR="$(cd "$(dirname "$0")/.." && pwd)"
DATA="${XDG_DATA_HOME:-$HOME/.local/share}/phantom"
MODELS="$DATA/models"
LLM="${PHANTOM_LLM:-qwen3:14b}"
BIN="$HOME/.local/bin"
export PATH="$HOME/.cargo/bin:$BIN:$PATH"
# systemctl --user needs these when run over a non-interactive SSH session.
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
export DBUS_SESSION_BUS_ADDRESS="${DBUS_SESSION_BUS_ADDRESS:-unix:path=$XDG_RUNTIME_DIR/bus}"

say() { printf '\n\033[1;35m==> %s\033[0m\n' "$*"; }

say "Checking prerequisites"
command -v ffmpeg >/dev/null || { echo "ffmpeg missing: sudo apt install ffmpeg"; exit 1; }
command -v ollama >/dev/null || { echo "Ollama missing: curl -fsSL https://ollama.com/install.sh | sh"; exit 1; }
nvidia-smi --query-gpu=name,memory.total --format=csv,noheader || echo "warning: no NVIDIA GPU visible; things will be slow"

say "Rust and uv"
command -v cargo >/dev/null || curl -sSf https://sh.rustup.rs | sh -s -- -y -q --profile minimal
command -v uv >/dev/null || curl -LsSf https://astral.sh/uv/install.sh | sh

say "Fonts"
mkdir -p "$HOME/.local/share/fonts"
[ -f "$HOME/.local/share/fonts/Anton-Regular.ttf" ] || \
  curl -sSL -o "$HOME/.local/share/fonts/Anton-Regular.ttf" https://github.com/google/fonts/raw/main/ofl/anton/Anton-Regular.ttf

say "Voice models (Kokoro-82M)"
mkdir -p "$MODELS"
for f in kokoro-v1.0.onnx voices-v1.0.bin; do
  [ -f "$MODELS/$f" ] || curl -sSL -o "$MODELS/$f" "https://github.com/thewh1teagle/kokoro-onnx/releases/download/model-files-v1.0/$f"
done

say "Voice service"
(cd "$REPO_DIR/services/voice" && uv sync -q)

say "LLM: $LLM"
ollama pull "$LLM"

say "Building Phantom (release)"
(cd "$REPO_DIR" && cargo build --release -q -p phantom-server)
mkdir -p "$BIN"
install -m 755 "$REPO_DIR/target/release/phantom" "$BIN/phantom"

say "Default settings"
mkdir -p "$DATA/backgrounds" "$DATA/music"
if [ ! -f "$DATA/phantom.json" ]; then
  cat > "$DATA/phantom.json" <<JSON
{ "settings": {
    "ai": { "provider": "local", "base_url": "http://127.0.0.1:11434/v1", "model": "$LLM", "api_key": "", "temperature": 0.75, "max_tokens": 6144 },
    "voice": { "url": "http://127.0.0.1:8765", "voice": "af_heart", "speed": 1.0, "gap": 0.22 },
    "fps": 30, "ffmpeg_path": "ffmpeg", "encoder": "x264",
    "backgrounds_dir": "$DATA/backgrounds", "music_dir": "$DATA/music", "output_dir": ""
} }
JSON
fi

say "systemd user services"
UNIT_DIR="$HOME/.config/systemd/user"
mkdir -p "$UNIT_DIR"
sed "s#@REPO@#$REPO_DIR#g; s#@MODELS@#$MODELS#g; s#@BIN@#$BIN#g" "$REPO_DIR/deploy/phantom-voice.service" > "$UNIT_DIR/phantom-voice.service"
sed "s#@BIN@#$BIN#g" "$REPO_DIR/deploy/phantom.service" > "$UNIT_DIR/phantom.service"
systemctl --user daemon-reload
systemctl --user enable --now phantom-voice.service phantom.service
systemctl --user restart phantom-voice.service phantom.service

if ! loginctl show-user "$USER" -p Linger 2>/dev/null | grep -q yes; then
  loginctl enable-linger "$USER" 2>/dev/null || \
    echo "NOTE: run 'sudo loginctl enable-linger $USER' once so Phantom keeps running after you log out and starts at boot."
fi

sleep 3
"$BIN/phantom" doctor || true
IP=$(hostname -I | awk '{print $1}')
say "Done. Open http://$IP:7860"
echo "Put background clips in $DATA/backgrounds and music in $DATA/music."
