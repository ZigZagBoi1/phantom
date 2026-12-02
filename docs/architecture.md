# Architecture

```
            ┌──────────────── phantom-app (egui) ────────────────┐
            │ pages::reels   pages::settings      jobs::Jobs     │
            └──────┬──────────────┬───────────────────┬──────────┘
                   │ reads/writes │ builds provider   │ spawns
            ┌──────▼──────┐ ┌─────▼──────┐     ┌──────▼────────┐
            │ phantom-core│ │ phantom-ai │     │ phantom-render│──▶ ffmpeg (stdin, raw RGBA)
            │ Db · Store  │ │ Provider   │     │ Preset · text │
            └─────────────┘ └────────────┘     └───────────────┘
```

* **UI thread never blocks.** AI calls run on a tokio runtime and renders run on their own
  OS thread; both send a `JobResult` over an mpsc channel and wake the UI with `request_repaint`.
* **Store** is a single JSON document. `save()` writes `*.json.tmp` and renames it over the original.
* **Providers**: anything OpenAI-compatible goes through `OpenAiCompatible`; Anthropic has
  its own client. `from_settings` picks one.
* **Presets** draw one frame for a time `t`. The encoder owns the timing, the frame buffer and ffmpeg.

## Script format

One row per line: `seconds | line | things | label | number | say | flags`.
Only `seconds`, `line` and `say` are used so far; extra columns are kept for presets ported later.
`*word*` marks the highlighted word. `say = -` means the line is silent.
