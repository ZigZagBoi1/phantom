# Roadmap

v1.5.1 (Electron) → Phantom 2.x (native Rust). Done so far is ✅.

## M1: Foundation ✅
- ✅ Cargo workspace, data model, atomic store
- ✅ AI providers: local (Ollama / LM Studio / llama.cpp / vLLM), Anthropic, OpenAI, OpenRouter
- ✅ Native renderer + ffmpeg encoder, `captions` preset
- ✅ egui app: Reels page (AI script → render), Settings page (provider, model list, connection test)

## M2: Voice & captions
- Kokoro-82M TTS via `ort` (ONNX Runtime) with the same Hugging Face weights
- ElevenLabs TTS (key in OS keychain via `keyring`)
- Whisper word timings via `whisper-rs` so captions follow the voice
- Audio mix (voice + music + SFX) muxed by ffmpeg

## M3: Presets
Port the 2D presets first: slides, reddit, greentext, meme, quiz, wyr, tier, chat, tips, stickman, ink, pixel, tv.
Then the 3D presets (diorama, cutaway, blox, ps2) on `wgpu`.

## M4: AI tools
- Tool-calling agent loop (OpenAI `tools` + Anthropic `tool_use`)
- MCP server via the `rmcp` crate so Claude Code / Codex / Cursor can drive Phantom
- Training brief, learnings, playbook notes

## M5: Publishing
- Upload to YouTube through the official YouTube Data API (OAuth)
- Instagram via the official Graph API (Business/Creator accounts)
- Scheduler using the OS task scheduler

## Not carried over
The v1.5.1 multi-account features are not ported: per-profile proxy pools, sticky IPs,
"warm-up" engagement ramps, and automated likes, follows and DMs driven through a browser.
They exist to get around platforms' spam and automation detection, and they break the
platforms' terms. Phantom publishes through official APIs instead.
