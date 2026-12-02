# 👻 Phantom

**Make short vertical videos with any AI, including models running on your own machine.**
Native Rust desktop app, no Electron. About a 10 MB binary instead of 213 MB.

Phantom is the open-source rewrite of *Krypt Marketo* (v1.5.1).

## Features

| | |
|---|---|
| ✨ **AI script writer** | Describe an idea; the model writes a timed `seconds \| line` script. |
| 🧠 **Any AI** | Local (Ollama, LM Studio, llama.cpp, vLLM), Anthropic, OpenAI, OpenRouter. Reasoning models' `<think>` blocks are stripped. |
| 🎞 **Native renderer** | Frames drawn with tiny-skia and streamed straight into ffmpeg (H.264, `+faststart`). No browser, no temp images. |
| 💾 **Crash-safe store** | One JSON file, written atomically. |

## Quick start

```powershell
# prerequisites: Rust 1.80+, ffmpeg on PATH
git clone https://github.com/ZigZagBoi1/phantom
cd phantom
cargo run --release
```

### Local models

1. Install [Ollama](https://ollama.com) and pull a model, e.g. `ollama pull qwen3:8b`.
2. In Phantom go to **Settings → Provider → Local**, press **Ollama**, then **⟳** and pick the model.
3. Press **Test connection**.

LM Studio (`:1234`) and llama.cpp `llama-server` (`:8080`) work the same way, since they all speak the OpenAI API.
Models with ≥8B parameters and ≥8k context write noticeably better scripts.

## Workspace layout

```
crates/
├── phantom-core     data model, script parser, settings, atomic JSON store
├── phantom-ai       Provider trait · OpenAI-compatible client · Anthropic client
├── phantom-render   Preset trait · text layout · ffmpeg encoder · built-in presets
└── phantom-app      egui desktop app (pages/, background jobs)
docs/
├── architecture.md
├── feature-inventory.md   what v1.5.1 did, mapped to the rewrite
└── roadmap.md
```

## Development

```powershell
cargo test --workspace
cargo run -p phantom-render --example smoke -- out.mp4   # render a sample reel
cargo clippy --workspace
```

Add a video style by implementing `phantom_render::Preset` and registering it in `presets::all()`.

## License

MIT. See [LICENSE](LICENSE).
