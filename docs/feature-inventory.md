# v1.5.1 feature inventory → Phantom

Recovered from the shipped v1.5.1 build. Status: ✅ ported · 🛠 planned (see roadmap) · ✖ not carried over.

## AI
| v1.5.1 | Phantom |
|---|---|
| API providers xAI, OpenAI, OpenRouter, Ollama, custom (all `/chat/completions`) | ✅ Local / OpenAI / OpenRouter / any OpenAI-compatible, ✅ native Anthropic |
| Tool-calling chat agent ("Chat", "Kip" manager) | 🛠 M4 |
| Local AI CLIs (Claude Code, Codex, Gemini, OpenCode, Cursor, Copilot) driving the app over MCP (88 tools) | 🛠 M4 (`rmcp`) |
| Training brief, learnings, playbook notes | 🛠 M4 |

## Video
| v1.5.1 | Phantom |
|---|---|
| Canvas/three.js renderer, mediabunny H.264/AAC encoder | ✅ tiny-skia + ffmpeg pipe (2D); 🛠 wgpu for 3D |
| ~38 presets (diorama, stickman, reddit, greentext, ink, pixel, tv, blox, ps2, cutaway, slides, quiz, wyr, tier, chat, …) | ✅ `captions`; 🛠 M3 |
| Row script format `seconds \| line \| things \| label \| number \| say \| flags` | ✅ parser (seconds, line, say) |
| Kokoro-82M TTS, ElevenLabs TTS, Whisper captions | 🛠 M2 |
| SFX library, music, overlays (title, number, chart, bars, stamp…) | 🛠 M2/M3 |
| Long-form video, thumbnails, covers | 🛠 after M3 |
| Stream clips (Twitch/Kick), archive.org footage, screen recording | 🛠 later |

## Publishing & automation
| v1.5.1 | Phantom |
|---|---|
| Posting to 7 platforms by driving the user's Chrome through an extension | 🛠 M5, through the official YouTube and Instagram APIs |
| Autopilot via Windows Task Scheduler / macOS LaunchAgent | 🛠 M5 |
| Profiles / multi-instance | 🛠 later |
| Proxy pools, sticky IPs, per-profile proxies | ✖ |
| Warm-up ramps and automated likes, follows, comments and keyword DMs | ✖ |
| Approvals queue | 🛠 with M5 |

## Infrastructure
| v1.5.1 | Phantom |
|---|---|
| `%APPDATA%\Krypt Marketo\marketo-db.json` with `.bak` copies | ✅ `%APPDATA%\Phantom\data\phantom.json`, atomic writes |
| Keys encrypted with Electron safeStorage | 🛠 OS keychain (`keyring`) |
| Self-updater from krypt.cc (no signature check) | 🛠 GitHub Releases with signed artifacts |
| `marketo://` privileged protocol | not needed (native) |
