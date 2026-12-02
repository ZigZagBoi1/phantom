# Styles and scenes

The style catalog and the per-scene field reference, ported from the original app (v1.5.1).
Source of truth in code: `crates/phantom-render/src/styles.rs`. Machine-readable field list:
`docs/field-reference.json` (an array per scene of `{key,label,type,default,help,min,max,step,options,fileKind,hidden}`).

Rebranding notes: example defaults and help text that named the old product were made generic.
The `accent` option `krypt` (the brand gradient) is renamed `brand`; the end-card title `cta` defaults to empty
(was the old site). Everything else (keys, types, ranges, options, order) is exact.

## Style catalog (38 styles, display order)

| # | Style (id) | Scene | Format | Field presets | What it is | Best on |
|---|---|---|---|---|---|---|
| 1 | 3D diorama (`diorama`) | `diorama` | `dio-grow` | cta_seconds=0, disclaimer="" | A little 3D world on a floating block of ground, any scene (a yard, a city block, a farm, a desert, the moon...): each line adds pieces that stay, takes some away or makes something happen (a storm, a fire, a flood, years passing), with a tag on what changed and a number climbing in the corner. | Shorts, TikTok, Reels |
| 2 | Screen tutorial (`screen`) | `story` |  |  | A real screen recording of the app doing the thing, with a voice walking through the steps and callouts on screen. The proof is the screen. | TikTok, Shorts |
| 3 | Brand stories (`main`) | `story` |  |  | Real stories in beats with live charts and numbers, and your product where it fits. The main style: everything else in the AI's instructions describes it. | Every platform |
| 4 | Stream clips (`clipping`) | `clip` |  | fit=split, sound=true, zoom=false, disclaimer="", cta_seconds=0 | The best moments from the Twitch and Kick streamers you pick: their top clips of the last day or week, cut vertical with the facecam on top, the gameplay below and captions on every line. | TikTok, Shorts, Reels |
| 5 | Reddit story (`reddit`) | `narrated` | `reddit-story` | bg=runner, captions=words | A Reddit-style post card, then the story read out over moving background footage with big captions popping in a few words at a time. Long stories come in parts, and the parts are what bring people back and make them follow. | TikTok, Shorts, Reels |
| 6 | Ink cartoon (`ink`) | `ink` | `ink-story` | cta_seconds=0 | A true, strange story told fast by a narrator while our own caricature cast acts out every line, drawn like hand-inked cartoon cels: thin warm-brown pen lines, flat colours, big lumpy heads, plaid and stubble, a camera that never stops moving and a warm grainy print look. | Shorts, Reels, TikTok |
| 7 | Stickman (`stickman`) | `stickman` | `stick-explainer` |  | A hand-drawn stick figure acts it out: narrated "why does your PC..." explainers, or wordless "this guy vs that guy" clips where the smart move lights up. The stickman shows the problem, a real screen recording shows the fix. | Shorts, TikTok, Reels |
| 8 | Ask the AI (`ask`) | `duo` | `ask-explainer` | disclaimer="" | A person asks, your AI character answers: two 3D characters at a desk, a claim everyone repeats, checked in three named parts on a board above them. Reads like an episode of a show, and every episode ends on "send this to the friend who...". | Reels, TikTok, Shorts |
| 9 | Rubber hose (`hose`) | `hose` | `hose-story` | cta_seconds=0 | A true, strange story told like a 1930s ink-and-paint cartoon: our own bouncing bean-bodied cast with hose arms and white gloves on old black-and-white film, irises between places and art-deco title cards. | Shorts, Reels, TikTok |
| 10 | Before / after (`proof`) | `clip` |  | fit=cover, look=meme, zoom=false | The problem, then the fix, on a real recording: the full drive, the stutter, the failed check first, then the same thing fixed, with the numbers slammed on screen. 10-20 seconds, no slides. | TikTok, Shorts, Reels |
| 11 | Free vs paid (`versus`) | `story` |  |  | A paid app people really buy, its price slammed on screen, then the user's free product doing the same job on a real screen. "Why are you paying for this?" | Shorts, TikTok, Reels |
| 12 | Voiced top 5 (`top`) | `story` |  |  | A countdown, one item per beat, every line voiced with sound effects and music. The talking version of a "top 5" list. | TikTok, Shorts |
| 13 | Backyard cutaway (`cutaway`) | `cutaway` | `cutaway-build` | cta_seconds=0, disclaimer="" | The ground under a house cut open like a cake in 3D: each line builds one thing (a pool, a basement, a bunker, a tunnel) and it stays, while a total of what it all costs climbs in the corner. People watch to see how far it goes. | Shorts, TikTok, Reels |
| 14 | PS2 cutscene (`ps2`) | `ps2` | `ps2-skit` | voiceover=false, captions=subtitle, bed=lofi, cta_seconds=0 | Our own low-poly 3D characters act out a relatable moment like a cutscene from an old console game: faceted faces, warm light, a hard cut to a new shot every line, blocky subtitles and a soft, slightly fuzzy picture. | Reels, TikTok, Shorts |
| 15 | Blocky avatars (`blox`) | `blox` | `blox-rant` | disclaimer="" | Blocky game avatars act it out, the way Roblox-style story, rant and skit shorts do: a narrated rant with a new move on every line, a wordless two-avatar skit with chat bubbles, or one avatar dancing under a line everyone relates to. Our own avatar, worlds and moves, drawn by the hub. | Shorts, TikTok, Reels |
| 16 | Meme slideshow (`meme`) | `meme` | `meme-slides` | layout=top, bed=goofy, loop=true | Three to seven relatable memes in a row, a hard cut and a sound on each, with music made by the hub. The kind of post people send to a friend. | TikTok, Reels, Shorts |
| 17 | Greentext (`greentext`) | `narrated` | `greentext` | bg=bounce, gap=0.15 | A ">be me" story building up line by line on an imageboard-style post, read out deadpan, with a hit on the punchline. Short, absurd and very rewatchable. | TikTok, Shorts, Reels |
| 18 | POV meme (`pov`) | `clip` |  | fit=cover, look=meme, zoom=true, captions="" | A 6-12 second screen clip with one meme line on top ("pov: you finally found what was eating your FPS"), no voice, cut to loop. The way meme pages post. | TikTok, Reels, Shorts |
| 19 | Slideshow (`slides`) | `slides` | `slides-tips` | disclaimer="" | A post people swipe through: a cover that makes them stop, then one idea a slide (a tip, a step, a setting, a screenshot), and a last slide worth saving. Goes up as pictures on Instagram, TikTok, Threads, Facebook and X; Pinterest gets it as a short video with music. | Instagram, TikTok, Threads, Facebook, X |
| 20 | What if (`whatif`) | `space` | `whatif-space` | cta_seconds=0, disclaimer="" | One impossible question answered step by step with real numbers: "What if the Sun vanished?" in bright, flat space scenes with a little astronaut, or "What if you never slept?" as a stick-figure cartoon at dusk. People stay to hear how it ends. | Shorts, TikTok, Reels |
| 21 | AI trades for me (`series`) | `clip` |  | fit=cover, look=meme, disclaimer=Not financial advice. | For AI trading products: one AI trading a prediction market by itself, as a running series ("I let an AI trade Kalshi. Day 3."). The real app screen, paper money, the result as it really went. People follow to see how it ends. | TikTok, Shorts, X |
| 22 | Speed demo (`speed`) | `clip` |  | fit=cover, look=meme, zoom=false | The app doing its one big thing in 12-18 seconds: fast, a zoom punch on every click, captions word by word. Shows how easy it is. | TikTok, Shorts, X |
| 23 | Survival story (`survival`) | `stickman` | `stick-survival` | hud=Day 1;06:40;100%, captions=words, cta_seconds=0, disclaimer="" | A second-person survival series drawn as a stickman: "You wake up. The power is out." A bar with the day, the time and a phone battery runs down, a rule card and a real survival fact land, and every part ends on a choice the comments vote on. | TikTok, Shorts, Reels |
| 24 | Retro TV (`tv`) | `tv` | `tv-story` | cta_seconds=0 | A calm true story or explainer played on an old CRT: our own glowing figures drawn in light on a dark screen, glowing line-art places, scanlines and bloom, static between channels and a switch-off at the end. | Shorts, Reels, TikTok |
| 25 | Pixel Theater (`pixel`) | `pixel` | `pixel-story` | cta_seconds=0 | A story played like a little 16-bit game: our own pixel cast acts every line, the words type out in a game text box, choices pop up as a menu and the last line types out alone on black. | Shorts, Reels, TikTok |
| 26 | Lecture (`lecture`) | `lecture` | `lecture-reel` | disclaimer="" | A one-minute lesson: your character stands in the corner like a teacher while a board above builds the lesson, a title, steps, a number or a stamp landing on the exact word that names it. Saved by people who want to remember it. | Reels, Shorts, TikTok |
| 27 | UI motion (`uimotion`) | `morph` | `ui-morph` | voiceover=false, bed=pulse, bpm=120, loop=true | One shape that keeps morphing through an app's screens, a button into a toggle into a search bar into a chart, with a cursor clicking each change on the beat. A satisfying loop that shows what the app does without a word. | X, Reels, TikTok |
| 28 | Myth busted (`myth`) | `story` | `myth-vs-data` | theme=light, loop=true | A thing everyone believes, the evidence, then BUSTED or TRUE slammed on screen. | Every platform |
| 29 | Would you rather (`wyr`) | `story` |  |  | Rapid A-or-B choices with a 3-2-1 countdown on each. Everyone has an opinion, so the comments fill up on their own. | TikTok, Shorts, Reels |
| 30 | Guess what happened (`quiz`) | `story` |  |  | A real chart cut off at the big moment, a poll ("up or down?"), then the reveal stamped on screen. People rewatch to check their guess. | Shorts, TikTok, X |
| 31 | Tier list (`tier`) | `story` |  |  | Things ranked S to F on a tier board, one at a time, with a one-line reason each. Rankings start arguments, and arguments are comments. | TikTok, Shorts, Reels |
| 32 | Text story (`chat`) | `story` |  |  | A phone chat that types itself out, message by message, with pops and music. The story is in the messages: a scam DM, a friend with a bad idea, a deal that is too good. | TikTok, Reels, Shorts |
| 33 | One-tip tutorial (`tips`) | `story` |  | art=cartoon | One useful tip per video with the exact steps on screen, acted out by a cartoon mascot. Fast to watch, easy to save. | TikTok, Shorts |
| 34 | Scam autopsy (`case`) | `story` |  | theme=dark, bed=ambient | True-crime for crypto: one real rug, hack or scam, taken apart beat by beat. Where the money went, and the red flags anyone could have seen. | Shorts, Reels, X |
| 35 | Dumb edit (`dumb`) | `meme` | `dumb-edit` | layout=over, bed=none, loop=true | Absurd 5-15 second shitpost edits: a normal moment, then a sudden zoom with a deep boom, a deep-fried freeze frame, an air horn. Made to be rewatched and sent around. | TikTok, Shorts, Reels |
| 36 | Comment vote story (`vote`) | `story` | `vote-story` | art=ps2, bed=pulse, loop=false, cta_seconds=0 | A story told in parts. Each part ends on a choice, viewers vote A or B in the comments, and the most votes decide what happens in the next part. The comments are the point, so each part pulls people back for the next. | TikTok, Shorts, Reels |
| 37 | PS2 quest (`retro`) | `story` |  | art=ps2 | An early-2000s console look: the story is a "side quest" told in a game dialogue box, in a foggy low-poly world. | Shorts, TikTok |
| 38 | 3D mascot (`toy`) | `story` |  | art=3d, bed=lofi | A glossy, toy-like 3D mascot in a soft studio. Friendly, brand-mascot feel for explainers and warnings. | Reels, Facebook |

## Formats (35)

| Format | Scene | Name |
|---|---|---|
| `vote-story` | `story` | Comment vote story |
| `would-you-copy` | `story` | Would you copy this? |
| `explainer` | `story` | 30-second explainer |
| `myth-vs-data` | `story` | Myth vs data |
| `paper-diary` | `story` | Paper-trade diary |
| `news` | `story` | Same-day news story |
| `pov` | `story` | POV meme (no voice) |
| `reddit-story` | `narrated` | Reddit story |
| `greentext` | `narrated` | Greentext |
| `meme-slides` | `meme` | Meme slideshow |
| `dumb-edit` | `meme` | Dumb edit |
| `stick-explainer` | `stickman` | Stickman explainer |
| `stick-versus` | `stickman` | Stickman versus |
| `ui-morph` | `morph` | UI motion |
| `lecture-reel` | `lecture` | Lecture |
| `whatif-space` | `space` | What if (space) |
| `stick-whatif` | `stickman` | What if (stickman) |
| `stick-survival` | `stickman` | Survival story |
| `cutaway-build` | `cutaway` | Backyard cutaway |
| `dio-grow` | `diorama` | 3D diorama: build it up |
| `dio-time` | `diorama` | 3D diorama: years pass |
| `dio-disaster` | `diorama` | 3D diorama: disasters |
| `dio-versus` | `diorama` | 3D diorama: two blocks |
| `blox-rant` | `blox` | Blocky rant |
| `blox-skit` | `blox` | Blocky skit |
| `ink-story` | `ink` | Ink cartoon story |
| `tv-story` | `tv` | Retro TV story |
| `hose-story` | `hose` | Rubber hose story |
| `pixel-story` | `pixel` | Pixel Theater story |
| `ps2-skit` | `ps2` | PS2 cutscene skit |
| `blox-dance` | `blox` | Blocky dance |
| `slides-tips` | `slides` | Slideshow: list |
| `slides-steps` | `slides` | Slideshow: step by step |
| `slides-photo` | `slides` | Slideshow: photos |
| `ask-explainer` | `duo` | Ask the AI |

## Shared field sets

These sets are spliced into many scenes; each scene table below already lists them expanded, in place.

### `Et` (end card and branding; 8 fields)
Used by every scene (23/23). The scenes story, narrated, meme, stickman, blox, slides, duo, morph, lecture, diorama, ps2, ink, pixel, hose and tv use a variant (`Mv`) that is identical except `cta_seconds` defaults to 0.

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `2.4` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `""` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `so` (voice, sound effects and music bed; 17 fields)
Used by: `story`, `narrated`, `meme`, `stickman`, `blox`, `slides`, `duo`, `morph`, `lecture`, `space`, `cutaway`, `diorama`, `ps2`, `ink`, `pixel`, `hose`, `tv`.

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `voiceover` | Voice-over | toggle | `true` |  | On-device AI voice (Kokoro). Generated on preview and render. |
| `voice` | Voice | select | `am_michael` | am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then. |
| `voice_standin` | Fallback voice | text (hidden) | `""` |  | The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). |
| `voice_free` | Rendered with the free voice | text (hidden) | `""` |  | Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. |
| `voice_speed` | Voice speed | number | `1.2` | 0.7..1.5 step 0.05 |  |
| `voice_pitch` | Voice pitch | number | `0` | -3..3 step 0.25 | Semitones: below 0 is deeper, above 0 is higher. |
| `voice_warmth` | Voice warmth | number | `0` | -6..6 step 0.5 | More or less low end, in dB. |
| `voice_clarity` | Voice clarity | number | `0` | -6..6 step 0.5 | More or less high end, in dB. |
| `voice_blend` | Blend with | select | `none` | none, am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | A second voice mixed into the first (still one voice for the whole reel). |
| `voice_blend_amount` | Blend amount | number | `0` | 0..0.9 step 0.05 | Share of the second voice: 0.3 = 30%. |
| `voice_volume` | Voice volume | number | `1` | 0..1.5 step 0.05 |  |
| `sfx` | Sound effects | toggle | `true` |  | Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice. |
| `sfx_volume` | Effects volume | number | `0.5` | 0..1 step 0.05 |  |
| `ambience` | Place sound | select | `auto` | auto, off | auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects. |
| `bed` | Background music | select | `none` | none, lofi, ambient, pulse, phonk, goofy, creepy | Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel. |
| `bed_volume` | Music level | number | `0.6` | 0..1 step 0.05 | Level in the gaps between lines; it drops to about 40% of this while someone talks. |
| `vo_cache` | Voice cache | longtext (hidden) | `""` |  |  |

## Scene field reference (23 scenes)

Every field of every scene, in order. Long example defaults (`lines` / `longtext`) are shown in full; rows are separated by `<br>`.

### `story`: Story

One real story told in beats: a narrated line per beat with words blurring in as they are spoken, one animated diagram per beat, sound effects on every change, loops back to the start.

Inspired by: Faceless news-desk story reels (the format behind the reference accounts’ top reels)

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `kicker` | Dateline | text | `ACME MIRROR · OUR DATA · 9.3M TRADES` |  | Small caps line on the first beat: TOPIC · DATE · SOURCE |
| `beats` | Beats | lines | `3.6 \| Everyone says *copy the smart money*. We tested it. \| title \| 9.3M \| pump.fun trades, replayed<br>3.4 \| Every group of wallets *lost* money. \| wallets \| 0 of 10 \| wallet groups made money after costs<br>3.6 \| The best ranking we found still lost: \| bars \| Leaderboard pick:-14.3;Average wallet:-9.9;*Best ranking:-4.7 \| % median per copy<br>4.0 \| So Acme Mirror shows what *you* would have kept. \| card \| Acme Mirror \| Copy score: what a follower keeps;Every follow starts on paper;Keys never leave your PC<br>3.4 \| Not a money printer. An *honest* record. \| cta \| example.com \| link in bio` |  | One beat per line: seconds \| headline \| visual \| a \| b \| say \| flags. say = what the voice reads (default: the headline; - = silent); write numbers as words. flags (space separated): light / dark (this beat's look), wipe (colour wipe into the beat), pause=1.2 (silence before the line, for suspense), speed=0.95 (this line's pace). A beat stretches to fit its line. *word* = accent. Visuals: title (a big, b small) · number (a counts up, b label) · chart (a = values "0.2,0.5,7.3,15.1,0.6" or labelled "2010:41;2013:7500000", b = format "$%M", or "$~" for compact $41 / $7.5M / $1.26B; draws live with the labels along the bottom, red bracket on a crash) · coin (a = symbol "₿" or "SOL", b = label "10,000 BTC"; a gold coin spins in and lands) · flow (a = source labels "A;B;C;D;E" or a count, b = arrow label "983 SOL") · dots (a = count "10,939", b label; a field of dots fills while it counts) · wallet (a title, b = "Label:value;Label:value"; checking… then values) · bars (a = "Label:-9.9;*Highlight:-4.7;!Bad outcome:82.5", b unit; * = highlight, ! = red) · wallets (a big, b label) · lag (a = leader tag, b = follower tag) · steps (a = "One;Two;!Bad") · card (a title, b = "row;row") · follow (a button text, b line; a cursor clicks it) · poll (a = "Copy;Skip", b line; two answers and a 3-2-1 countdown, pair with pause=0.4) · stamp (a = verdict "BUSTED" or "−9.4%", b line; slams in with a hit) · crosshair (a = shapes "cross;dot;circle;t;chevron;x;plus;lineup", each optionally :#colour, b line; a game scene where the crosshair snaps through each shape every 0.5s, its name under it) · radar (a = sounds "Footsteps:left;Gunshot:right;Reload:front-left", each a name and a side: ahead, left, right, behind, front-left... or degrees, optionally :#colour; b line; a game scene with a ring round the crosshair that lights up on each sound's side, one sound a second, its name and side under it; footsteps amber, shots cyan; for Acme Radar) · tier (a = "S:Item", tiers S A B C D F; each tier beat drops one item onto a tier-list board that keeps the earlier ones, b = optional line under the board) · chat (a = messages separated by ; , ">text" = sent by me on the right, others received on the left; b = the contact name; the thread carries on across chat beats with the same contact, messages pop in as the line is read) · screen (shows the screen recording in, field video: a = the second to start at, optionally "@0.7,0.3 x2" to zoom 2x around that point; b = an optional callout under it) · cta (a title, b line) · none. Character beats (any art style; the mascot acts the line out, its mouth moves with the voice): talk · point (at the headline) · present · shrug · shock · cheer · think · wave · facepalm · sad · laugh. a = an optional big word or number that pops in above it ("−90%", "RUGGED"), b = a small line under that. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now. |
| `card_by` | Card maker line | text | `""` |  | Small line under the product name on card beats, e.g. "by <your brand>". |
| `video` | Screen recording | file (video) | `""` |  | The recording screen beats show (record_screen makes one). Each screen beat picks its own start second. |
| `voiceover` | Voice-over | toggle | `true` |  | On-device AI voice (Kokoro). Generated on preview and render. |
| `voice` | Voice | select | `am_michael` | am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then. |
| `voice_standin` | Fallback voice | text (hidden) | `""` |  | The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). |
| `voice_free` | Rendered with the free voice | text (hidden) | `""` |  | Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. |
| `voice_speed` | Voice speed | number | `1.2` | 0.7..1.5 step 0.05 |  |
| `voice_pitch` | Voice pitch | number | `0` | -3..3 step 0.25 | Semitones: below 0 is deeper, above 0 is higher. |
| `voice_warmth` | Voice warmth | number | `0` | -6..6 step 0.5 | More or less low end, in dB. |
| `voice_clarity` | Voice clarity | number | `0` | -6..6 step 0.5 | More or less high end, in dB. |
| `voice_blend` | Blend with | select | `none` | none, am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | A second voice mixed into the first (still one voice for the whole reel). |
| `voice_blend_amount` | Blend amount | number | `0` | 0..0.9 step 0.05 | Share of the second voice: 0.3 = 30%. |
| `voice_volume` | Voice volume | number | `1` | 0..1.5 step 0.05 |  |
| `sfx` | Sound effects | toggle | `true` |  | Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice. |
| `sfx_volume` | Effects volume | number | `0.5` | 0..1 step 0.05 |  |
| `ambience` | Place sound | select | `auto` | auto, off | auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects. |
| `bed` | Background music | select | `none` | none, lofi, ambient, pulse, phonk, goofy, creepy | Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel. |
| `bed_volume` | Music level | number | `0.6` | 0..1 step 0.05 | Level in the gaps between lines; it drops to about 40% of this while someone talks. |
| `vo_cache` | Voice cache | longtext (hidden) | `""` |  |  |
| `wps` | Reading speed (words/s) | number | `3.4` | 1.5..8 step 0.1 | How fast the headline words light up |
| `motion` | Motion | select | `kinetic` | kinetic, calm | kinetic = words pop in with highlight boxes on accents, zoom-through cuts with a whoosh, slow camera push, bursts when numbers and stamps land; calm = soft fades and blur |
| `theme` | Look | select | `light` | dark, light | Default look; a beat can switch with the light / dark flag. light = clean keynote, dark = dark desk |
| `art` | Art style | select | `flat` | flat, cartoon, ps2, 3d | flat = clean motion graphics (the look and light / dark flags apply). cartoon = a toon-shaded mascot with ink outlines on bold colour, comic lettering. ps2 = an early-2000s console look: low-res, wobbly low-poly world, fog, dithering, the line in a game dialogue box. 3d = a glossy toy-like 3D mascot in a soft studio. In cartoon / ps2 / 3d the mascot is on screen every beat: character beats make it the star, diagram beats show it small, presenting. |
| `char_name` | Character name | text | `the mascot` |  | The mascot's name (shown on the ps2 dialogue box). |
| `char_color` | Character colour | text | `#8B5CF6` |  | Body colour as #RRGGBB (the brand colour). |
| `loop` | Loop back to the opening | toggle | `true` |  | The last beat fades into the first frame so the reel replays seamlessly (no end card) |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `0` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `Replay of recorded trades · not financial advice` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `list`: Top-N list

Headline, then repo-style rows land one per beat.

Inspired by: "5 GitHub repos that make you money" list reels

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `kicker` | Kicker | text | `ACME TOOLS ▽` |  |  |
| `headline` | Headline | longtext | `3 crypto tools that run on your own PC` |  |  |
| `items` | Rows | lines | `acme / polybot \| AI agents on Polymarket, under hard rails \| FREE<br>acme / trader \| Put your AI on Kalshi. Paper first. \| FREE<br>acme / editor \| CapCut-style editor. No watermark. \| FREE` |  | One row per line: name \| description \| badge |
| `beat` | Seconds per row | number | `1.7` | 0.6..5 step 0.1 |  |
| `hold` | Hold after last row | number | `1.6` | 0..6 step 0.1 |  |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `2.4` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `""` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `post`: Post card

A social post types itself out, numbers tick up, a punchline lands.

Inspired by: Tweet-screenshot story reels

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `name` | Display name | text | `Acme` |  |  |
| `handle` | Handle | text | `@example.com` |  | Use our own accounts only, never someone else's. |
| `verified` | Badge | toggle | `true` |  |  |
| `text` | Post text | longtext | `most AI trading "edges" are just the model being wrong.<br><br>so we built a scoreboard that tells you before a dollar is at risk.` |  |  |
| `likes` | Likes | text | `12.4K` |  |  |
| `reposts` | Reposts | text | `1,982` |  |  |
| `views` | Views | text | `481K` |  |  |
| `punch` | Punchline | longtext | `Acme Bot.<br>Built for memecoins.` |  |  |
| `cps` | Typing speed (chars/s) | number | `42` | 10..200 |  |
| `hold` | Punchline seconds | number | `2.2` | 0.5..6 step 0.1 |  |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `2.4` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `Not financial advice.` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `stats`: Big numbers

One giant number per beat, counting up, with a glitch hit.

Inspired by: "+807% in 15h" result-card reels

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `headline` | Headline | longtext | `Acme PolyBot<br>in 4 numbers` |  |  |
| `stats` | Numbers | lines | `$0 \| price. MIT licensed.<br>0 \| times your wallet key leaves your PC<br>3 \| hard rails on every AI trader<br>1 \| scoreboard against the market` |  | One per line: value \| label. Digits in the value count up. |
| `beat` | Seconds per number | number | `1.9` | 0.8..5 step 0.1 |  |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `2.4` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `Not financial advice. Trading carries risk.` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `versus`: Versus

Two columns, rows tick in, verdict at the end.

Inspired by: "This is paid. This is free. Same thing." comparisons

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `headline` | Headline | longtext | `Your AI on Kalshi.<br>Two ways.` |  |  |
| `left_name` | Left name | text | `A script you babysit` |  |  |
| `left_price` | Left price | text | `your weekend` |  |  |
| `right_name` | Right name | text | `Acme Trader` |  |  |
| `right_price` | Right price | text | `$0` |  |  |
| `rows` | Rows | lines | `Desktop UI \| no \| yes<br>Paper trading first \| maybe \| yes<br>Keys stay on your PC \| maybe \| yes<br>Scored vs the market \| no \| yes<br>Hard risk rails \| no \| yes` |  | feature \| left \| right. "yes"/"no" become ticks and crosses. |
| `beat` | Seconds per row | number | `0.9` | 0.3..4 step 0.1 |  |
| `verdict` | Verdict | text | `Paper first. Live when you choose.` |  |  |
| `hold` | Verdict seconds | number | `2` | 0.5..6 step 0.1 |  |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `2.4` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `Not financial advice.` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `terminal`: Terminal

A dev terminal types commands and prints results under a hook.

Inspired by: Trading-bot dashboard / GitHub repo demo reels

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `headline` | Hook (top) | longtext | `I gave Claude a Kalshi account.<br>With fake money first.` |  |  |
| `title` | Window title | text | `acme-trader — agent` |  |  |
| `lines` | Lines | lines | `$ claude mcp add acme-trader<br>✓ agent server on localhost<br>$ forecast FED-DEC-CUT yes 0.62<br>> market 0.55 · your edge +0.07<br>$ trade --paper 25<br>✓ filled 25 @ 0.55 (paper)<br>! scored when the market settles` |  | "$ " = typed command, "✓ " = success, "! " = highlight, "> " = output, anything else = plain. |
| `cps` | Typing speed (chars/s) | number | `30` | 8..120 |  |
| `punch` | Punchline | longtext | `Find out if your AI beats the market<br>before a dollar is at risk.` |  |  |
| `hold` | Punchline seconds | number | `2.4` | 0.5..6 step 0.1 |  |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `2.4` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `Not financial advice.` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `clip`: Clip + hook

A screen recording with a big hook on top and captions underneath.

Inspired by: Screen-record demo reels with top-third hooks

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `video` | Video | file (video) | `""` |  | Screen recording or any clip. |
| `start` | Start at (s) | number | `0` | 0..3600 step 0.1 |  |
| `seconds` | Length (s) | number | `12` | 2..90 step 0.5 |  |
| `fit` | Framing | select | `blur` | blur, cover, full, split | blur = whole frame over a blurred copy (landscape recordings). cover = fill 9:16, slightly dimmed for the hook. full = fill 9:16 untouched (a finished vertical video made elsewhere). split = a stream clip: the facecam on top, the gameplay below. |
| `cam` | Facecam area | text | `""` |  | Split framing: where the streamer's camera is in the video, as "x,y,w,h" fractions of the frame (0.72,0.05,0.26,0.3 = top right). Empty = no camera: the gameplay fills the screen. |
| `game` | Area to show | text | `""` |  | Split framing: the part of the frame to show below the camera (the gameplay). Cover framing: the part of the recording that fills the screen, e.g. the one panel that matters in a wide app window (desktop text is too small to read at phone width otherwise); it can move: "0 \| x,y,w,h; 8.5 \| x,y,w,h" glides to each area at its time (follow the action). "x,y,w,h" fractions of the frame. Empty = the middle of the whole frame. |
| `source` | Source clip | text | `""` |  | The Twitch / Kick clip, or the YouTube video at the part's start (…&t=123s), this reel is cut from (clipping style): keeps the same clip from being used twice. |
| `sound` | Keep the clip's sound | toggle | `false` |  | Use the audio that is in the video file (a finished video with its own voice and music). |
| `zoom` | Slow punch-in | toggle | `true` |  |  |
| `look` | Text look | select | `box` | box, meme | box = the hook and captions in solid boxes. meme = white heavy text with a black outline and no box, the way TikTok and meme pages write on video (POV reels). |
| `headline` | Hook | longtext | `This app lets Claude<br>trade Kalshi on paper first` |  |  |
| `stamps` | Stamps | lines | `""` |  | Big text slammed onto the middle of the video at a moment: "2.1 \| 41 FPS", "7.5 \| 144 FPS / after". "2.1-4 \| text" sets how long it stays (else until the next one, at most 2.5 s); " / " adds a small line under it. Only numbers and words that are on the recording itself. |
| `punches` | Zoom punches | lines | `""` |  | A quick zoom onto a spot of the video: "3.2 \| 0.7,0.4" zooms at 3.2 s onto the point 70% across and 40% down (fractions of the video), "3.2 \| 0.7,0.4 \| 2 \| 1.8" = 2x for 1.8 s (default 1.7x for 1.4 s). Not in split framing. |
| `captions` | Captions | lines | `connect your AI<br>it researches + forecasts<br>paper trades only<br>scored against the market` |  | One per line; spread evenly over the clip. Prefix "4.5 \| text" to set a start time; a line with only a time ("6.2 \|") clears the caption until the next one. Split framing shows them stream style: white outlined text, the word being said lit up. |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `2.4` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `Not financial advice.` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `narrated`: Narrated story

A story read out over moving background footage, with big captions popping in a few words at a time. Opens on a forum post card (Reddit-style stories) or builds a greentext board.

Inspired by: Reddit story and greentext channels: a post card, then the story narrated over gameplay with word-by-word captions

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `beats` | Lines | lines | `1 \| AITA for eating my roommate's "labelled" leftovers after she ate mine for a month? \| post \| r/AmItheAsshole · u/fridge_wars_22 · 6h \| 18.4K;2,113 \| Am I the jerk for eating my roommate's labelled leftovers, after she ate mine for a month?<br>1 \| So my roommate labels everything. Milk, eggs, even one single lemon. \| none<br>1 \| For a month my leftovers kept disappearing. She swore it wasn't her. \| none<br>1 \| Then I found my lasagna container in HER room. Licked clean. \| none \| \| \| \| zoom boom<br>1 \| So last night I ate her labelled curry. All of it. \| none<br>1 \| Now she's telling the whole building I'm a thief. \| none<br>1 \| So, am I the jerk? \| none` |  | One line per sentence or two: seconds \| text \| visual \| a \| b \| say \| flags. The text is what the captions show and, by default, what the voice reads (say = something else to read, - = silent); write numbers the way they are said. A line lasts as long as its voice (seconds is the least). Visuals: post (the opening post card: text = the post title, a = "r/sub · u/name · 7h", b = "upvotes;comments" like "18.4K;2,113"; the card stays up while the title is read) · green (greentext: the text is one or more lines of the post, each starting ">", separated by " / "; the lines stack up on one board across green lines in a row, the newest lit; the voice reads them without the ">") · image (a = an image file shown above the captions, b = an optional line under it) · none (just the captions over the background). Flags: pause=0.8 (silence before the line), speed=0.95. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now. |
| `part` | Part | text | `""` |  | A long story split into parts: "Part 1" shows on the post card and in the top corner. Empty = one video. |
| `board` | Board name | text | `Anonymous` |  | Greentext: the poster name at the top of the board. |
| `board_look` | Board look | select | `classic` | classic, dark | Greentext: classic = the pale board with green text; dark = a dark board. |
| `bg` | Background | select | `runner` | runner, bounce, slice, video, none | What plays behind the captions. Made by Phantom itself (no footage needed, nothing to claim): runner = a neon endless-runner track, bounce = a ball bouncing inside a spinning ring, slice = colour layers sliced off a block one by one (satisfying). video = the background video file (gameplay, parkour, soap cutting: the user's own from the Backgrounds folder, or a part saved from a YouTube video with save_clip), muted and looped. none = plain dark. |
| `video` | Background video | file (video) | `""` |  | With background "video": the footage behind the story (muted, loops, fills the screen). |
| `bg_start` | Background starts at (s) | number | `0` | 0..36000 step 0.5 |  |
| `bg_dim` | Background dim | number | `0.15` | 0..0.8 step 0.05 | Darkens the background so the captions read. |
| `captions` | Captions | select | `words` | words, line, off | words = 1-3 words at a time, big in the middle, popping in as they are said (the Reddit-story look); line = the whole line, the word being said lit up; off = none. |
| `caption_color` | Word colour | select | `yellow` | yellow, green, white, accent | Colour of the word being said. |
| `gap` | Pause between lines (s) | number | `0.12` | 0..1.5 step 0.02 | Story channels read fast: a short gap keeps it moving. |
| `voiceover` | Voice-over | toggle | `true` |  | On-device AI voice (Kokoro). Generated on preview and render. |
| `voice` | Voice | select | `am_michael` | am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then. |
| `voice_standin` | Fallback voice | text (hidden) | `""` |  | The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). |
| `voice_free` | Rendered with the free voice | text (hidden) | `""` |  | Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. |
| `voice_speed` | Voice speed | number | `1.2` | 0.7..1.5 step 0.05 |  |
| `voice_pitch` | Voice pitch | number | `0` | -3..3 step 0.25 | Semitones: below 0 is deeper, above 0 is higher. |
| `voice_warmth` | Voice warmth | number | `0` | -6..6 step 0.5 | More or less low end, in dB. |
| `voice_clarity` | Voice clarity | number | `0` | -6..6 step 0.5 | More or less high end, in dB. |
| `voice_blend` | Blend with | select | `none` | none, am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | A second voice mixed into the first (still one voice for the whole reel). |
| `voice_blend_amount` | Blend amount | number | `0` | 0..0.9 step 0.05 | Share of the second voice: 0.3 = 30%. |
| `voice_volume` | Voice volume | number | `1` | 0..1.5 step 0.05 |  |
| `sfx` | Sound effects | toggle | `true` |  | Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice. |
| `sfx_volume` | Effects volume | number | `0.35` | 0..1 step 0.05 |  |
| `ambience` | Place sound | select | `auto` | auto, off | auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects. |
| `bed` | Background music | select | `none` | none, lofi, ambient, pulse, phonk, goofy, creepy | Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel. |
| `bed_volume` | Music level | number | `0.35` | 0..1 step 0.05 | Level in the gaps between lines; it drops to about 40% of this while someone talks. |
| `vo_cache` | Voice cache | longtext (hidden) | `""` |  |  |
| `wps` | Reading speed (words/s) | number | `3.2` | 1.5..8 step 0.1 | How fast the captions go when there is no voice. |
| `motion` | Motion | select (hidden) | `calm` | calm, kinetic |  |
| `loop` | Loop back to the opening | toggle | `false` |  |  |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `none` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `""` |  |  |
| `cta_seconds` | End card seconds | number | `0` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `""` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `meme`: Meme

Meme panels cut hard one after another: a picture, a clip or the mascot, with meme text, effects (zoom, shake, deep fry, flash) and meme sounds.

Inspired by: Meme pages and shitpost edits: relatable meme slideshows, vine-boom zooms, deep-fried punchlines

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `beats` | Panels | lines | `2.4 \| me opening the fridge for the 9th time hoping new food appeared \| char \| think<br>2.0 \| the same 3 eggs: \| char \| shock \| \| \| zoom boom shake<br>2.4 \| me after doing one (1) thing today \| char \| cheer<br>2.4 \| my body: time for a 4 hour nap \| char \| sad \| \| \| fry bass` |  | One panel per line: seconds \| caption \| media \| a \| b \| say \| flags. caption = the meme text (where it goes: layout). media: image (a = an image file: a meme template, a screenshot, a photo; b = bottom text in the impact layout) · screen (a part of the video field: a = the second to start at, optionally "@0.6,0.4 x2" to zoom there; b = bottom text in the impact layout) · char (the mascot acting it out: a = its move: talk, point, present, shrug, shock, cheer, think, wave, facepalm, sad, laugh; b = a big word over it) · text (just the caption, big: a = white, black or notes for the look). Panels cut hard, each with a pop. say = what the voice reads on that panel when voice-over is on (default the caption; - = silent). Flags: top / impact / over (this panel's layout), pause=0.5. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now. |
| `layout` | Text layout | select | `top` | top, impact, over | top = the caption in a white bar above the picture (the modern meme); impact = big white outlined text at the top and the bottom of the picture (classic); over = the meme-look caption over the picture, which fills the screen (POV / reaction edits). |
| `video` | Video | file (video) | `""` |  | The clip screen panels show (a stream clip, a screen recording, the user's own footage). |
| `art` | Mascot look | select | `3d` | 3d, cartoon, ps2 | How the mascot in char panels looks. |
| `char_name` | Character name | text | `the mascot` |  |  |
| `char_color` | Character colour | text | `#8B5CF6` |  | Body colour as #RRGGBB. |
| `gap` | Pause after a line (s) | number (hidden) | `0.35` | 0..1.5 step 0.05 |  |
| `voiceover` | Voice-over | toggle | `false` |  | On-device AI voice (Kokoro). Generated on preview and render. |
| `voice` | Voice | select | `am_michael` | am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then. |
| `voice_standin` | Fallback voice | text (hidden) | `""` |  | The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). |
| `voice_free` | Rendered with the free voice | text (hidden) | `""` |  | Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. |
| `voice_speed` | Voice speed | number | `1.2` | 0.7..1.5 step 0.05 |  |
| `voice_pitch` | Voice pitch | number | `0` | -3..3 step 0.25 | Semitones: below 0 is deeper, above 0 is higher. |
| `voice_warmth` | Voice warmth | number | `0` | -6..6 step 0.5 | More or less low end, in dB. |
| `voice_clarity` | Voice clarity | number | `0` | -6..6 step 0.5 | More or less high end, in dB. |
| `voice_blend` | Blend with | select | `none` | none, am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | A second voice mixed into the first (still one voice for the whole reel). |
| `voice_blend_amount` | Blend amount | number | `0` | 0..0.9 step 0.05 | Share of the second voice: 0.3 = 30%. |
| `voice_volume` | Voice volume | number | `1` | 0..1.5 step 0.05 |  |
| `sfx` | Sound effects | toggle | `true` |  | Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice. |
| `sfx_volume` | Effects volume | number | `0.7` | 0..1 step 0.05 |  |
| `ambience` | Place sound | select | `auto` | auto, off | auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects. |
| `bed` | Background music | select | `goofy` | none, lofi, ambient, pulse, phonk, goofy, creepy | Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel. |
| `bed_volume` | Music level | number | `0.55` | 0..1 step 0.05 | Level in the gaps between lines; it drops to about 40% of this while someone talks. |
| `vo_cache` | Voice cache | longtext (hidden) | `""` |  |  |
| `wps` | Reading speed (words/s) | number (hidden) | `3.4` | 1.5..8 step 0.1 |  |
| `motion` | Motion | select (hidden) | `calm` | calm, kinetic |  |
| `loop` | Loop | toggle | `true` |  | No end card: the reel replays from the first panel. |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `none` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `""` |  |  |
| `cta_seconds` | End card seconds | number | `0` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `""` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `stickman`: Stickman

A hand-drawn stick figure (or two side by side) acting the story out: poses with anticipation and overshoot, props, a moving camera, captions, the mouth moving with the voice. Narrated "why / how" explainers, or wordless versus clips where the payoff lights up in one colour.

Inspired by: Stickman explainer and "X vs Y" shorts: one simple figure, ink on paper or white on black, one highlight colour, a new scene every few seconds

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `beats` | Beats | lines | `1 \| Why does your aim feel like it's on ice? \| shock \| ?! \| desk;monitor \| \| cam=close<br>1 \| Same hand speed. But move fast, and the cursor flies further. \| point \| \| chart=up<br>1 \| That's Windows' "Enhance pointer precision". Mouse acceleration. \| think \| \| think=why?<br>1 \| Mouse settings, additional mouse settings, pointer options. Untick it. \| type \| \| \| \| push<br>1 \| Now the same move lands in the same spot. Every time. \| cheer \| STEADY \| \| \| win<br>1 \| Save this for your next match. \| thumbsup` |  | One beat per line: seconds \| caption \| pose \| word \| props \| say \| flags. caption = the on-screen text (captions setting) and, by default, what the voice reads (say = something else to read, - = silent). pose = what the figure does: idle, talk, point, present, shrug, shock, cheer, think, wave, facepalm, sad, laugh, thumbsup, angry, walk, run, sit, type, phone, sleep, fall (sit, type, sleep and phone bring their chair, desk, laptop or phone; type with a desk and laptop). Two figures (versus): "poseA/poseB", e.g. "think/type"; three: "talk/laugh/shock" (C: props, who=c, cam=c); the labels field names them; one pose = all do it. A third figure reacting in some scenes keeps the frame alive. The pose changes with a quick anticipation and overshoot, the mouth moves while the line is read. word = a big word that pops in above the figure ("FREE", "WHY?", "3 AM"), empty = none. props (; between them, B: = figure B's): desk, laptop, monitor, screen, phone, chart, sign, bubble, think, bulb, question, exclaim, sweat, robot, coffee, clock, zzz, fire, arrow, rule, fact, vote, torch, bottle, bag, key, food, money, tear. =value sets its text: sign=FREE (a sign the figure holds), bubble=text (speech bubble), think=text (thought bubble), arrow=text (an arrow at the figure with a label), chart=up\|down\|flat (a line chart that draws itself, no numbers). laptop, monitor, phone and screen show the screen recording (video field) from a second: laptop=12.5, screen=4 (screen = a big wall screen the figure points at: use it for real app footage people must read). robot = a little helper robot (for "the AI does it"). rule=text and fact=text = a card at the top instead of the captions ("rule=Never answer the door after dark", "fact=A person can last about 3 days without water"): the survival series' rule card and fact card. vote=option A/option B = the part's last beat, two choices at the top and "Comment A or B" ("vote=Break the door/Wait for help"). set=<place> puts the scene in a place: a real 3D set the flat figures stand in, with ink outlines and small things moving (world field: 3d, or flat for 2D ink lines) (it stays until the next set=; set=none clears it): bedroom, kitchen, office, classroom, hospital, store, street, city, door, forest, park, camp (door = the front of a house, camp = a tent and a campfire). Give every reel places: a new place every few lines keeps it moving, and changing place whips the camera across. weather=<kind> (stays until weather=clear): rain, snow, storm, wind, fog, night (storm flashes lightning on the beat that sets it). enter=left\|right = the figure walks in from that side; exit=left\|right = it walks out at the end of the line. knock = the door (set=door) shakes three times. crowd = people walk by in the back (street, city, park; leave it off for an empty street). More props: torch (a flashlight with a beam), bottle (water), bag (a backpack), key, food, money, tear (crying). Flags: cam=close (zoom on the speaker) / cam=a / cam=b (zoom on one figure) / cam=wide, push (slow push-in), win or win=a / win=b (that figure lights up in the highlight colour: the payoff), who=b (figure B speaks), day=3 / clock=06:40 / battery=40 (change the survival HUD from this beat on; the hud field turns it on), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now. |
| `labels` | Figure names | text | `""` |  | Two figures (versus): their names over their heads, "Overthinker;Doer". Empty = one figure, or two without names. |
| `figure` | Figure | select | `cartoon` | cartoon, stick | cartoon = a big white head with real eyes, a coloured T-shirt, trousers, shoes and round hands (the polished stickman-cartoon look); stick = plain ink lines. |
| `world` | Places | select | `3d` | 3d, flat | 3d = every place (set=...) is a real 3D set with ink outlines and moving details, the flat figures acting inside it, the camera always gliding (the 2.5D stickman look); flat = places drawn in 2D ink lines behind the figures. |
| `shirts` | Shirt colours | text | `blue;orange` |  | The cartoon figures' T-shirts, A;B: blue, orange, red, green, yellow, purple, black, white, grey, pink or a #hex colour. |
| `gear` | Gear | text | `""` |  | What the figures wear, so a channel's figure is its own: "A:headphones;B:cap;B:bun". Choices: cap, headphones, glasses, tie, hair, bun (bun = a hair bun). |
| `bg` | Look | select | `paper` | paper, white, dark, chalk, dusk | paper = black ink on warm paper; white = black on white; dark = white figures on black; chalk = chalk on a green board; dusk = dark figures against a sunset sky (the "what if" cartoon look). |
| `hud` | Survival HUD | text | `""` |  | A bar at the top with the day, the time and a phone battery: "Day 1;06:40;100%" (empty = none). Beats change it with the flags day=2, clock=07:15, battery=40. For the survival series. |
| `highlight` | Highlight colour | select | `orange` | orange, yellow, red, green, cyan, accent | The one colour on screen: the big word, the spoken word in the captions, the winner (win flag), charts and screens. Keep everything else ink. |
| `line` | Line weight | number | `16` | 8..28 step 1 | Ink thickness at full size. |
| `captions` | Captions | select | `words` | words, line, title, box, off | words = 1-3 words at a time popping in as they are said; line = the whole line, the word being said lit up; title = the caption as plain text at the top (wordless versus clips); box = the line in a white box at the top (the relatable-skit look); off = none. |
| `video` | Screen recording | file (video) | `""` |  | The recording laptop, monitor, phone and screen props show (record_screen or a tool's bundled recording). |
| `gap` | Pause between lines (s) | number | `0.08` | 0..1.5 step 0.02 |  |
| `voiceover` | Voice-over | toggle | `true` |  | On-device AI voice (Kokoro). Generated on preview and render. |
| `voice` | Voice | select | `am_michael` | am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then. |
| `voice_standin` | Fallback voice | text (hidden) | `""` |  | The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). |
| `voice_free` | Rendered with the free voice | text (hidden) | `""` |  | Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. |
| `voice_speed` | Voice speed | number | `1.2` | 0.7..1.5 step 0.05 |  |
| `voice_pitch` | Voice pitch | number | `0` | -3..3 step 0.25 | Semitones: below 0 is deeper, above 0 is higher. |
| `voice_warmth` | Voice warmth | number | `0` | -6..6 step 0.5 | More or less low end, in dB. |
| `voice_clarity` | Voice clarity | number | `0` | -6..6 step 0.5 | More or less high end, in dB. |
| `voice_blend` | Blend with | select | `none` | none, am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | A second voice mixed into the first (still one voice for the whole reel). |
| `voice_blend_amount` | Blend amount | number | `0` | 0..0.9 step 0.05 | Share of the second voice: 0.3 = 30%. |
| `voice_volume` | Voice volume | number | `1` | 0..1.5 step 0.05 |  |
| `sfx` | Sound effects | toggle | `true` |  | Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice. |
| `sfx_volume` | Effects volume | number | `0.45` | 0..1 step 0.05 |  |
| `ambience` | Place sound | select | `auto` | auto, off | auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects. |
| `bed` | Background music | select | `lofi` | none, lofi, ambient, pulse, phonk, goofy, creepy | Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel. |
| `bed_volume` | Music level | number | `0.35` | 0..1 step 0.05 | Level in the gaps between lines; it drops to about 40% of this while someone talks. |
| `vo_cache` | Voice cache | longtext (hidden) | `""` |  |  |
| `wps` | Reading speed (words/s) | number | `3` | 1.5..8 step 0.1 | How fast the captions go when there is no voice. |
| `motion` | Motion | select (hidden) | `calm` | calm, kinetic |  |
| `loop` | Loop back to the opening | toggle | `true` |  | The last beat runs back into the first (no end card). |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `0` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `""` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `blox`: Blocky avatars

One or two blocky game-style avatars in a small 3D world (a studded baseplate, a park, an obby path over lava, a city street) acting it out with stiff, snappy moves: narrated rants and stories, wordless two-avatar skits with chat bubbles, or a dance under one relatable line. Captions, a big word, name tags over the heads, a moving camera.

Inspired by: Blocky-avatar animation shorts (the Roblox-style story, rant and skit channels): one recognisable avatar, quick cuts, a new move on every line

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `beats` | Beats | lines | `1 \| Your PC is not slow. It is *busy*. \| shrug \| BRO? \| question \| \| cam=close<br>1 \| Every app you install asks to start with Windows. \| point \| \| sign=START ME<br>1 \| Launchers. Updaters. Chat apps. They all said yes for you. \| angry \| \| \| \| cam=low<br>1 \| So your PC starts twenty things before it starts you. \| run \| \| \| \| cam=far<br>1 \| Open Task Manager. Startup apps. Turn off what you never use. \| type \| \| \| \| push<br>1 \| Same PC. Faster start. \| cheer \| FAST \| trophy \| \| win<br>1 \| Save this for your next fresh install. \| thumbsup` |  | One beat per line: seconds \| caption \| move \| word \| props \| say \| flags. caption = the on-screen text (captions setting) and, by default, what the voice reads (say = something else to read, - = silent). move = what the avatar does: idle, talk, point, present, shrug, shock, cheer, think, wave, facepalm, sad, laugh, thumbsup, angry, walk, run, jump, dance, groove, spin, sit, type, phone, sleep, fall. The moves are stiff and snappy on purpose (straight arms and legs, a quick snap into each one); the face changes with the move and the mouth moves while the line is read. walk and run turn the avatar sideways and slide the world past; sit brings a block to sit on, type a desk and a laptop, phone a phone, sleep lies down. Two avatars: "moveA/moveB", e.g. "sad/dance"; the names field puts a name tag over each head; one move = both do it. word = a big word that pops in over the scene ("FREE", "BRO?", "3 AM"), empty = none. props (; between them, B: = avatar B's): sign, bubble, think, question, exclaim, screen, coin, robot, crate, trophy, zzz. sign=TEXT (a sign held over the head), bubble=text (a chat bubble over the head: what that avatar says, never read out), think=text (a thought bubble), question / exclaim (a big ? or ! over the head), coin (a spinning coin beside the avatar), robot (a little helper robot hovering beside it, for "the AI does it"), crate, trophy (on the ground next to the avatar, or between the two), zzz. screen=second shows the screen recording (video field) on a big panel over the scene from that second, "screen=12.5 @0.7,0.3 x2" zoomed on a point: use it for real app footage people must read (point + screen = the avatar points up at it). Flags: cam=close (on the one talking) / cam=a / cam=b / cam=wide / cam=low (from below, looking up: the big moment) / cam=far (small avatar, big world: openers and walking), orbit (the camera circles slowly), push (slow push-in), win or win=a / win=b (that avatar wins: a burst behind it and its name lights up), who=b (avatar B speaks), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now. |
| `names` | Name tags | text | `""` |  | The name over each head: "Me;My PC" for two avatars, or one name. Empty = none. A ; here, or a "moveA/moveB" beat, puts two avatars on stage. |
| `avatar` | Avatar | text | `skin=tan;shirt=#F97316;pants=#1F2937;hair=swoop:#2B1B10;print=bolt` |  | What avatar A looks like, ; between the parts: skin=light\|tan\|brown\|dark (or #RRGGBB), shirt=#RRGGBB, pants=#RRGGBB, hair=none\|short\|swoop\|long\|spiky with its colour after a colon (hair=swoop:#2B1B10), hat=none\|cap\|beanie\|crown\|tophat\|headphones (hat=cap:#F97316), print=none\|stripe\|star\|bolt (on the shirt), wear=shades+backpack+cape (any of them, + between). Keep one look per series so the account is recognisable. |
| `avatar_b` | Second avatar | text | `skin=brown;shirt=#22B8A6;pants=#111827;hair=short:#15121C;hat=headphones:#EDEDF2` |  | Avatar B (two-avatar reels), written the same way. |
| `set` | World | select | `baseplate` | baseplate, park, obby, city | baseplate = a studded grey plate with a few big coloured blocks; park = grass, blocky trees, a path and a bench; obby = a rainbow path over lava with floating platforms; city = a pavement, buildings and a road. |
| `time` | Time of day | select | `day` | day, sunset, night | day, sunset, or night (stars, lit windows). |
| `highlight` | Highlight colour | select | `yellow` | yellow, green, orange, red, cyan, white, accent | The big word, the spoken word in the captions, signs, the winner's burst and name. |
| `captions` | Captions | select | `words` | words, line, title, off | words = 1-3 words at a time popping in as they are said; line = the whole line, the word being said lit up; title = the caption as plain text at the top (wordless skits and dances); off = none. |
| `video` | Screen recording | file (video) | `""` |  | The recording a screen prop shows (record_screen or a tool's bundled recording). |
| `gap` | Pause between lines (s) | number | `0.15` | 0..1.5 step 0.02 |  |
| `voiceover` | Voice-over | toggle | `true` |  | On-device AI voice (Kokoro). Generated on preview and render. |
| `voice` | Voice | select | `am_michael` | am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then. |
| `voice_standin` | Fallback voice | text (hidden) | `""` |  | The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). |
| `voice_free` | Rendered with the free voice | text (hidden) | `""` |  | Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. |
| `voice_speed` | Voice speed | number | `1.2` | 0.7..1.5 step 0.05 |  |
| `voice_pitch` | Voice pitch | number | `0` | -3..3 step 0.25 | Semitones: below 0 is deeper, above 0 is higher. |
| `voice_warmth` | Voice warmth | number | `0` | -6..6 step 0.5 | More or less low end, in dB. |
| `voice_clarity` | Voice clarity | number | `0` | -6..6 step 0.5 | More or less high end, in dB. |
| `voice_blend` | Blend with | select | `none` | none, am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | A second voice mixed into the first (still one voice for the whole reel). |
| `voice_blend_amount` | Blend amount | number | `0` | 0..0.9 step 0.05 | Share of the second voice: 0.3 = 30%. |
| `voice_volume` | Voice volume | number | `1` | 0..1.5 step 0.05 |  |
| `sfx` | Sound effects | toggle | `true` |  | Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice. |
| `sfx_volume` | Effects volume | number | `0.5` | 0..1 step 0.05 |  |
| `ambience` | Place sound | select | `auto` | auto, off | auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects. |
| `bed` | Background music | select | `goofy` | none, lofi, ambient, pulse, phonk, goofy, creepy | Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel. |
| `bed_volume` | Music level | number | `0.3` | 0..1 step 0.05 | Level in the gaps between lines; it drops to about 40% of this while someone talks. |
| `vo_cache` | Voice cache | longtext (hidden) | `""` |  |  |
| `wps` | Reading speed (words/s) | number | `3` | 1.5..8 step 0.1 | How fast the captions go when there is no voice. |
| `motion` | Motion | select (hidden) | `calm` | calm, kinetic |  |
| `loop` | Loop back to the opening | toggle | `true` |  | The last beat runs back into the first (no end card). |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `0` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `""` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `slides`: Slideshow

Slides to swipe through: a cover with the hook, one point per slide (text, a picture, or a frame of a screen recording), a closing slide. render_slides saves them as pictures for a photo post (an Instagram carousel, a TikTok photo post, Threads, Facebook, X); render_reel makes the same slides a video with music.

Inspired by: TikTok photo slideshows and Instagram carousels: lists, step-by-steps and cheat sheets people save and send

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `beats` | Slides | lines | `3 \| 4 Windows settings to turn *off* today \| text \| WINDOWS 11 \| Each one takes ten seconds<br>3.5 \| 1. Startup apps \| text \| \| Open Task Manager / Go to Startup apps / Turn off what you never use<br>3.5 \| 2. Background recording \| text \| \| Settings / Gaming / Captures / Record what happened: off<br>3.5 \| 3. Visual effects \| text \| \| Search "performance" / Adjust the appearance of Windows / Adjust for best performance<br>3.5 \| 4. Pointer precision \| text \| \| Mouse settings / Additional mouse settings / Untick Enhance pointer precision<br>3 \| Save this for your next *fresh install* \| end \| Save it \| One PC tip a day` |  | One slide per line: seconds \| title \| kind \| a \| b \| say \| flags. seconds = how long it shows in the video version. *word* = highlight colour. Kinds: text (a = a small caps line above the title, like "STEP 1" or the topic; b = the text under it; " / " between parts makes a list) · image (a = a picture file; b = the text under it) · screen (one frame of the screen recording in the video field: a = its second; b = the text under it). A picture or a frame can show only a part of itself, so the panel that matters reads on a phone: after the file or the second, "@0.7,0.3 x2" = 2x around that point, or "@0.05,0.2,0.4,0.7" = that area (x,y of its top-left corner, then its width and height), all as fractions of the frame · photo (the TikTok photo-slideshow look: a = a picture file that fills the whole slide, the title written on it the way TikTok's own text looks, b = a smaller line under it; flags: pos=30 puts the text 30% down the slide (default 50), style=outline / shadow / plain / box for this slide, and to make the picture your own: "@..." crop, flip (mirrored), bw, warm, cool, grain, dim=0.3 (darker, 0-0.8), blur=8) · end (the closing slide: a = a button-like word such as "Save it", b = a line under it; the logo shows above when the reel has one). The first slide is the cover: its title is drawn biggest and is what people see in the feed, so it carries the hook. Flag over = the picture fills the whole slide with the text on top (image and screen slides). Keep each slide to one idea: a title of 2-8 words and at most 3 short lines. say = what the voice reads on that slide when voice-over is on (default: the title). Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now. |
| `look` | Look | select | `dark` | dark, light, color | dark = white text on near-black with the accent glow; light = dark text on off-white; color = white text on the accent colour. |
| `font` | Lettering | select | `bold` | bold, brand | bold = a heavy round sans, the way text reads on TikTok and Instagram; brand = the squarer brand face. |
| `align` | Text | select | `left` | left, center |  |
| `text_style` | Text on photos | select | `outline` | outline, shadow, plain, box | How the words sit on photo slides, like TikTok's own text: outline = a dark edge around each letter; shadow = a soft shadow; plain = nothing; box = each line on a solid label. |
| `text_color` | Photo text colour | text | `#FFFFFF` |  | The colour of the words on photo slides (hex). With box it is the label's colour. |
| `text_size` | Photo text size | select | `medium` | small, medium, large |  |
| `footer` | Footer | text | `""` |  | A small line at the bottom of every slide: the account's handle ("@name"), so a slide that gets sent around still says whose it is. |
| `counter` | Slide numbers | toggle | `true` |  | "2/6" in the bottom corner. |
| `video` | Screen recording | file (video) | `""` |  | The recording screen slides take their frame from (record_screen makes one; the user's brand profile names a tool's bundled one). |
| `gap` | Pause after a line (s) | number (hidden) | `0.35` | 0..1.5 step 0.05 |  |
| `voiceover` | Voice-over | toggle | `false` |  | On-device AI voice (Kokoro). Generated on preview and render. |
| `voice` | Voice | select | `am_michael` | am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then. |
| `voice_standin` | Fallback voice | text (hidden) | `""` |  | The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). |
| `voice_free` | Rendered with the free voice | text (hidden) | `""` |  | Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. |
| `voice_speed` | Voice speed | number | `1.2` | 0.7..1.5 step 0.05 |  |
| `voice_pitch` | Voice pitch | number | `0` | -3..3 step 0.25 | Semitones: below 0 is deeper, above 0 is higher. |
| `voice_warmth` | Voice warmth | number | `0` | -6..6 step 0.5 | More or less low end, in dB. |
| `voice_clarity` | Voice clarity | number | `0` | -6..6 step 0.5 | More or less high end, in dB. |
| `voice_blend` | Blend with | select | `none` | none, am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | A second voice mixed into the first (still one voice for the whole reel). |
| `voice_blend_amount` | Blend amount | number | `0` | 0..0.9 step 0.05 | Share of the second voice: 0.3 = 30%. |
| `voice_volume` | Voice volume | number | `1` | 0..1.5 step 0.05 |  |
| `sfx` | Sound effects | toggle | `true` |  | Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice. |
| `sfx_volume` | Effects volume | number | `0.4` | 0..1 step 0.05 |  |
| `ambience` | Place sound | select | `auto` | auto, off | auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects. |
| `bed` | Background music | select | `lofi` | none, lofi, ambient, pulse, phonk, goofy, creepy | Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel. |
| `bed_volume` | Music level | number | `0.5` | 0..1 step 0.05 | Level in the gaps between lines; it drops to about 40% of this while someone talks. |
| `vo_cache` | Voice cache | longtext (hidden) | `""` |  |  |
| `wps` | Reading speed (words/s) | number (hidden) | `3.4` | 1.5..8 step 0.1 |  |
| `motion` | Motion | select (hidden) | `calm` | calm, kinetic |  |
| `loop` | Loop | toggle | `true` |  | The video version replays from the cover (no end card: the closing slide is the end). |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `0` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `""` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `duo`: Ask the AI

Two low-poly 3D characters in a small room: a person asks, the AI character answers. A full-screen cold open (the claim, the question, "three parts"), then a board comes down over the top half with the parts as tabs and one animated diagram per line while the two keep talking underneath. Ends on a send-this card.

Inspired by: Explainer reels built as a conversation with an AI character: a claim people are already talking about, answered in three named parts with a fact check last

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `beats` | Lines | lines | `1 \| One Windows setting is *messing with your aim*. \| chip \| YOUR AIM \| 1 SETTING<br>1.5 \| wait, which one? \| none \| \| \| \| who=a<br>1 \| Let me show you. *Three parts*. \| none \| \| \| \| act=present<br>1 \| It is called *Enhance pointer precision*. On by default. \| title \| Enhance pointer precision \| Windows mouse settings \| \| part=1<br>1 \| Move fast, and the cursor flies *further*. Same hand, different distance. \| steps \| Same hand movement;Slow swipe: short;Fast swipe: far<br>1.5 \| so it is acceleration? \| none \| \| \| \| who=a<br>1 \| Exactly. *Mouse acceleration*. \| stamp \| ACCELERATION \| built into Windows<br>1 \| Open Settings. Bluetooth and devices. Mouse. \| steps \| Settings;Bluetooth & devices;Mouse \| \| \| part=2<br>1 \| Additional mouse settings, Pointer Options. *Untick it*. \| steps \| Additional mouse settings;Pointer Options;!Enhance pointer precision<br>1.5 \| and now I never miss? \| none \| \| \| \| who=a part=3<br>1 \| No. But the same move lands in the *same spot*. Every time. \| stamp \| CONSISTENT \| not a skill upgrade \| \| act=shrug<br>3 \| Send this to the friend who blames his mouse \| end \| Follow for *part two* \| one PC fix a day` |  | One line per row: seconds \| line \| visual \| a \| b \| say \| flags. line = the caption and what the voice reads (*word* = highlight; say = something else to read, - = silent). Who talks: the AI character, unless the flag who=a makes it the asker's line. With a second voice (asker_voice, which the hub fills in when the user has two voices) the asker's lines are spoken in it: write them to be heard, a short question or a full sentence, seconds 1. Without one they are speech bubbles and are not read out: 2-6 words, about 1.5 seconds. The reel opens full screen on the two of them (the cold open: the claim, the asker's question, the promise of the parts). The flag part=1 on a line brings the board down with part 1 open; part=2, part=3 move on (the parts field names the tabs). full = this line is full screen again (a reaction, the last exchange). visual = what the board shows from this line on, kept by the lines after it until one names a new visual: any of the story preset's diagrams with the same a and b (title, number, steps, bars, card, stamp, chart, flow, wallet, coin, dots, follow, poll, lag, screen = the screen recording in the video field from second a) or none. On a full-screen line: chip (a = a big word or number, b = a small tag under it; a card in the top corner that stays for the rest of the cold open) or none. The last line: visual end (line = the "send this to..." sentence, a = the next step such as "Comment *GUIDE* for the steps" or the link, b = a small line). Other flags: cam=wide / cam=a / cam=b (full-screen lines: default wide on the first, then on whoever talks), act=<move> for the one talking (talk, point, present, shrug, shock, cheer, think, wave, facepalm, sad, laugh), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now. |
| `parts` | Parts | text | `What it is;How to turn it off;Does it matter?` |  | The board's tabs, ; between them (two to four, three reads best). The last one is the honest check: "Is it real?", "Does it matter?", "What it costs". |
| `board_title` | Board title | text | `THE AIM FIX` |  | Small caps line in the board's corner: the episode's name. |
| `set` | Room | select | `studio` | studio, diner, terminal | studio = a warm podcast desk with a slat wall; diner = a night booth with a neon window; terminal = a dark room lit by green screens. |
| `sign` | Wall sign | text | `ASK the mascot` |  | The glowing sign on the wall: the series' name, two or three words. |
| `char_name` | AI character name | text | `the mascot` |  |  |
| `char_color` | AI character colour | text | `#8B5CF6` |  | Body colour as #RRGGBB (the brand colour). |
| `asker_color` | Asker's hoodie | text | `#2F6F6A` |  | #RRGGBB |
| `asker_skin` | Asker's skin | select | `brown` | light, tan, brown, dark |  |
| `asker_voice` | Asker's voice | text | `""` |  | A second voice, for the asker's lines only ("el:<voice id>" or the voice's name; the same kind of voice as the reel's). A new reel gets the user's other voice by itself: leave it alone. "none" = no second voice. |
| `asker_speaks` | Asker speaks | toggle | `false` |  | Only without a second voice. Off = the asker's lines are speech bubbles and only the AI character is heard. On = the reel's voice reads them too. |
| `captions` | Captions | select | `line` | line, words, off | line = a few words at a time with the word being said lit up; words = one to three words popping in. |
| `highlight` | Highlight colour | select | `yellow` | yellow, accent, green, white | The word being said, the open tab and *marked* words. |
| `video` | Screen recording | file (video) | `""` |  | The recording screen lines show on the board (record_screen makes one; the user's brand profile names a tool's bundled one). |
| `gap` | Pause between lines (s) | number | `0.12` | 0..1.5 step 0.02 |  |
| `voiceover` | Voice-over | toggle | `true` |  | On-device AI voice (Kokoro). Generated on preview and render. |
| `voice` | Voice | select | `am_michael` | am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then. |
| `voice_standin` | Fallback voice | text (hidden) | `""` |  | The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). |
| `voice_free` | Rendered with the free voice | text (hidden) | `""` |  | Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. |
| `voice_speed` | Voice speed | number | `1.2` | 0.7..1.5 step 0.05 |  |
| `voice_pitch` | Voice pitch | number | `0` | -3..3 step 0.25 | Semitones: below 0 is deeper, above 0 is higher. |
| `voice_warmth` | Voice warmth | number | `0` | -6..6 step 0.5 | More or less low end, in dB. |
| `voice_clarity` | Voice clarity | number | `0` | -6..6 step 0.5 | More or less high end, in dB. |
| `voice_blend` | Blend with | select | `none` | none, am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | A second voice mixed into the first (still one voice for the whole reel). |
| `voice_blend_amount` | Blend amount | number | `0` | 0..0.9 step 0.05 | Share of the second voice: 0.3 = 30%. |
| `voice_volume` | Voice volume | number | `1` | 0..1.5 step 0.05 |  |
| `sfx` | Sound effects | toggle | `true` |  | Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice. |
| `sfx_volume` | Effects volume | number | `0.4` | 0..1 step 0.05 |  |
| `ambience` | Place sound | select | `auto` | auto, off | auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects. |
| `bed` | Background music | select | `lofi` | none, lofi, ambient, pulse, phonk, goofy, creepy | Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel. |
| `bed_volume` | Music level | number | `0.3` | 0..1 step 0.05 | Level in the gaps between lines; it drops to about 40% of this while someone talks. |
| `vo_cache` | Voice cache | longtext (hidden) | `""` |  |  |
| `wps` | Reading speed (words/s) | number | `3` | 1.5..8 step 0.1 | How fast the captions go when there is no voice. |
| `motion` | Motion | select (hidden) | `calm` | calm, kinetic |  |
| `theme` | Look | select (hidden) | `dark` | dark, light |  |
| `card_by` | Card maker line | text | `""` |  | Small line under the product name on card lines. |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `0` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `""` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `morph`: UI motion

One rounded shape morphs through 8 to 12 app states (a button, a toggle, a loader, a notification, a player, a chart, the app's own screen, the logo) with a springy, overshooting move on every change and a cursor that clicks it just before, all cut to the beat of the music. Wordless, loops.

Inspired by: Coded motion-design reels (one shape, a cursor, a new UI state on every beat at 120 BPM), the most-saved free video prompt on X in 2026

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `beats` | States | lines | `1 \| \| button \| Get started<br>1 \| Loading \| loader<br>1 \| Dark mode \| toggle<br>1 \| Volume \| slider \| 80<br>1 \| \| search \| example.com<br>1 \| \| notify \| Acme \| Your setup is ready.<br>1 \| This week \| graph \| 3,5,4,7,6,11<br>1 \| Now playing \| player \| Night drive \| Acme<br>1 \| \| tabs \| Home;Tools;Profile \| 2<br>1 \| \| icon \| K<br>1.5 \| \| logo` |  | One UI state per row: seconds \| label \| state \| a \| b \| say \| flags. The one shape on screen becomes each state in turn, with a springy morph, and the cursor clicks it just before every change. seconds: keep to the beat. At 120 BPM a beat is 0.5 s, so 1 (two beats) for most states, 0.5 for a quick one, 1.5 or 2 to let one breathe; 8 to 12 states in all. label = a small line under the shape naming what it is ("Dark mode", "Upload"), empty = none (*word* = the accent colour). States and what a and b are: button (a = its text) · pill (a = a short tag, "New") · toggle (switches on) · checkbox (ticks) · slider (a = where it ends, 0-100) · loader (a spinner) · progress (a = where it fills to, 0-100) · search (a = what gets typed) · input (a = what gets typed, b = the field's name, "Email") · notify (a notification: a = title, b = the message) · panel (a card: a = title, b = the line under it) · player (a = the track, b = the artist) · graph (a = the values, "3,5,4,8,12", drawn as a line) · message (a chat bubble: a = the text) · avatar (a = initials) · tabs (a = "Home;Search;Profile", b = the tab it moves to, 1-3) · icon (an app icon: a = one letter or a short word) · window (the screen recording in the video field: a = its start second) · logo (the logo field's picture, or the brand's) · word (a = one big word). Flags: fill=accent / fill=surface / fill=ink / fill=<6 hex digits> (the shape's colour for this state; buttons, pills, icons and logos are accent by default, the rest the surface colour), noclick (changes without a click), and the effects. say = a voice line, only with voice-over on (it is off by default: these are music only). Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now. |
| `title` | Title | text | `""` |  | An optional line at the top for the whole reel ("one button, *ten* jobs"). *word* = the accent colour. Most of these run with none. |
| `look` | Look | select | `dark` | dark, light | dark = a near-black stage with a white shape; light = a pale grey stage with a white shape. |
| `cursor` | Cursor | toggle | `true` |  | The pointer that clicks every change. |
| `counter` | State numbers | toggle | `false` |  | "03 / 10" under the shape. |
| `bpm` | Tempo (BPM) | number | `120` | 60..180 step 1 | The music's tempo; the shape breathes on every beat. Keep each state a whole number of beats (at 120: 0.5, 1, 1.5, 2 s). |
| `video` | Screen recording | file (video) | `""` |  | What a window state shows (record_screen or a tool's bundled recording). |
| `gap` | Pause between lines (s) | number (hidden) | `0.1` | 0..1.5 step 0.02 |  |
| `voiceover` | Voice-over | toggle | `false` |  | On-device AI voice (Kokoro). Generated on preview and render. |
| `voice` | Voice | select | `am_michael` | am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then. |
| `voice_standin` | Fallback voice | text (hidden) | `""` |  | The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). |
| `voice_free` | Rendered with the free voice | text (hidden) | `""` |  | Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. |
| `voice_speed` | Voice speed | number | `1.2` | 0.7..1.5 step 0.05 |  |
| `voice_pitch` | Voice pitch | number | `0` | -3..3 step 0.25 | Semitones: below 0 is deeper, above 0 is higher. |
| `voice_warmth` | Voice warmth | number | `0` | -6..6 step 0.5 | More or less low end, in dB. |
| `voice_clarity` | Voice clarity | number | `0` | -6..6 step 0.5 | More or less high end, in dB. |
| `voice_blend` | Blend with | select | `none` | none, am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | A second voice mixed into the first (still one voice for the whole reel). |
| `voice_blend_amount` | Blend amount | number | `0` | 0..0.9 step 0.05 | Share of the second voice: 0.3 = 30%. |
| `voice_volume` | Voice volume | number | `1` | 0..1.5 step 0.05 |  |
| `sfx` | Sound effects | toggle | `true` |  | Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice. |
| `sfx_volume` | Effects volume | number | `0.55` | 0..1 step 0.05 |  |
| `ambience` | Place sound | select | `auto` | auto, off | auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects. |
| `bed` | Background music | select | `pulse` | none, lofi, ambient, pulse, phonk, goofy, creepy | Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel. |
| `bed_volume` | Music level | number | `0.75` | 0..1 step 0.05 | Level in the gaps between lines; it drops to about 40% of this while someone talks. |
| `vo_cache` | Voice cache | longtext (hidden) | `""` |  |  |
| `wps` | Reading speed (words/s) | number (hidden) | `3` | 1.5..8 step 0.1 |  |
| `motion` | Motion | select (hidden) | `calm` | calm, kinetic |  |
| `loop` | Loop | toggle | `true` |  | The last state morphs back into the first, so it replays with no seam (no end card). |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `0` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `""` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `lecture`: Lecture

A one-minute lesson: the brand's character talks in the bottom-right corner like a teacher while a board over the rest of the frame builds the lesson, a title, steps, a number or a stamp landing on the exact word that names it. Captions between the board and the teacher.

Inspired by: Talking-teacher explainer reels (a presenter in the corner, a diagram building above, one step per sentence): 45-60 s, one lesson each

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `beats` | Lines | lines | `1 \| Windows has a mouse setting called *Enhance pointer precision*. \| title \| Enhance pointer precision \| Windows mouse setting \| \| at=enhance<br>1 \| It is on by default, on almost every PC. \| stamp \| ON \| by default \| \| at=default<br>1 \| It speeds the cursor up when you move your hand fast. \| steps \| Slow swipe: short;Fast swipe: far;Same hand distance \| \| \| at=speeds<br>1 \| That is called *mouse acceleration*. \| stamp \| ACCELERATION \| built into Windows \| \| at=acceleration<br>1 \| So the same flick lands in a *different spot* every time. \| none<br>1 \| To turn it off, open Settings, Bluetooth and devices, Mouse. \| steps \| Settings;Bluetooth & devices;Mouse \| \| \| clear at=settings<br>1 \| Then Additional mouse settings, Pointer Options, and untick it. \| steps \| Additional mouse settings;Pointer Options;!Enhance pointer precision \| \| \| at=additional<br>1 \| Now your hand decides where the cursor goes. Not your speed. \| stamp \| CONSISTENT \| same move, same spot \| \| at=hand<br>3 \| Save this for your next match \| end \| Follow for *one fix a day* \| example.com` |  | One line per row: seconds \| line \| visual \| a \| b \| say \| flags. line = the caption and what the teacher says (*word* = highlight; say = something else to read, - = silent). visual = what lands on the board with this line, and stays there under the lines after it until one brings a new one: any of the story preset's diagrams with the same a and b (title, number, steps, bars, card, stamp, chart, flow, wallet, coin, dots, follow, poll, lag, screen = the screen recording in the video field from second a) or none (keep what is up). Say each idea out loud before or as it lands, never after. at=<word> makes the card land on that word of the line instead of at its start ("at=acceleration", the word as written, no spaces); the board keeps the last card until then. clear = the board empties (a new section). The last line: visual end (line = the closing sentence, a = the next step such as "Follow for *part two*", b = a small line). Other flags: act=<move> for the teacher (talk, point, present, shrug, shock, cheer, think, wave, facepalm, sad, laugh; default: present when a card lands, talk otherwise), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now. |
| `topic` | Lesson name | text | `MOUSE SETTINGS 101` |  | Small caps line in the board's corner: the lesson or the series ("PC BASICS #4"). |
| `board` | Board | select | `paper` | paper, dark, chalk | paper = a cream page with faint rules (dark ink); dark = a slate board; chalk = a green chalkboard. |
| `art` | Teacher | select | `cartoon` | cartoon, 3d | How the character is drawn: cartoon (flat toon shading) or 3d (soft lighting). |
| `char_name` | Name tag | text | `the mascot` |  | The teacher's name under them. Empty = none. |
| `char_color` | Teacher colour | text | `#8B5CF6` |  | Body colour as #RRGGBB (the brand colour). |
| `highlight` | Highlight colour | select | `yellow` | yellow, green, orange, accent | The word being said, the lesson name and *marked* words. |
| `captions` | Captions | select | `line` | line, words, off | line = a few words at a time with the word being said lit up; words = one to three words popping in. |
| `video` | Screen recording | file (video) | `""` |  | The recording screen lines show on the board (record_screen makes one; the user's brand profile names a tool's bundled one). |
| `gap` | Pause between lines (s) | number | `0.12` | 0..1.5 step 0.02 |  |
| `voiceover` | Voice-over | toggle | `true` |  | On-device AI voice (Kokoro). Generated on preview and render. |
| `voice` | Voice | select | `am_michael` | am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then. |
| `voice_standin` | Fallback voice | text (hidden) | `""` |  | The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). |
| `voice_free` | Rendered with the free voice | text (hidden) | `""` |  | Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. |
| `voice_speed` | Voice speed | number | `1.2` | 0.7..1.5 step 0.05 |  |
| `voice_pitch` | Voice pitch | number | `0` | -3..3 step 0.25 | Semitones: below 0 is deeper, above 0 is higher. |
| `voice_warmth` | Voice warmth | number | `0` | -6..6 step 0.5 | More or less low end, in dB. |
| `voice_clarity` | Voice clarity | number | `0` | -6..6 step 0.5 | More or less high end, in dB. |
| `voice_blend` | Blend with | select | `none` | none, am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | A second voice mixed into the first (still one voice for the whole reel). |
| `voice_blend_amount` | Blend amount | number | `0` | 0..0.9 step 0.05 | Share of the second voice: 0.3 = 30%. |
| `voice_volume` | Voice volume | number | `1` | 0..1.5 step 0.05 |  |
| `sfx` | Sound effects | toggle | `true` |  | Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice. |
| `sfx_volume` | Effects volume | number | `0.4` | 0..1 step 0.05 |  |
| `ambience` | Place sound | select | `auto` | auto, off | auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects. |
| `bed` | Background music | select | `lofi` | none, lofi, ambient, pulse, phonk, goofy, creepy | Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel. |
| `bed_volume` | Music level | number | `0.25` | 0..1 step 0.05 | Level in the gaps between lines; it drops to about 40% of this while someone talks. |
| `vo_cache` | Voice cache | longtext (hidden) | `""` |  |  |
| `wps` | Reading speed (words/s) | number | `3` | 1.5..8 step 0.1 | How fast the captions go when there is no voice. |
| `motion` | Motion | select (hidden) | `calm` | calm, kinetic |  |
| `card_by` | Card maker line | text | `""` |  | Small line under the product name on card lines. |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `0` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `""` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `space`: Space what if

A "what if" explainer in flat, bright space scenes drawn in code: a turning Earth, the Sun blinking out, planets side by side at their real sizes, an orbit, an impact, a black hole, a counting clock, with a small astronaut mascot and narration timed to the word.

Inspired by: Kurzgesagt-style "what if" space shorts (one impossible question, answered step by step with real numbers): 25-40 s, a new scene every line or two

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `beats` | Lines | lines | `1 \| What if the Sun *vanished* right now? \| title \| What if the Sun *vanished*? \| right now<br>1 \| For *8 minutes and 20 seconds*, nothing would happen. \| clock \| 0:00 \| 8:20<br>1 \| That is how long sunlight takes to reach us. \| orbit<br>1 \| Then the sky goes *dark*, all at once. \| sun \| gone<br>1 \| And Earth stops orbiting. It flies off in a *straight line*. \| orbit \| gone<br>1 \| The only light left on Earth would be our cities. \| earth \| dark \| \| \| cam=close<br>1 \| Within a week the surface falls below *minus 18 degrees*. \| number \| -18°C \| average surface temperature<br>1 \| The tops of the oceans freeze over. \| earth \| ice<br>1 \| But deep under the ice, they stay liquid for a *very long time*. \| astronaut \| point` |  | One scene per row: seconds \| line \| scene \| a \| b \| say \| flags. line = the caption and what the voice reads (*word* = highlight; say = something else to read, - = silent). A new scene every line or two, a cut on a new idea, 25-40 s in all. Scenes and what a and b are: title (a = the question, big, "What if the Sun *vanished*?"; b = a small line) · earth (a = normal, dark = no sunlight, only city lights, ice = frozen over, hot = scorched; b = a label) · sun (a = normal, gone = it blinks out during the line, giant = a red giant) · moon (b = a label) · planet (a = mercury, venus, mars, jupiter, saturn, uranus, neptune or pluto; b = a label) · orbit (Earth going round the Sun; a = gone = the Sun vanishes halfway and the Earth flies off in a straight line) · impact (an asteroid hits the Earth; a = a label for the rock, "10 km") · blackhole (a = a label) · compare (bodies side by side at their real sizes: a = "earth;jupiter" or "moon;earth;mars", up to 4; b = a caption under them) · number (a = a big number or amount, it counts up; b = what it is) · clock (a timer counting: a = from, b = to, "0:00" and "8:20") · surface (the astronaut standing on a planet: a = day, night, ice or mars) · astronaut (the mascot full size: a = wave, point, shock or float). Flags: cam=close (push in on the scene), cam=far (pull back), cam=drift (slide sideways), astro (the astronaut floats in front of this scene), pause=0.6, speed=0.95, and the effects. Every fact and number said is real and checked; the scenes are drawings, not to scale unless the scene is compare. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now. |
| `sky` | Sky | select | `navy` | navy, purple, black | The space behind every scene: navy, purple or near black, with stars and two soft clouds in the brand colours. |
| `highlight` | Highlight colour | select | `yellow` | yellow, orange, cyan, white, accent | The word being said, *marked* words and the big numbers. |
| `mascot` | Astronaut | select | `on` | on, off | on = the astronaut floats small in the corner of most scenes (the astro flag brings it in front, bigger). |
| `captions` | Captions | select | `words` | words, line, off | words = one to three words popping in; line = a few words at a time with the word being said lit up. |
| `gap` | Pause between lines (s) | number | `0.1` | 0..1.5 step 0.02 |  |
| `voiceover` | Voice-over | toggle | `true` |  | On-device AI voice (Kokoro). Generated on preview and render. |
| `voice` | Voice | select | `am_michael` | am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then. |
| `voice_standin` | Fallback voice | text (hidden) | `""` |  | The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). |
| `voice_free` | Rendered with the free voice | text (hidden) | `""` |  | Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. |
| `voice_speed` | Voice speed | number | `1.2` | 0.7..1.5 step 0.05 |  |
| `voice_pitch` | Voice pitch | number | `0` | -3..3 step 0.25 | Semitones: below 0 is deeper, above 0 is higher. |
| `voice_warmth` | Voice warmth | number | `0` | -6..6 step 0.5 | More or less low end, in dB. |
| `voice_clarity` | Voice clarity | number | `0` | -6..6 step 0.5 | More or less high end, in dB. |
| `voice_blend` | Blend with | select | `none` | none, am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | A second voice mixed into the first (still one voice for the whole reel). |
| `voice_blend_amount` | Blend amount | number | `0` | 0..0.9 step 0.05 | Share of the second voice: 0.3 = 30%. |
| `voice_volume` | Voice volume | number | `1` | 0..1.5 step 0.05 |  |
| `sfx` | Sound effects | toggle | `true` |  | Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice. |
| `sfx_volume` | Effects volume | number | `0.45` | 0..1 step 0.05 |  |
| `ambience` | Place sound | select | `auto` | auto, off | auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects. |
| `bed` | Background music | select | `ambient` | none, lofi, ambient, pulse, phonk, goofy, creepy | Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel. |
| `bed_volume` | Music level | number | `0.3` | 0..1 step 0.05 | Level in the gaps between lines; it drops to about 40% of this while someone talks. |
| `vo_cache` | Voice cache | longtext (hidden) | `""` |  |  |
| `wps` | Reading speed (words/s) | number | `2.8` | 1.5..8 step 0.1 | How fast the captions go when there is no voice. |
| `motion` | Motion | select (hidden) | `calm` | calm, kinetic |  |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `2.4` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `""` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `cutaway`: Backyard cutaway

A block of ground cut open like a cake, a house on top, turning slowly in 3D. Each line builds one thing (a pool, a basement, a bunker, a tunnel, a well), dug out on the cut face or standing on the lawn, and it stays, so the yard fills up. A tag on the newest build and a running total of what it all cost.

Inspired by: "You built it" backyard cutaway shorts (one build per line, the ground cut open to show what is under it, a cost that keeps climbing): 25-40 s

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `beats` | Lines | lines | `1 \| You just bought a house with a *big backyard*. \| none<br>1 \| First, a pool. About *$45,000* for an in-ground one. \| pool \| Pool \| $45,000<br>1 \| Then you dig a *basement* under the house. \| basement \| Basement \| $30,000<br>1 \| A well goes down until it hits *water*. \| well \| Well \| $9,000<br>1 \| Now the big one. A *bunker*, ten metres down. \| bunker \| Bunker \| $80,000 \| \| cam=close<br>1 \| And a tunnel, so you never have to go outside. \| tunnel \| Tunnel \| $60,000<br>1 \| Would you build *this*? \| none \| \| \| \| cam=wide` |  | One build per row: seconds \| line \| build \| label \| cost \| say \| flags. line = the caption and what the voice reads (*word* = highlight; say = something else to read, - = silent). Every build stays in the yard for the rest of the reel. Builds: house (the house on top; the house field puts it there from the start) · basement (a room under the house) · pool (a swimming pool, cut in half on the face) · pond · well (a stone well, its shaft down to the water) · pipe (a water main across the face) · cable (a power line under the lawn) · septic (a septic tank) · tunnel (a tunnel along the bottom, lit) · bunker (a room deep down, with a hatch and a ladder) · cave (a natural cave in the rock) · tree (a tree, its roots on the face) · garden (raised beds) · water (the water table: the rock goes wet at the bottom) · none (no new build: talk over what is there). label = a tag that points at the build ("3 m deep", "Bunker"); cost = what it costs, added to the running total in the corner ("$45,000"; empty = no total). Flags: cam=close (the camera moves in on this build), cam=top (from above), cam=front (straight at the cut face), cam=wide (back to the whole block), pause=0.6, speed=0.95, and the effects. Real prices and depths only, from a real source. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now. |
| `house` | House at the start | select | `on` | on, off | on = the house stands on the lawn from the first frame; off = an empty lawn (a house line builds it). |
| `sky` | Sky | select | `day` | day, dusk, night | The sky behind the block; at night the windows light up. |
| `total_label` | Total label | text | `TOTAL SPENT` |  | The small line over the running total (shown once a line has a cost). |
| `highlight` | Highlight colour | select | `yellow` | yellow, orange, green, white, accent | The word being said, the tags and the total. |
| `captions` | Captions | select | `words` | words, line, off | words = one to three words popping in; line = a few words at a time with the word being said lit up. |
| `gap` | Pause between lines (s) | number | `0.1` | 0..1.5 step 0.02 |  |
| `voiceover` | Voice-over | toggle | `true` |  | On-device AI voice (Kokoro). Generated on preview and render. |
| `voice` | Voice | select | `am_michael` | am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then. |
| `voice_standin` | Fallback voice | text (hidden) | `""` |  | The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). |
| `voice_free` | Rendered with the free voice | text (hidden) | `""` |  | Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. |
| `voice_speed` | Voice speed | number | `1.2` | 0.7..1.5 step 0.05 |  |
| `voice_pitch` | Voice pitch | number | `0` | -3..3 step 0.25 | Semitones: below 0 is deeper, above 0 is higher. |
| `voice_warmth` | Voice warmth | number | `0` | -6..6 step 0.5 | More or less low end, in dB. |
| `voice_clarity` | Voice clarity | number | `0` | -6..6 step 0.5 | More or less high end, in dB. |
| `voice_blend` | Blend with | select | `none` | none, am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | A second voice mixed into the first (still one voice for the whole reel). |
| `voice_blend_amount` | Blend amount | number | `0` | 0..0.9 step 0.05 | Share of the second voice: 0.3 = 30%. |
| `voice_volume` | Voice volume | number | `1` | 0..1.5 step 0.05 |  |
| `sfx` | Sound effects | toggle | `true` |  | Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice. |
| `sfx_volume` | Effects volume | number | `0.5` | 0..1 step 0.05 |  |
| `ambience` | Place sound | select | `auto` | auto, off | auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects. |
| `bed` | Background music | select | `ambient` | none, lofi, ambient, pulse, phonk, goofy, creepy | Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel. |
| `bed_volume` | Music level | number | `0.28` | 0..1 step 0.05 | Level in the gaps between lines; it drops to about 40% of this while someone talks. |
| `vo_cache` | Voice cache | longtext (hidden) | `""` |  |  |
| `wps` | Reading speed (words/s) | number | `2.8` | 1.5..8 step 0.1 | How fast the captions go when there is no voice. |
| `motion` | Motion | select (hidden) | `calm` | calm, kinetic |  |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `2.4` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `""` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `diorama`: 3D diorama

The backyard cutaway look for any story: a block of ground floats in the sky and turns slowly in 3D, on any scene base (a yard, a city block, a farm, a desert, a beach, snow, the moon, a clean studio stand). Each line adds pieces that stay (a garage, a shop, a tower, cars, people, servers, a rocket), takes some away, or makes something happen (mow the lawn, rain, snow, a storm, a fire, a flood, years passing as it all weathers and crumbles). Underground builds cut the front open. A tag on what each line added and a counter in the corner.

Inspired by: 3D diorama and "you built it" shorts (a little world that fills up one line at a time, a number that climbs, time-lapse "in 100 years" stories): 25-45 s

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `beats` | Lines | lines | `2.6 \| Day one. A garage, a desk and you. \| garage+desk+person \| Day 1 \| 1 \| \| cam=close<br>2.4 \| Your first sale comes from a table out front. \| stand \| First sale \| \| \|<br>2.4 \| Two friends join. Nobody gets paid yet. \| person*2 \| \| 3 \| \|<br>2.6 \| Year two. You rent a real shop. \| shop+van \| Year 2 \| 8 \| \| cam=close<br>2.8 \| Year four. An office, and a lot more people. \| office+crowd+lamp*2 \| Year 4 \| 40 \| \|<br>3.0 \| Year ten. The garage is gone. A tower goes up. \| -garage+-stand+-desk+tower+crane \| Year 10 \| 300 \| \| cam=low<br>2.8 \| Every big company started out this small. \| none \| \| \| \| cam=orbit` |  | One line per row: seconds \| line \| things \| label \| number \| say \| flags. line = the caption and what the voice reads (*word* = highlight; say = something else to read, - = silent). things = what this line adds, takes away or makes happen, joined with + ("shop+person*2", "-car", "tower+crane", "mow"); pieces stay for the rest of the reel. Pieces: buildings house, cabin, mansion, shop, office, tower, factory, warehouse, barn, castle, tent, shed, garage, stand · nature tree, pine, palm, bush, rock, flowers, cactus, crops, hay, volcano · vehicles car, truck, tractor, boat, rocket, van · things fence, mailbox, lamp, bench, sign, statue, fountain, flag, campfire, solar, windmill, dish, server, desk, coins, gold, chest, grill, swing, trampoline, hottub, crane, billboard, atm, money · living person, crowd, dog, cow, robot. tree*3 adds three, -tree takes the newest one away, -all clears every piece. Buildings go up floor by floor; cars, vans, trucks and tractors drive in from the edge (and drive off when taken away); people and animals wander; money = a pile of cash that grows and shrinks with the counter; volcano = a volcano (erupt makes it go off). Underground (cuts the front face open, like the backyard cutaway): basement, pool, pond, well, pipe, cable, septic, tunnel, bunker, cave, water. Actions: mow (a mower cuts the long grass in stripes), rain, snow (the ground and roofs go white), storm (rain + lightning), fire (the newest building, or on=<piece>, burns and is left charred), flood (water rises over the ground), drain (it goes down), grow (plants grow big), clear (snow, water and scorch marks go; a burnt building stays charred), night / day, launch (the rocket lifts off and flies away; "rocket+launch" on one line works), quake (the block shakes, the ground cracks, buildings are left leaning), tornado (crosses the block: people, cars and loose things go up with it, roofs come off), meteor (falls on on=<piece> or the newest building: a flash, a blast, a crater), erupt (the newest volcano, or on=volcano: lava down the sides, rocks, a smoke column), tsunami (a wave sweeps the block from the back, washes away people, cars and loose things, and leaves it flooded until drain). none = nothing new: talk over what is there. label = a tag that points at what this line added ("HQ", "Year 1"); with nothing new it is a title across the top ("100 YEARS LATER"). number = the counter in the corner: with Counter total it adds up ("$45,000", "+12 staff"), with Counter show it shows this line's value and counts to it ("2126", "1,000,000"). Flags: age=100 (years passed: paint fades, metal rusts, roofs fall in, buildings crumble to grassy mounds and a forest takes over by age=10000; people leave), season=winter/autumn/spring/summer, sky=day/dusk/night, grass=long/short, at=left/right/back/front/center (where this line's pieces go), on=<piece> (what fire, meteor, launch or erupt hits), text=ACME_HQ (the words on the signs, billboards, shop fronts, offices and towers this line adds; _ is a space), block=1 / block=2 (with Blocks two: which block the line is about; a line without one changes both), cam=close (moves in on what this line added), cam=top, cam=low, cam=front (straight at the cut face), cam=orbit (swings round), cam=wide, pause=0.6, speed=0.95, and the effects. Fields: Blocks two puts two blocks one over the other (before / after, us / them), each with its own name, weather, counter and camera; Sign text puts words on every sign and billboard. Real numbers only, from a real source. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now. |
| `set` | Scene | select | `city` | yard, park, farm, city, desert, beach, snow, forest, moon, studio | The ground the block is made of: yard, park, farm, city (paving and a road), desert, beach (sand and sea), snow, forest, moon (in space), studio (a clean stand for single objects). |
| `sky` | Sky | select | `day` | day, dusk, night | The sky it starts with; a line with sky=... or night / day changes it. At night the windows and lamps light up. |
| `season` | Season | select | `summer` | summer, spring, autumn, winter | The season it starts in (winter = snow on the ground and roofs, bare trees); a line with season=... changes it. |
| `grass` | Grass | select | `short` | short, long | long = tall grass from the start (for a mow line); grass scenes only. |
| `counter` | Counter | select | `show` | show, total, off | show = the corner shows each line's number and counts up to it (a year, a team size, users); total = the numbers add up (costs); off = no counter. |
| `counter_label` | Counter label | text | `TEAM` |  | The small line over the counter (YEAR, TOTAL SPENT, USERS...). |
| `blocks` | Blocks | select | `one` | one, two | two = two blocks, one over the other (before / after, us / them): a line with block=1 or block=2 changes only that one, a line without changes both. Each has its own weather, camera and counter. |
| `block1` | Top block name | text | `""` |  | With two blocks: the name on the top one (BEFORE, US, 2010). |
| `block2` | Bottom block name | text | `""` |  | With two blocks: the name on the bottom one (AFTER, THEM, 2025). |
| `sign_text` | Sign text | text | `""` |  | Words on every sign and billboard (a line with text=... sets its own, and puts words on shop fronts, offices and towers too). |
| `highlight` | Highlight colour | select | `yellow` | yellow, orange, green, white, accent | The word being said, the tags and the counter. |
| `captions` | Captions | select | `words` | words, line, off | words = one to three words popping in; line = a few words at a time with the word being said lit up. |
| `gap` | Pause between lines (s) | number | `0.1` | 0..1.5 step 0.02 |  |
| `voiceover` | Voice-over | toggle | `true` |  | On-device AI voice (Kokoro). Generated on preview and render. |
| `voice` | Voice | select | `am_michael` | am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then. |
| `voice_standin` | Fallback voice | text (hidden) | `""` |  | The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). |
| `voice_free` | Rendered with the free voice | text (hidden) | `""` |  | Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. |
| `voice_speed` | Voice speed | number | `1.2` | 0.7..1.5 step 0.05 |  |
| `voice_pitch` | Voice pitch | number | `0` | -3..3 step 0.25 | Semitones: below 0 is deeper, above 0 is higher. |
| `voice_warmth` | Voice warmth | number | `0` | -6..6 step 0.5 | More or less low end, in dB. |
| `voice_clarity` | Voice clarity | number | `0` | -6..6 step 0.5 | More or less high end, in dB. |
| `voice_blend` | Blend with | select | `none` | none, am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | A second voice mixed into the first (still one voice for the whole reel). |
| `voice_blend_amount` | Blend amount | number | `0` | 0..0.9 step 0.05 | Share of the second voice: 0.3 = 30%. |
| `voice_volume` | Voice volume | number | `1` | 0..1.5 step 0.05 |  |
| `sfx` | Sound effects | toggle | `true` |  | Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice. |
| `sfx_volume` | Effects volume | number | `0.5` | 0..1 step 0.05 |  |
| `ambience` | Place sound | select | `auto` | auto, off | auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects. |
| `bed` | Background music | select | `ambient` | none, lofi, ambient, pulse, phonk, goofy, creepy | Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel. |
| `bed_volume` | Music level | number | `0.28` | 0..1 step 0.05 | Level in the gaps between lines; it drops to about 40% of this while someone talks. |
| `vo_cache` | Voice cache | longtext (hidden) | `""` |  |  |
| `wps` | Reading speed (words/s) | number | `2.8` | 1.5..8 step 0.1 | How fast the captions go when there is no voice. |
| `toon` | Look | text (hidden) | `dio` |  |  |
| `motion` | Motion | select (hidden) | `calm` | calm, kinetic |  |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `0` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `""` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `ps2`: PS2 cutscene

Two or three of our own low-poly 3D characters act a short skit in a small set (a cafe terrace, an office, a street, a living room, a party, a bar, a garage), cut like an old console cutscene: a hard cut to a new shot every line, console subtitles, a small label over the shot, a soft low-resolution picture with scanlines.

Inspired by: PS2-era cutscene skits (faceted low-poly people, warm light, blocky subtitles, a relatable line every shot): 15-35 s

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `beats` | Lines | lines | `2.4 \| So... what are you up to these days? \| idle/talk \| \| B:cup \| \| who=b shot=two set=cafe<br>1.8 \| I'm building an app. \| smirk \| \| \| \| who=a<br>2.0 \| Oh nice. How many users? \| idle/talk \| \| B:cup \| \| who=b<br>1.6 \| Define *users*. \| think \| \| \| \| who=a push<br>2.4 \| My mom. And me. On two phones. \| shrug/facepalm \| \| B:cup \| \| who=a shot=two<br>2.0 \| Bro... \| idle/laugh \| \| B:cup \| \| who=b shot=close<br>2.6 \| We launch next week. \| phone \| 2:14 AM \| phone \| \| who=a set=living night shot=wide` |  | One line per row: seconds \| subtitle \| move \| top label \| props \| say \| flags. subtitle = what the speaker says, shown as a console-style subtitle (and read by the voice when there is one). move = what the speaker does: idle, talk, laugh, shock, shrug, point, facepalm, cross, drink, nod, angry, sad, smirk, wave, think, phone; or one move per cast member, "talk/cross" (A talks, B crosses arms), "laugh/facepalm/idle" for three. top label = a small black label over the shot ("2:14 AM", "RAN INTO MY EX", "1 YEAR LATER"), empty = none. props (; between them, B: / C: = that person's): cup, phone, glass (in the hand). Flags: who=a\|b\|c (who speaks, default a), shot=two\|close\|ots\|wide\|low\|group (two = both in frame, close = the speaker's face, ots = over the listener's shoulder, wide = the whole set, low = looking up at the speaker, group = all three; empty = the next shot in a natural order, a hard cut every line), set=cafe\|office\|street\|living\|party\|bar\|garage (stays until the next set=), push (slow move in), night (from this line on), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now. |
| `cast` | Cast | text | `jay;brad` |  | Who is in it, A;B(;C), from our own cast: jay, brad, mia, gus, kai, zoe, max, ava (jay = curly hair, grey tee; brad = slick blond hair, navy vest; mia = long blonde hair; gus = bald, beard, flannel; kai = red cap, hoodie; zoe = bun, glasses, coat; max = glasses, black hoodie; ava = long black hair, green tee). Keep one cast per series. |
| `set` | Set | select | `cafe` | cafe, office, street, living, party, bar, garage | Where it starts; a line with set=... moves it. |
| `time` | Time of day | select | `day` | day, evening, night | The light; a line with the night flag turns it to night from there on. |
| `look` | Picture | select | `ps2` | ps2, hd | ps2 = rendered small and scaled up soft, with faint scanlines and grain (the console look); hd = sharp. |
| `captions` | Captions | select | `subtitle` | subtitle, words, off | subtitle = the whole line as a console subtitle, low in the frame; words = one to three words popping in; off = none. |
| `gap` | Pause between lines (s) | number | `0.1` | 0..1.5 step 0.02 |  |
| `voiceover` | Voice-over | toggle | `false` |  | On-device AI voice (Kokoro). Generated on preview and render. |
| `voice` | Voice | select | `am_michael` | am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then. |
| `voice_standin` | Fallback voice | text (hidden) | `""` |  | The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). |
| `voice_free` | Rendered with the free voice | text (hidden) | `""` |  | Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. |
| `voice_speed` | Voice speed | number | `1.2` | 0.7..1.5 step 0.05 |  |
| `voice_pitch` | Voice pitch | number | `0` | -3..3 step 0.25 | Semitones: below 0 is deeper, above 0 is higher. |
| `voice_warmth` | Voice warmth | number | `0` | -6..6 step 0.5 | More or less low end, in dB. |
| `voice_clarity` | Voice clarity | number | `0` | -6..6 step 0.5 | More or less high end, in dB. |
| `voice_blend` | Blend with | select | `none` | none, am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | A second voice mixed into the first (still one voice for the whole reel). |
| `voice_blend_amount` | Blend amount | number | `0` | 0..0.9 step 0.05 | Share of the second voice: 0.3 = 30%. |
| `voice_volume` | Voice volume | number | `1` | 0..1.5 step 0.05 |  |
| `sfx` | Sound effects | toggle | `true` |  | Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice. |
| `sfx_volume` | Effects volume | number | `0.3` | 0..1 step 0.05 |  |
| `ambience` | Place sound | select | `auto` | auto, off | auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects. |
| `bed` | Background music | select | `lofi` | none, lofi, ambient, pulse, phonk, goofy, creepy | Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel. |
| `bed_volume` | Music level | number | `0.45` | 0..1 step 0.05 | Level in the gaps between lines; it drops to about 40% of this while someone talks. |
| `vo_cache` | Voice cache | longtext (hidden) | `""` |  |  |
| `wps` | Reading speed (words/s) | number | `2.6` | 1.5..8 step 0.1 | How fast the captions go when there is no voice. |
| `motion` | Motion | select (hidden) | `calm` | calm, kinetic |  |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `0` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `""` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `ink`: Ink cartoon

A narrated story acted out by our own caricature cast, drawn like hand-inked cels: thin warm-brown pen lines, flat colours, big lumpy heads with small crowded features, plaid and stubble ticks, layered sets the camera never stops moving through, whip-pans between places, a warm grainy print finish and yellow word captions.

Inspired by: Hand-inked old-cartoon story videos ("He did X for Y", true stories told fast, every noun drawn): 30-90 s

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `beats` | Lines | lines | `3.0 \| This man wants to dig up a whole landfill. \| dig \| \| shovel \| \| set=dump dusk solo<br>2.6 \| Somewhere under it is one hard drive. \| think \| \| drive \| \| solo<br>2.8 \| 2013. He is clearing out his desk. \| idle \| 2013 \| \| \| set=room day solo<br>3.0 \| Two drives look the same. He bins the wrong one. \| hold \| \| trashbag \| \| solo<br>2.8 \| That drive held the keys to 8,000 bitcoin. \| shock \| \| coin \| \| solo<br>2.4 \| Today that is hundreds of millions. \| grief \| \| cash \| \| solo<br>2.8 \| He goes to the city and asks to dig. \| talk/smug \| \| \| \| set=office<br>1.8 \| They say no. \| idle/smug \| \| \| \| who=b<br>2.6 \| He offers them a cut. Still no. \| shrug/anger \| \| \| \|<br>3.2 \| He sues. In 2025 a court throws it out. \| grief/idle \| 2025 \| B:gavel \| \| set=court<br>2.6 \| The drive is still down there. \| dig \| \| shovel \| \| set=dump night solo<br>2.6 \| Back up your keys. Twice. \| point \| \| \| \| shot=close solo` |  | One line per row: seconds \| narration \| acting \| top label \| props \| say \| flags. narration = what the narrator says (the captions and the voice). acting = what the cast does on this line: idle, talk, point, shock, anger, smug, joy, grief, think, shrug, hold, phone, fear, laugh, facepalm, dig; one move is for whoever the line is about (who=), or one per cast member, "talk/smug" (A talks, B is smug). Every line is acted out: change the move every line. top label = a small label over the shot ("2013", "3 YEARS LATER"), empty = none. props (; between them, B: / C: = that person's): cash, bag, coin, phone, letter, laptop, chart, keys, briefcase, drive, trashbag, shovel, gavel, burger, mug, bottle, trophy, card, goldbar, ring. Every thing the line names gets drawn: give it a prop. Flags: who=a\|b\|c (who the line is about, default a), shot=wide\|two\|mid\|close\|react\|insert (wide = the whole set, two = everyone waist up, mid = the focus waist up, close = their face with the set blurred, react = the other one's face, insert = the first prop big; empty = the next shot in a natural cycle), set=road\|street\|room\|office\|bar\|farm\|court\|bank\|city\|dump (a whip-pan to that place; stays until the next set=), day\|dusk\|night (the light from this line on), push (a slow move in), whip (a whip-pan even in the same place), solo (only whoever the line is about is in the picture), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now. |
| `cast` | Cast | text | `bubba;vince` |  | Who is in it, A;B(;C), from our own cast: bubba, vince, dot, rico, gramps, lulu, tex, kev (bubba = huge, walrus moustache, plaid shirt; vince = thin, slick hair, pencil moustache, gold tooth, suit; dot = short, red bun, glasses; rico = big, cap, stubble, tank top, gold chain; gramps = short, white tufts, argyle vest; lulu = thin, blue bob, red jacket; tex = big, cowboy hat, mullet, denim; kev = bowl cut, glasses, striped hoodie). Pick builds that differ (one huge, one thin). A new story gets its own cast where it can. |
| `set` | Set | select | `road` | road, street, room, office, bar, farm, court, bank, city, dump | Where it starts; a line with set=... whip-pans to another place. |
| `time` | Light | select | `dusk` | day, dusk, night | The light it starts in; a line with day, dusk or night changes it from there on. |
| `palette` | Colours | select | `sunset` | sunset, neon, rust | The locked colours of the whole video (one blue, one skin for the whole cast, one pale, two accents): sunset = cobalt, salmon, cream, gold, red; neon = periwinkle, hot pink, lilac, green, yellow; rust = cobalt, orange-red, cream, gold, green. |
| `look` | Finish | select | `print` | print, clean | print = the old-cartoon print pass (warm tone, bloom, grain, lifted blacks, vignette); clean = the flat drawing. |
| `captions` | Captions | select | `words` | words, off | words = 1-3 yellow words at a time, low in the frame. |
| `gap` | Pause between lines (s) | number | `0.05` | 0..1.5 step 0.02 |  |
| `voiceover` | Voice-over | toggle | `true` |  | On-device AI voice (Kokoro). Generated on preview and render. |
| `voice` | Voice | select | `am_michael` | am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then. |
| `voice_standin` | Fallback voice | text (hidden) | `""` |  | The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). |
| `voice_free` | Rendered with the free voice | text (hidden) | `""` |  | Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. |
| `voice_speed` | Voice speed | number | `1.2` | 0.7..1.5 step 0.05 |  |
| `voice_pitch` | Voice pitch | number | `0` | -3..3 step 0.25 | Semitones: below 0 is deeper, above 0 is higher. |
| `voice_warmth` | Voice warmth | number | `0` | -6..6 step 0.5 | More or less low end, in dB. |
| `voice_clarity` | Voice clarity | number | `0` | -6..6 step 0.5 | More or less high end, in dB. |
| `voice_blend` | Blend with | select | `none` | none, am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | A second voice mixed into the first (still one voice for the whole reel). |
| `voice_blend_amount` | Blend amount | number | `0` | 0..0.9 step 0.05 | Share of the second voice: 0.3 = 30%. |
| `voice_volume` | Voice volume | number | `1` | 0..1.5 step 0.05 |  |
| `sfx` | Sound effects | toggle | `true` |  | Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice. |
| `sfx_volume` | Effects volume | number | `0.35` | 0..1 step 0.05 |  |
| `ambience` | Place sound | select | `auto` | auto, off | auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects. |
| `bed` | Background music | select | `lofi` | none, lofi, ambient, pulse, phonk, goofy, creepy | Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel. |
| `bed_volume` | Music level | number | `0.35` | 0..1 step 0.05 | Level in the gaps between lines; it drops to about 40% of this while someone talks. |
| `vo_cache` | Voice cache | longtext (hidden) | `""` |  |  |
| `wps` | Reading speed (words/s) | number | `3.5` | 1.5..8 step 0.1 | How fast the captions go when there is no voice (the style runs about 3.5 words a second). |
| `motion` | Motion | select (hidden) | `calm` | calm, kinetic |  |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `0` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `""` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `pixel`: Pixel Theater

A story told like a little 16-bit game: our own white pixel cast acts every line in pixel places, the words type out in a game text box, choices pop up as a menu, a HUD counts coins and hearts, pixel title cards mark the turns and the last line types out alone on black.

Inspired by: Pixel-art story shorts (a true or relatable story played like an old game, a twist, a quiet typed ending): 30-60 s

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `beats` | Lines | lines | `2.8 \| He is about to pay 10,000 bitcoin. For pizza. \| shock \| \| coin \| \| set=room night solo coins=10000<br>2.6 \| May 2010. Bitcoin is worth almost nothing. \| idle \| MAY 2010 \| \| \| solo<br>3.0 \| He posts on a forum: two pizzas for 10,000 coins. \| type \| \| laptop \| \| solo<br>2.6 \| A stranger takes the deal. \| talk/happy \| \| B:pizza \| \| set=street day<br>2.4 \| Pay or wait? \| think/idle \| \| \| \| choice=pay/wait<br>2.6 \| He pays. Two pizzas show up. \| happy/idle \| \| pizza \| \| coins=0<br>1.6 \| YEARS LATER \| \| \| \| \| title<br>3.0 \| Those coins later topped a billion dollars. \| shock \| \| \| \| set=room solo<br>3.0 \| People still mark the day: Bitcoin Pizza Day. \| dance/dance \| MAY 22 \| \| \| set=city night<br>3.2 \| One of the first things ever bought with bitcoin. \| \| \| \| \| end` |  | One line per row: seconds \| narration \| move \| top label \| props \| say \| flags. narration = what is said, typed out in the game text box (and read by the voice when there is one). move = what the cast does: idle, talk, walk, run, jump, shock, happy, sad, think, point, sit, type, phone, fall, dance, sleep; one move for whoever the line is about (who=), or one each, "talk/sad". A new move every line. top label = a small pixel label over the scene ("2013", "DAY 1"), empty = none. props (; between them, B: / C: = theirs): coin, cash, phone, letter, key, chest, heart, star, bag, laptop, chart, clock, gift, cup, pizza, trophy. Flags: who=a\|b\|c (who the line is about), shot=wide\|close (empty = the hub picks), set=city\|room\|office\|street\|forest\|desert\|space\|shop\|bank\|void (a block wipe to that place), day\|night, title (the narration as a big pixel title card: "LEVEL 2", "GAME OVER", "3 YEARS LATER"), choice=sell/hold (a menu; the first one gets picked, _ for spaces: choice=keep_it/sell_it), coins=120 / hp=3 (the HUD from here on), rain, shake, solo (only whoever the line is about), end (the last line typed alone on black), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now. |
| `cast` | Cast | text | `pip;tok` |  | Who is in it, A;B(;C), from our own pixel cast: pip, mo, ivy, zed, tok, lux (pip = red cap; mo = blue scarf, tall; ivy = pink bow, short; zed = yellow tie and glasses, tallest; tok = green headphones; lux = orange spikes). A new story gets its own cast where it can. |
| `set` | Place | select | `room` | city, room, office, street, forest, desert, space, shop, bank, void | Where it starts; a line with set=... changes place with a block wipe. |
| `time` | Light | select | `night` | day, night | The light it starts in; a line with day or night changes it from there on. |
| `captions` | Text box | select | `box` | box, off | box = the words type out in a game text box at the bottom. |
| `gap` | Pause between lines (s) | number | `0.1` | 0..1.5 step 0.02 |  |
| `voiceover` | Voice-over | toggle | `true` |  | On-device AI voice (Kokoro). Generated on preview and render. |
| `voice` | Voice | select | `am_michael` | am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then. |
| `voice_standin` | Fallback voice | text (hidden) | `""` |  | The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). |
| `voice_free` | Rendered with the free voice | text (hidden) | `""` |  | Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. |
| `voice_speed` | Voice speed | number | `1.2` | 0.7..1.5 step 0.05 |  |
| `voice_pitch` | Voice pitch | number | `0` | -3..3 step 0.25 | Semitones: below 0 is deeper, above 0 is higher. |
| `voice_warmth` | Voice warmth | number | `0` | -6..6 step 0.5 | More or less low end, in dB. |
| `voice_clarity` | Voice clarity | number | `0` | -6..6 step 0.5 | More or less high end, in dB. |
| `voice_blend` | Blend with | select | `none` | none, am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | A second voice mixed into the first (still one voice for the whole reel). |
| `voice_blend_amount` | Blend amount | number | `0` | 0..0.9 step 0.05 | Share of the second voice: 0.3 = 30%. |
| `voice_volume` | Voice volume | number | `1` | 0..1.5 step 0.05 |  |
| `sfx` | Sound effects | toggle | `true` |  | Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice. |
| `sfx_volume` | Effects volume | number | `0.4` | 0..1 step 0.05 |  |
| `ambience` | Place sound | select | `auto` | auto, off | auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects. |
| `bed` | Background music | select | `pulse` | none, lofi, ambient, pulse, phonk, goofy, creepy | Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel. |
| `bed_volume` | Music level | number | `0.35` | 0..1 step 0.05 | Level in the gaps between lines; it drops to about 40% of this while someone talks. |
| `vo_cache` | Voice cache | longtext (hidden) | `""` |  |  |
| `wps` | Reading speed (words/s) | number | `3` | 1.5..8 step 0.1 | How fast the captions go when there is no voice. |
| `toon` | Look | text (hidden) | `pixel` |  |  |
| `motion` | Motion | select (hidden) | `calm` | calm, kinetic |  |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `0` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `""` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `hose`: Rubber hose

A story told like a 1930s ink-and-paint cartoon: our own bean-bodied cast with bendy hose arms, white gloves, big shoes and pie-cut eyes acts every line, the whole world bounces on the beat, the picture is old film (grain, flicker, dust, scratches), places change with an iris and turns get an art-deco title card.

Inspired by: 1930s-style rubber hose cartoon shorts (a story or a gag told with bouncing characters on old film): 20-60 s

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `beats` | Lines | lines | `3.0 \| This man is selling the Eiffel Tower. \| point \| \| paper \| \| set=city solo<br>2.6 \| Paris, 1925. The tower needs costly repairs. \| think \| 1925 \| \| \| set=street solo<br>3.2 \| He poses as a government man and calls in scrap dealers. \| talk/idle \| \| letter \| \| set=office<br>2.6 \| One dealer wants it badly. \| idle/happy \| \| \| \| who=b<br>2.6 \| He pays. Plus a bribe. \| laugh/idle \| \| B:bag \| \| who=b<br>1.6 \| THE NEXT DAY \| \| \| \| \| title<br>2.8 \| The con man is gone, with the cash. \| run \| \| bag \| \| set=street solo shake<br>3.0 \| The dealer is too ashamed to tell the police. \| sad \| \| \| \| set=house solo who=b<br>3.2 \| So the con man reportedly comes back and tries it again. \| sneak \| \| paper \| \| set=city solo<br>3.0 \| If a deal needs a bribe, walk away. \| point \| \| \| \| shot=close solo end` |  | One line per row: seconds \| narration \| move \| top label \| props \| say \| flags. narration = what the narrator says (the captions, and the voice when there is one). move = what the cast does: idle, talk, walk, run, jump, shock, happy, sad, anger, think, point, laugh, whistle, sneak, fall, dance, shrug; one move for whoever the line is about (who=), or one each, "talk/shock". A new move every line. top label = a small sign over the scene ("1929", "MONDAY"), empty = none. props (; between them, B: / C: = theirs): cash, coin, bag, letter, phone, key, pie, bomb, anvil, umbrella, clock, paper, cup, flower, safe, ticker. Flags: who=a\|b\|c, shot=wide\|close (empty = the hub picks), set=street\|house\|park\|farm\|city\|bank\|stage\|sea\|office (an iris closes and opens on that place), day\|night, title (the narration as an art-deco title card: "MEANWHILE", "THE NEXT DAY"), rain, shake, solo (only whoever the line is about), end (the last line, then the iris closes), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now. |
| `cast` | Cast | text | `otto;gus` |  | Who is in it, A;B(;C), from our own cast: bert, mabel, gus, skip, otto, pearl (bert = bowler hat; mabel = flower, polka dots, short; gus = big, sailor cap, stripes; skip = small, propeller beanie; otto = tall and thin, top hat, long nose; pearl = curls, stripes). Pick builds that differ. |
| `set` | Place | select | `street` | street, house, park, farm, city, bank, stage, sea, office | Where it starts; a line with set=... irises to another place. |
| `time` | Light | select | `day` | day, night | The light it starts in; a line with day or night changes it from there on. |
| `film` | Film | select | `mono` | mono, sepia, twostrip | mono = black and white; sepia = warm brown; twostrip = the early two-colour look (orange and teal). |
| `captions` | Captions | select | `words` | words, off | words = 2-3 words at a time in a heavy old serif. |
| `gap` | Pause between lines (s) | number | `0.05` | 0..1.5 step 0.02 |  |
| `voiceover` | Voice-over | toggle | `true` |  | On-device AI voice (Kokoro). Generated on preview and render. |
| `voice` | Voice | select | `am_michael` | am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then. |
| `voice_standin` | Fallback voice | text (hidden) | `""` |  | The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). |
| `voice_free` | Rendered with the free voice | text (hidden) | `""` |  | Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. |
| `voice_speed` | Voice speed | number | `1.2` | 0.7..1.5 step 0.05 |  |
| `voice_pitch` | Voice pitch | number | `0` | -3..3 step 0.25 | Semitones: below 0 is deeper, above 0 is higher. |
| `voice_warmth` | Voice warmth | number | `0` | -6..6 step 0.5 | More or less low end, in dB. |
| `voice_clarity` | Voice clarity | number | `0` | -6..6 step 0.5 | More or less high end, in dB. |
| `voice_blend` | Blend with | select | `none` | none, am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | A second voice mixed into the first (still one voice for the whole reel). |
| `voice_blend_amount` | Blend amount | number | `0` | 0..0.9 step 0.05 | Share of the second voice: 0.3 = 30%. |
| `voice_volume` | Voice volume | number | `1` | 0..1.5 step 0.05 |  |
| `sfx` | Sound effects | toggle | `true` |  | Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice. |
| `sfx_volume` | Effects volume | number | `0.4` | 0..1 step 0.05 |  |
| `ambience` | Place sound | select | `auto` | auto, off | auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects. |
| `bed` | Background music | select | `goofy` | none, lofi, ambient, pulse, phonk, goofy, creepy | Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel. |
| `bed_volume` | Music level | number | `0.35` | 0..1 step 0.05 | Level in the gaps between lines; it drops to about 40% of this while someone talks. |
| `vo_cache` | Voice cache | longtext (hidden) | `""` |  |  |
| `wps` | Reading speed (words/s) | number | `3.3` | 1.5..8 step 0.1 | How fast the captions go when there is no voice. |
| `toon` | Look | text (hidden) | `hose` |  |  |
| `motion` | Motion | select (hidden) | `calm` | calm, kinetic |  |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `0` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `""` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |

### `tv`: Retro TV

A story played on an old CRT set: our own cast are glowing phosphor figures drawn in light on a dark screen, the places are glowing line art, the picture has scanlines, bloom, a rolling hum bar and curved corners, places change with static and a channel number, and the last line ends with the set switching off.

Inspired by: Glowing-figure retro TV story shorts (luminous characters on a dark CRT, a calm narrated story or explainer): 30-60 s

| Key | Label | Type | Default | Range / options | Help |
|---|---|---|---|---|---|
| `beats` | Lines | lines | `3.0 \| A computer from 1977 starts talking nonsense. \| shock \| \| laptop \| \| set=office solo<br>3.0 \| It is on Voyager 1, the farthest thing we ever built. \| point \| 1977 \| \| \| set=space solo<br>3.0 \| Every message takes almost a day to get there. \| think \| \| clock \| \| solo<br>3.0 \| November 2023. Its data turns into gibberish. \| shock/sad \| NOV 2023 \| chart- \| \| set=office<br>2.6 \| The team tracks it to one broken chip. \| think/point \| \| \| \| who=b<br>3.0 \| They cannot fix it. So they move the code around it. \| type/type \| \| \| \|<br>1.6 \| SIGNAL BACK \| \| \| \| \| title<br>2.8 \| April 2024. Voyager makes sense again. \| happy/happy \| APR 2024 \| \| \| set=office<br>3.2 \| Old tech, still running. Because people kept it running. \| wave \| \| \| \| set=space solo end` |  | One line per row: seconds \| narration \| move \| top label \| props \| say \| flags. narration = what is said (the glowing captions, and the voice when there is one). move = what the cast does: idle, talk, walk, run, jump, shock, happy, sad, think, point, sit, type, phone, wave, shrug, fall, dance; one move for whoever the line is about (who=), or one each, "talk/shock". A new move every line. top label = the on-screen label in the corner ("2013", "LIVE", "DAY 3"), empty = none. props (; between them, B: / C: = theirs): coin, cash, phone, letter, laptop, chart, clock, key, bag, heart, star, cup, card, lock, bulb; chart- = a chart going down. Flags: who=a\|b\|c, shot=wide\|close (empty = the hub picks), set=city\|room\|road\|desert\|space\|office\|ocean\|mountains\|studio (static and a new channel number; ch=7 picks the number), title (the narration as a big on-screen title: "PART 2", "SIGNAL LOST"), static (a burst of static on a line), rain, shake, solo (only whoever the line is about), end (the last line, then the set switches off), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now. |
| `cast` | Cast | text | `rex;ada` |  | Who is in it, A;B(;C), from our own glowing cast: neo, vee, rex, ada, max, kai (neo = cap, cyan; vee = ponytail, pink; rex = glasses, green, tall; ada = bun, amber, short; max = hat, orange; kai = headphones, violet). Colours show on the colour screen; one-colour screens draw everyone in the one glow. |
| `set` | Place | select | `city` | city, room, road, desert, space, office, ocean, mountains, studio | Where it starts; a line with set=... changes channel (static and a channel number). |
| `phosphor` | Screen | select | `color` | green, amber, cyan, color | color = each figure in its own colour on a blue set; green, amber or cyan = a one-colour monitor. |
| `captions` | Captions | select | `words` | words, off | words = the words type out in glowing capitals, a few at a time. |
| `gap` | Pause between lines (s) | number | `0.1` | 0..1.5 step 0.02 |  |
| `voiceover` | Voice-over | toggle | `true` |  | On-device AI voice (Kokoro). Generated on preview and render. |
| `voice` | Voice | select | `am_michael` | am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then. |
| `voice_standin` | Fallback voice | text (hidden) | `""` |  | The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). |
| `voice_free` | Rendered with the free voice | text (hidden) | `""` |  | Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. |
| `voice_speed` | Voice speed | number | `1.2` | 0.7..1.5 step 0.05 |  |
| `voice_pitch` | Voice pitch | number | `0` | -3..3 step 0.25 | Semitones: below 0 is deeper, above 0 is higher. |
| `voice_warmth` | Voice warmth | number | `0` | -6..6 step 0.5 | More or less low end, in dB. |
| `voice_clarity` | Voice clarity | number | `0` | -6..6 step 0.5 | More or less high end, in dB. |
| `voice_blend` | Blend with | select | `none` | none, am_michael, am_onyx, am_fenrir, am_puck, am_echo, am_eric, am_liam, am_adam, af_heart, af_bella, af_nicole, af_sarah, af_nova, af_sky, af_jessica, af_river, af_aoede, af_kore, af_alloy, bm_george, bm_daniel, bm_lewis, bm_fable, bf_emma, bf_isabella, bf_alice, bf_lily | A second voice mixed into the first (still one voice for the whole reel). |
| `voice_blend_amount` | Blend amount | number | `0` | 0..0.9 step 0.05 | Share of the second voice: 0.3 = 30%. |
| `voice_volume` | Voice volume | number | `1` | 0..1.5 step 0.05 |  |
| `sfx` | Sound effects | toggle | `true` |  | Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice. |
| `sfx_volume` | Effects volume | number | `0.35` | 0..1 step 0.05 |  |
| `ambience` | Place sound | select | `auto` | auto, off | auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects. |
| `bed` | Background music | select | `ambient` | none, lofi, ambient, pulse, phonk, goofy, creepy | Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel. |
| `bed_volume` | Music level | number | `0.35` | 0..1 step 0.05 | Level in the gaps between lines; it drops to about 40% of this while someone talks. |
| `vo_cache` | Voice cache | longtext (hidden) | `""` |  |  |
| `wps` | Reading speed (words/s) | number | `3` | 1.5..8 step 0.1 | How fast the captions go when there is no voice. |
| `toon` | Look | text (hidden) | `tv` |  |  |
| `motion` | Motion | select (hidden) | `calm` | calm, kinetic |  |
| `accent` | Accent | select | `acme` | brand, green, gold, cyan, red | Highlight colour. brand = the brand gradient; green reads as "trading". |
| `logo` | Logo | file (image) | `""` |  | Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo. |
| `cta` | End card title | text | `""` |  |  |
| `cta_sub` | End card line | text | `link in bio` |  |  |
| `cta_seconds` | End card seconds | number | `0` | 0..6 step 0.1 | 0 = no end card |
| `disclaimer` | Footer disclaimer | text | `""` |  | Small print on every frame, e.g. "Not financial advice." |
| `music` | Music | file (audio) | `""` |  | Optional audio file, trimmed to the reel and faded out. |
| `music_volume` | Music volume | number | `0.8` | 0..1 step 0.05 |  |
