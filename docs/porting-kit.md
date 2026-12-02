# Porting kit: JS helper → Rust map

Shared helpers of the v1.5.1 renderer (`M:\PS5\Krypt\unmin\renderer\deobfuscated.js`)
ported to `crates/phantom-render/src/presets/kit/`. Everything is re-exported from
`presets::kit`, so in a scene file:

```rust
use super::kit::{self, *};   // or kit::name everywhere
```

Source regions: core kit 53698–54600, story visuals 84030–86520 and 49500–49620,
captions 87032–87260 and 94073–94313, camera fx 56818–56921, field sets 51342–51540,
sounds 48786–48935.

## 1. How a scene is wired

JS scenes are `ri("<id>", (e, t) => ...)` where `e` is the 2D context and `t` is the
frame object built by `rw`. In Rust:

```rust
impl Preset for List {
    fn fields(&self) -> Vec<FieldDef> {
        let mut f = vec![/* scene fields */];
        f.extend(kit::brand_fields());          // ...di
        f
    }
    fn duration(&self, ctx: &FrameCtx) -> f32 { kit::timing("list", ctx.fields).total }
    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = kit::FrameAssets::from_fields(ctx.fields);   // logo (cache per reel if hot)
        kit::render_frame(ctx, c, "list", &assets, |c, f| draw_list(c, f));
    }
}
fn draw_list(c: &mut Canvas, f: &kit::Frame) { /* body of the JS scene fn, t → f */ }
```

`render_frame` (= `rw`) draws the app background, calls your scene with `f.t`
capped at `body + 0.3`, fades/shrinks it into the end card, draws the end card,
the disclaimer, vignette + grain and banner. **Do not draw these yourself.** If the
scene called `Di(light)`, call `f.set_light(light)`.

JS `t.*` → `Frame`:

| JS | Rust |
|---|---|
| `t.t` | `f.t` |
| `t.fields` | `f.fields` (`&BTreeMap<String, Value>`) |
| `t.timing.{body,cta,total}` | `f.timing.{body,cta,total}` |
| `t.accent` (3 hex strings) | `f.accent: [&str; 3]` |
| `t.logo` | `f.logo` / `f.logo()` (`Option<&Pixmap>`) |
| `t.frame` | `f.frame` (round(t·30)) |
| `t.bannerTop` | `f.banner_top` |
| `t.preset` | `f.preset` |
| `{...t, t: x}` | `f.at(x)` |
| `t.video`, `t.videoSize` | not in `Frame`: pass the decoded frame (`Option<&Pixmap>`) yourself |

## 2. Name map

Signatures abbreviate `c: &mut Canvas`, `f: &Frame`, `th: &StoryTheme`, `b: &Beat`.

### Constants, palettes, layout

| JS | Rust | Notes |
|---|---|---|
| `D` / `se` | `kit::W` / `kit::H` (also `crate::W/H`) | 1080 × 1920 |
| `Ho` | `INTRO` | 1.1 s |
| `Ua` | `SAFE: SafeArea {left 80, right 1000, top 250, bottom 1520}` | |
| `q2` | `ACCENTS`, `accent(name) -> [&str; 3]` | unknown → krypt |
| `q2` keys | `ACCENT_NAMES` | |
| `Ae.sans/mono/pixel/meme/impact/board` | `family::SANS/MONO/PIXEL/MEME/IMPACT/BOARD` | CSS font stacks |
| `Dte` / `na(id)` | `BEAT_SCENES` / `is_beat_scene(id)` | |
| `UA` / `nf(v)` | `CHARACTER_ACTIONS` / `is_character_action(v)` | |
| `zU` | `LAYOUTS` | top / impact / over |
| `Fte` / `Ite` | `SOUND_FLAGS` / `PICTURE_FX` | |
| `gS` / `Lte` | `BEAT_GAP` (0.45) / `VOICE_LEAD_IN` (0.15) | |
| `$N` / `Ed` | `POLL_MIN_START` / `POLL_STEP` | |
| `D8` | `CAPTION_COLORS` | |
| `_8` / `E8` / `P8` / `Ice` | `MASCOT_BACKDROPS` / `MASCOT_SIDES` / `ACTION_ZOOM`, `action_zoom(a)` / `MASCOT_SIZE` | |
| `zN` / `Pte` / `Nte` | `VOICES` / `BEDS` / `MUSIC_BED_HELP` | |
| `V9` / `q9` / `ree` | `SOUND_VARIANTS` / `SOUND_DESCRIPTIONS` / `SOUND_GAINS` | |
| `G9` / `K9` | `has_recorded_sound(k)` / `is_described_sound(k)` | `sound_gain(k)` = `ree[k] ?? 1` |
| `Sn` / `Oce` / `Uce` | `VISUAL_Y` 1010 / `KICKER_Y` 292 / `HEADLINE_Y` 340 | story layout |
| `Iy` / `X4` | `STORY_DARK` / `STORY_LIGHT` (`StoryTheme {light, ink, sub, panel, stroke, track, pos, neg, blue}`), `story_theme(light)` | |
| `cU dU Qh kd hc iu KT Rp YT ky yu au` | `WALLET_REVEAL_START WALLET_REVEAL_STEP FOLLOW_CLICK_AT STAMP_AT COIN_LAND_AT CROSSHAIR_START CROSSHAIR_STEP RADAR_START RADAR_STEP KY_DELAY NUMBER_COUNT_SECONDS TIER_LAND_AT` | |
| `yf I0 N8 ude mde HN Ree` | `TIERS TIER_COLORS CROSSHAIR_COLORS CROSSHAIR_LABELS RADAR_COLORS RADAR_SIDES RADAR_DIRECTIONS` | |

### Math / easing (`kit/math.rs`)

| JS | Rust |
|---|---|
| `Ie(x)` | `clamp01(x) -> f32` |
| `pe(t, start, dur)` | `progress(t, start, dur) -> f32` (dur ≤ 0 → step) |
| `Le(x)` | `ease_out(x)` (cubic, unclamped) |
| `dn(x)` | `ease_in_out(x)` (cubic) |
| `nn(x)` | `ease_out_back(x)` (overshoot) |
| `Te(a, b, f)` | `lerp(a, b, f)` |
| `Cx(t, s=0, d=0.35)` | `settle(t, s, d)` / `settle_default(t)` (0.75 → 1) |
| `ZT(n)`, `_l(n)`, `Sr(n)` | `hash01(n)` (sin·127.1+311.7) |
| `gg(n)`, `Nu(n)` | `hash01_b(n)` (sin·91.7+13.1) |
| `mo(a, b)` | `hash_signed(a, b)` (−1..1) |
| `Tce(x)` | `spring(x)` |

### Text (`kit/text.rs`)

| JS | Rust |
|---|---|
| `Me(e, size, weight=700, family=Ae.sans)` | `set_font(c, size, weight, family)`; `set_font_bold(c, size)` for the defaults |
| `Cy(e, text, maxW)` | `wrap_text(&c, text, max_w) -> Vec<String>` |
| `Xt(e, text, {maxW,maxH,max,min,maxLines,weight,family,lh})` | `fit_text(c, text, &Fit::new(max_w, max_h, max).min(..).max_lines(..).weight(..).family(..).lh(..)) -> Fitted {size, lines, lh}` |
| `Gi(e, lines, x, top, lh, {align,fill,glow,shadow})` | `draw_lines(c, &lines, x, top, lh, &Lines::fill(style).with_glow(col).with_shadow().align("left")) -> f32` (bottom) |
| `sf(text, p)` | `count_up(text, p) -> String` |
| `Em(s)` | `real_minus(s)` |
| `Q_(s)` | `strip_stars(s)` |
| `or(s)` | `split_semi(s)` |
| `W2(s)` | `loose_number(s)` |
| `zl(line)` | `accent_words(line) -> Vec<AccentWord {text, accent}>` |
| `Kz(e, words, maxW, max, min, maxLines, weight, family)` | `fit_words(c, &words, max_w, max, min, max_lines, weight, family) -> FittedWords {size, rows}` |
| `Hce(e, words, maxW)` | `fit_headline_words(c, &words, max_w)` |
| `x.toFixed(n)` / `toLocaleString("en-US")` | `to_fixed(x, n)` / `group_thousands(s)`, `locale_int(v)` |
| `Math.round` | `js_round(x)` (Rust `round` differs for −x.5) |

### Drawing (`kit/draw.rs`)

| JS | Rust |
|---|---|
| `Ye(e, a, fn)` | `with_alpha(c, a, \|c\| ...)` (skips when a ≤ 0.001; multiplies globalAlpha) |
| `sn(e, s, cx, cy, fn)` | `scaled(c, s, cx, cy, \|c\| ...)` |
| `e.save(); ...; e.restore()` | `saved(c, \|c\| ...)` or explicit `c.save()/c.restore()` |
| `Ve(e, x, y, w, h, r)` | `round_rect_path(c, x, y, w, h, r)` (then `c.fill()` etc.) |
| `Vs(e, x0, y0, x1, y1, colors)` | `gradient(x0, y0, x1, y1, &colors) -> Style` (e.g. `&f.accent`) |
| `Ot(hex, a)` | `rgba(hex, a) -> String` |
| `is(hex, k)` | `shade(hex, k)` (ink scene: ±lighten/darken) |
| `wi(a, b, f)` | `mix(a, b, f)` |
| `oF(e, text, x, y, opts)` | `pill(c, text, x, y, &Pill {size, weight, family, pad_x, align, fill, stroke, color}) -> f32` |
| `kh(e, t, x, y, size)` | `logo(c, f, x, y, size)` / `draw_logo(c, Option<&Pixmap>, x, y, size)` |
| `gw(e, x, y, local, color, r0=60, r1=280)` | `burst(c, x, y, local, color, r0, r1)` |
| `Kce(e, x, y, press)` | `cursor(c, x, y, press)` |
| `e.filter = "blur(Npx)"` around a block | `blurred(c, n, \|c\| ...)` or `c.set_filter(...)` |

### Frame, backgrounds, timing (`kit/frame.rs`)

| JS | Rust |
|---|---|
| `rw(e, opts)` | `render_frame(ctx, c, preset, &FrameAssets, \|c, f\| ...) -> Timing` |
| `t` object | `Frame` (see §1); `Frame::new(ctx, preset, &assets)` |
| `Di(light)` / `GU(t)` | `f.set_light(light)` / `f.is_light()` |
| `no(preset, fields)` | `timing(preset, fields) -> Timing {body, cta, total}` |
| `OU(fields)` | `post_typing_seconds(fields)` |
| `UU(fields)` | `terminal_script(fields) -> (Vec<TermLine {kind, text, start, end}>, end)` |
| `qU(e, t)` | `app_background(c, t, &accent)` |
| `Vte(e, t)` / `Hte()` | `vignette_and_grain(c, f)` / `noise_tile()` |
| `Gte(e, t, local)` | `end_card(c, f, local)` |
| `qte(e, t, y)` | `disclaimer(c, f, y)`; per-scene y: `disclaimer_y(preset)` |
| `YU(img)` / `Kte(e, img)` | `banner_rect(&img)` / `banner(c, &img)` |
| `ow(path)`, `b_`, `XU` | `load_image(path) -> Option<Arc<Pixmap>>` (cached, PNG only) |
| `Vm(fields.logo)` | `load_logo(fields)` |
| `ra(beat, local, area)` | `camera(b, local, Rect::FRAME) -> Camera` |
| `Ja(cam)` | `camera_moved(&cam)` |
| `oa(e, cam, area)` | `apply_camera(c, &cam, Rect::FRAME)` |
| `Ca(e, beat, local)` | `post_effects(c, b, local)` (fry + flash; call after `restore`, as JS) |
| `ri(id, fn)` | not needed: register in `presets::all()` |

### Fields (`kit/fields.rs`)

| JS | Rust |
|---|---|
| `_e(fields, k)` | `field_str(fields, k)` / `f.text(k)` |
| `cn(fields, k, def)` | `field_num(fields, k, def)` / `f.num(k, def)` |
| `Nc(fields, k)` | `field_rows(fields, k)` / `f.rows(k)` |
| `fields.x === true` | `field_is_true(fields, k)` / `f.is_true(k)` |
| `Number(v)` / `String(v ?? "")` | `js_number(&v)` / `js_string(Some(&v))` |
| `...di` | `brand_fields()` |
| `...aF` | `brand_fields_no_end_card()` |
| `...da` | `voice_fields()` |
| `di.map(e => e.key === k ? {...e, default: v} : e)` | `with_default(defs, k, json!(v))` |

`FrameCtx::{text,num,lines,rows}` exist too, but **`ctx.num` returns the default for
`""`/`null` where JS `cn` returns 0**: prefer the kit getters.

### Beats (`kit/beats.rs`)

| JS | Rust |
|---|---|
| `cs(fields)` | `beats(fields) -> Vec<Beat>` / `f.beats()`; with TTS clips: `beats_with_voice(fields, &\|line: &VoiceLine\| Option<VoiceClip>)` |
| beat object | `Beat {start, dur, headline, visual, a, b, say, speed, vo_dur, vo_start, theme, wipe, kinetic, fx, layout, tags, vo_words, ask}`; `b.end()`, `b.is_light()`, `b.has_tag("push")`, `b.tag_value("cam")` |
| `n.findIndex(t in beat)` | `beat_at(&beats, t) -> Option<(index, local)>` (falls back to 0 like `Math.max(0, ...)`) |
| last start+dur | `beats_length(&beats)` |
| `zte(row)` / `Wte(h)` | `say_and_flags(&row)` / `default_say(h)` |
| `m_(s)` / `Ote(s)` / `d_(tok)` / `Ute(s)` | `flag_tokens(s)` / `parse_flags(s) -> Flags` / `parse_fx(tok) -> Option<Fx>` / `is_only_flags(s)` |
| `XA g_ ZA JA zA e_ t_ $A px n_ s_ a_ o_ c_` | `is_scene_tag(tok)` (union of every scene's flag regex) |
| `el(v)` / `$te(s, sp)` | `is_elevenlabs(v)` / `estimate_say_seconds(s, sp)` |
| `$2` / `Iee` | `poll_countdown_start(vo_start, vo_dur)` / `poll_length(vo_start, vo_dur)` |
| `V2(a)` / `QA(beat)` / `jee` | `chat_messages(a)` / `chat_message_times(a, vo_start, vo_dur)` / `chat_length(..)` |
| `yw(beat, words, wps)` | `word_times(b, &words, wps)` |
| `Yz(t, beat, words)` | `headline_word_times(fields, b, &words)` |
| `Ma(say, t, start, dur)` | `mouth_open(say, t, start, dur)` |
| `Mx(s)` | `parse_zoom(s) -> ZoomSpec {x, y, z}` |
| `u_(s)` / `LU(s)` | `parse_image_ref(s) -> (path, Area)` / `parse_area(s)` |

### Captions and mascot (`kit/captions.rs`)

| JS | Rust |
|---|---|
| `ww(e, t, beat, local, y, color?)` | `word_captions(c, f, b, local, y, Option<&str>)` |
| `jde(words)` / `B8(...)` | `word_chunks(&words)` / `draw_caption_words(c, &words, active, y, size, color, pop)` |
| caption colour lookup | `caption_color(f)` |
| `vw(e, t, beat, local, y, color)` | `line_captions(c, f, b, local, y, color)` |
| `mue(words, n, chars)` | `line_chunks(&words, n, chars)` |
| `yue(e, text, y, size, color)` | `accent_line(c, text, y, size, color)` |
| `fW(e, t, beat, local, color)` | `closing_card(c, f, b, local, color)` |
| `qz(e, t, art, i)` | `mascot_backdrop(c, t, art, i)` |
| `Fce(fields)` / `Rce(fields)` | `art_style(f)` / `character_color(f)` |

### Story visuals (`kit/visuals.rs`)

Visual signature: `(c, f, th, b, local, appear)` where `local` = seconds into the
beat (JS passes 5 when not animating in) and `appear` = entrance progress.

| JS | Rust |
|---|---|
| `X_(e, t, n, beats, i, local, appear, animateIn)` | `draw_visual(c, f, th, &beats, i, local, appear, animate_in, video: Option<&Pixmap>)` |
| `Yce` | `visual_title(c, f, th, b, appear)` |
| `Xce Zce Jce ede tde nde sde ide ade rde ode lde cde dde hde pde gde` | `visual_number visual_chart visual_flow visual_dots visual_wallet visual_follow visual_bars visual_wallets visual_lag visual_steps visual_card visual_cta visual_poll visual_stamp visual_coin visual_crosshair visual_radar` |
| `yde` / `bde` | `visual_tier(c, f, th, &beats, i, local, appear)` / `visual_chat(...)` |
| `vde` | `visual_screen(c, f, th, b, local, appear, video)` |
| `zce` / `Wce` / `$ce` | `story_light_background(c, t)` / `story_dark_background(c, f)` / `dot_grid(c, th, t)` |
| `Vce` / `Gce` | `story_headline(c, f, th, b, local, ghost)` / `kinetic_word(...)` |
| `qce` | `story_kicker(c, f, th)` |
| `Ux` / `zx` / `_o` / `Y_` | `sign_color(th, text)` / `big_value(c, f, th, shown, raw, y, max)` / `sub_line(c, th, text, top, size)` / `panel(c, th, x, y, w, h, r)` |
| `xde` | `wipe(c, th, local)` |
| `oU` / `lU` / `Fee` / `Qce` | `chart_draw_seconds(b)` / `chart_points(a)` / `chart_values(a)` / `format_chart_value(fmt, v)` |
| `hU` / `uU` / `fU` | `radar_sounds(a)` / `radar_pulses(kind)` / `radar_offset(skip)` |
| `H2` / `fde` / `wde` | `parse_tier(a)` / `crosshair_shapes(a)` / `wrap_bubble(&c, text, max_w)` |
| `Xz` / `Qz` | `crosshair_shape(c, kind, x, y, size, color, lineup_r)` / `game_backdrop(c, x, y, w, h, t, enemy)` |

### Not in the kit

| JS | Why / where |
|---|---|
| `Rc`, `Ox`, `q4`, `Wg`, `K4`, `bg`, `Y4` | three.js renderer, mascot rig and textures: `src/gfx3d.rs` (other agent) |
| `Q4`, `jce`, `Dce`, `Bce`, `Lce`, `kde`, `Sde` | story-only beat renderer (needs the 3D mascot); port in `story.rs` |
| `hy`, `fy`, `Jr()` | app perf settings; treat `Jr().fast3d` as `false`, `mediumQuality` as `false` |
| `lh`, `px`, `HA`, `fx`, `ky`, `or` hits in some scenes | name collisions with scene locals, not real uses |
| cutaway→diorama (`kW`, `rs Xn uh pi go Vn Ms Ds Pn`, `$x`, `tE`, `SW`, `TW`) | yard terrain shared by two scenes: diorama should `use super::cutaway::...` (make them `pub(crate)` there) |
| `ll` (morph, meme-style label), `is` (ink, = `shade`), `e1` (versus constant), `mo` (stickman, = `hash_signed`) | scene-local or already in the kit |
| voice cache, `GT`, `HU`, `y_`, `$U` (video time) | app/audio plumbing, not drawing |

## 3. JS idiom → `canvas.rs`

| JS | Rust |
|---|---|
| `e.fillStyle = x` | `c.set_fill_style(x)` (`&str`, `String`, `Style`, `Color`) |
| `e.strokeStyle`, `e.lineWidth`, `lineCap`, `lineJoin` | `set_stroke_style`, `set_line_width`, `set_line_cap("round")`, `set_line_join("round")` |
| `e.globalAlpha = a` / `*= a` | `c.set_global_alpha(a)` / `c.set_global_alpha(c.global_alpha() * a)` |
| `e.globalCompositeOperation = op` | `c.set_composite(op)` |
| `e.font = ...` | `set_font(c, size, weight, family)` or `c.set_font(css)` |
| `e.textAlign`, `e.textBaseline` | `set_text_align_str`, `set_text_baseline_str` |
| `e.measureText(s).width` | `c.measure_text(s)` |
| `e.letterSpacing = "4px"` (read back `undefined`) | `c.set_letter_spacing(4.0)`; it is saved/restored state |
| `e.shadowColor/Blur/OffsetX/Y` | `set_shadow_color`, `set_shadow_blur`, `set_shadow_offset(x, y)` |
| `e.setLineDash([a,b])`, `lineDashOffset` | `set_line_dash(&[a, b])`, `set_line_dash_offset` |
| `e.beginPath/moveTo/lineTo/arc/ellipse/quadraticCurveTo/bezierCurveTo/closePath/rect/roundRect` | same in snake_case; `arc(x, y, r, a0, a1, ccw)` always takes `ccw` |
| `roundRect(x, y, w, h, [a,b,c,d])` | `round_rect4(x, y, w, h, [tl, tr, br, bl])` |
| `fill()`, `stroke()`, `clip()`, `fill("evenodd")` | `fill()`, `stroke()`, `clip()`, `fill_even_odd()` |
| `fillRect/strokeRect/clearRect` | same in snake_case |
| `createLinearGradient` + stops | `canvas::linear_gradient(x0, y0, x1, y1, &[(0.0, "#fff"), ...])` |
| `createRadialGradient` + stops | `canvas::radial_gradient(x0, y0, r0, x1, y1, r1, &stops)` |
| `createPattern(img, "repeat")` | `canvas::pattern(&pixmap)` / `pattern_shared(arc)` → `Style` (**new**) |
| `e.filter = "blur(4px) saturate(2)"` | `c.set_filter("blur(4px) saturate(2)")`, `"none"` clears (**new**) |
| `translate/scale/rotate/transform/setTransform/resetTransform` | same; `get_transform()` |
| `drawImage(img, x, y, w, h)` / 9-arg | `draw_image(&pixmap, ...)` / `draw_image_sub(...)` |
| `drawImage(offscreenCanvas, x, y)` | `c.draw_canvas(&other, x, y)` |
| `document.createElement("canvas")` | `Canvas::new(w, h)` (keep in a `OnceLock`/struct field if it is cached in JS) |
| `imageSmoothingEnabled` | `set_image_smoothing(bool)` |
| `e.canvas.width/height` | `c.width()`, `c.height()`, pixels: `c.pix` (tiny-skia `Pixmap`, premultiplied RGBA) |
| `getImageData/putImageData` | work on `c.pix.data_mut()` directly (premultiplied!) |
| `new Path2D()` | build the path again (or use `tiny_skia::PathBuilder` on `c.pix`) |

## 4. Gotchas

- **`Le`, `dn`, `nn` do not clamp.** JS always wraps them around `pe(...)`; do the same
  with `progress`.
- **Rounding:** `Math.round(-2.5) = -2`, Rust `(-2.5f32).round() = -3`. Use `js_round`.
  `toFixed` → `to_fixed`; `toLocaleString("en-US")` → `group_thousands`/`locale_int`.
- **String length:** JS `.length` counts UTF-16 units; the kit uses `chars().count()`
  (same for BMP text; emoji count 1 instead of 2).
- **JS `%`** keeps the sign of the left side, same as Rust `%` on floats. Use
  `rem_euclid` only where the JS did `((x % m) + m) % m`.
- **`String.split(/\s+/)`** in JS gives a leading `""` for leading spaces; the kit's
  `split_whitespace` drops it. JS code usually `.filter(Boolean)`s anyway.
- **Paths are not consumed** by `fill()`/`stroke()` in `canvas.rs` (as in the browser),
  so `fill(); stroke();` on one path works. `begin_path()` clears it.
- **Fonts:** only the bundled faces exist (Chakra Petch 300–700 + 400/700 italic,
  JetBrains Mono 400–600, Montserrat 600/800/900, Anton, Press Start 2P). `Ae.board`
  (Arial) falls back to Montserrat, so board/Reddit layouts are slightly wider.
  Weights snap to the nearest bundled weight.
- **Radial gradients with an inner radius** (`r0 > 0`) are now handled for the
  concentric case (vignette); a non-concentric two-circle gradient still ignores `r0`.
- **Filters:** `set_filter` renders each draw call into a layer, filters it and
  composites, so it is slow on big shapes; the shadow is skipped while a filter is
  set. Blur radius = CSS `blur(px)` (σ). Clear it (`"none"` or `restore`) as in JS.
- **Patterns** tile from the user-space origin, like the browser: `translate` before
  `fill_rect` to shift tiles.
- **`ctx.num` vs `cn`:** see Fields. `field_is_true` only accepts a JSON `true`
  (`"true"` is false), like `=== true`.
- **Light flag:** the JS kept a global `w_` (set by `Di`) that the vignette and the
  disclaimer read after the scene. It lives on the `Frame` (`set_light`); clones from
  `f.at(..)` share it.
- **Images:** `load_image` reads PNG only (tiny-skia). JPEG/WebP files and the
  Electron `mediaUrl` scheme are not supported; `assets/krypt.png` is used for the
  default logo if it exists (it does not yet, so the default logo draws nothing).
- **Video:** `Frame` has no video; scenes that drew `t.video` need the decoded frame
  passed in (see `visual_screen`). With `ctx.transparent` the background clip is
  composited by ffmpeg underneath: `render_frame` then skips the app background.
- **Voice timing:** `beats()` has no TTS clips, so `vo_dur` is 0 and words appear at
  `wps`. Plug the cached clip lengths into `beats_with_voice` for exact timing.
- **Shadow blur:** `canvas.rs` approximates the browser blur with σ = blur/2 (a box
  blur); glows look close but not pixel-identical.
- **Performance:** a full frame with background, grain, vignette and a visual takes
  ~80–150 ms in release. Avoid full-frame `set_filter` blurs every frame.
- **Name collisions:** the JS reused short names (`lh`, `px`, `or`...) as locals. Check
  the scene's own `const` before mapping a name through this table.

## 5. canvas.rs additions (backward compatible)

- `Style::Pattern`, `canvas::pattern(&Pixmap)`, `canvas::pattern_shared(Arc<Pixmap>)`.
- `Canvas::set_filter(&str)`, `Canvas::filter()`, `canvas::FilterOp`, `canvas::parse_filter`,
  `canvas::apply_color_filters(&mut Pixmap, &[FilterOp])` (blur, brightness, contrast,
  saturate, grayscale, sepia, invert, hue-rotate, opacity).
- Radial gradients honour `r0` when both circles share a centre.
