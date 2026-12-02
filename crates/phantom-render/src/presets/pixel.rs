//! `pixel` scene — Pixel story: a 180×320 pixel-art game scene scaled up with
//! nearest-neighbour, a typed RPG text box, menus, HUD, title and end cards.
//! Port of `qpe`.

use super::ink::toon;
use super::kit::{self, Beat};
use crate::{Canvas, FieldDef, FrameCtx, Narration, Preset, H, W};

pub struct Pixel;

const NI: f32 = 180.0;
const VX: f32 = 320.0;
const NT: f32 = W / NI;
const YN: f32 = 232.0;
const HS: &str = "#1A1A24";
const G1: &str = "#F8F8F8";
const PR: &str = "#C8CCD8";
const SETS: [&str; 10] = ["city", "room", "office", "street", "forest", "desert", "space", "shop", "bank", "void"];
const MOVES: [&str; 16] = ["idle", "talk", "walk", "run", "jump", "shock", "happy", "sad", "think", "point", "sit", "type", "phone", "fall", "dance", "sleep"];
const PROPS: [&str; 16] = ["coin", "cash", "phone", "letter", "key", "chest", "heart", "star", "bag", "laptop", "chart", "clock", "gift", "cup", "pizza", "trophy"];
const CAST: [&str; 6] = ["pip", "mo", "ivy", "zed", "tok", "lux"];

struct Look {
    mark: &'static str,
    color: &'static str,
    glasses: bool,
    height: f32,
}

fn look(n: &str) -> Look {
    let l = |mark, color, height| Look { mark, color, glasses: false, height };
    match n {
        "mo" => l("scarf", "#3F8CE8", 2.0),
        "ivy" => l("bow", "#F07AB4", -1.0),
        "zed" => Look { glasses: true, ..l("tie", "#F2C33A", 3.0) },
        "tok" => l("phones", "#45C46A", 0.0),
        "lux" => l("spikes", "#F29A3A", 1.0),
        _ => l("cap", "#E8423F", 0.0),
    }
}

/// `TM(seed)`.
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(1831565813);
        let mut n = self.0;
        n = (n ^ (n >> 15)).wrapping_mul(n | 1);
        n ^= n.wrapping_add((n ^ (n >> 7)).wrapping_mul(n | 61));
        ((n ^ (n >> 14)) as f64 / 4294967296.0) as f32
    }
}

fn jr(x: f32) -> f32 {
    kit::js_round(x)
}

/// `qt`: a pixel-snapped rect.
fn qt(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, col: &str) {
    c.set_fill_style(col);
    c.fill_rect(jr(x), jr(y), jr(w), jr(h));
}

struct Pal {
    sky: [&'static str; 2],
    far: &'static str,
    mid: &'static str,
    near: &'static str,
    ground: &'static str,
    ground_dark: &'static str,
    light: &'static str,
}

fn pal(set: &str, night: bool) -> Pal {
    let p = |a, b, far, mid, near, ground, ground_dark, light| Pal { sky: [a, b], far, mid, near, ground, ground_dark, light };
    match (set, night) {
        ("city", false) => p("#5FA8E8", "#8CC4F0", "#7A9CC8", "#4E6A9A", "#36486E", "#5A5E6E", "#3E4150", "#F8E08A"),
        ("city", true) => p("#14183A", "#232A5C", "#2C3570", "#1E2550", "#151A38", "#2A2C3A", "#1A1B26", "#FFD95A"),
        ("room", false) => p("#9FD0F0", "#C8E6F8", "#E8C9A0", "#C9A27A", "#8A5E3C", "#A0703E", "#7A522C", "#FFF2B0"),
        ("room", true) => p("#1C2048", "#2A3068", "#5A4A6E", "#4A3A5E", "#3A2A44", "#4A3448", "#33233A", "#7FD0FF"),
        ("office", false) => p("#9FD0F0", "#C8E6F8", "#C8CED6", "#9AA4B2", "#6E7888", "#7A8494", "#5A6272", "#9FF0FF"),
        ("office", true) => p("#14183A", "#232A5C", "#3A4254", "#2C3344", "#1E2432", "#2E3444", "#1E2230", "#7FE0FF"),
        ("street", false) => p("#6FB8F0", "#A8D8F8", "#E8A86E", "#C86E5A", "#7A4A5A", "#8A8A8A", "#6A6A6A", "#FFE08A"),
        ("street", true) => p("#1A1640", "#2E2662", "#5A3A6A", "#3E2A50", "#2A1E3A", "#3A3848", "#262432", "#FF8AD0"),
        ("forest", false) => p("#7EC8F0", "#B8E4F8", "#6AA86A", "#3E8A4E", "#2A5E36", "#6A8A3A", "#4E6A2A", "#FFE070"),
        ("forest", true) => p("#0E1A2E", "#1A2E48", "#1E3A3A", "#14302A", "#0C201C", "#1E2E1E", "#121E12", "#FF9A3A"),
        ("desert", false) => p("#F0B86A", "#F8D898", "#E8A060", "#D88850", "#B86A3E", "#E8C080", "#C8A060", "#FFF0A0"),
        ("desert", true) => p("#1E1A3E", "#3A2E5E", "#5A4A6E", "#4A3A5A", "#3A2C48", "#6A5A6A", "#4A3E4E", "#F8F0C0"),
        ("space", _) => p("#0A0A1E", "#141432", "#3A2A6A", "#5A3A9A", "#2A2A4A", "#6A6A7A", "#4A4A5A", "#9AE8FF"),
        ("shop", false) => p("#F8E8C8", "#FFF4DC", "#E86E5A", "#F2B84A", "#8A5A3A", "#C89A6A", "#A07A4E", "#FFF8C0"),
        ("shop", true) => p("#2A2244", "#3A2E5A", "#7A3A4A", "#8A6A3A", "#4A322A", "#5A4438", "#3E2E26", "#FFD070"),
        ("bank", false) => p("#E8ECF0", "#F8FAFC", "#D8D0C0", "#B8AC98", "#8A7E6A", "#C8C0B0", "#A8A090", "#F2C83A"),
        ("bank", true) => p("#2A2E3E", "#3A3E52", "#5A5648", "#48443A", "#36332C", "#4A4840", "#36342E", "#F2C83A"),
        _ => p("#000000", "#000000", "#000000", "#000000", "#000000", "#000000", "#000000", "#FFFFFF"),
    }
}

/// `Bpe`: the backdrop on the small canvas.
fn backdrop(e: &mut Canvas, t: &str, n: bool, s: f32, i: f32, rain: bool) {
    let r = pal(t, n);
    let o = |c: f32| jr(-i * c);
    for k in 0..8 {
        qt(e, 0.0, k as f32 * (YN / 8.0), NI, YN / 8.0 + 1.0, if k < 4 { r.sky[0] } else { r.sky[1] });
    }
    if n || t == "space" {
        let mut st = Rng(7);
        let cnt = if t == "space" { 70 } else { 40 };
        for a in 0..cnt {
            let x = (st.next() * NI).floor();
            let y = 84.0 + (st.next() * 110.0).floor();
            if (s * (1.5 + st.next() * 3.0) + a as f32).sin() > -0.3 {
                let col = if st.next() > 0.8 { "#FFF3A0" } else { "#FFFFFF" };
                qt(e, x, y, 1.0, 1.0, col);
            }
        }
    } else if !matches!(t, "room" | "office" | "shop" | "bank" | "void") {
        for k in 0..3 {
            let kf = k as f32;
            let x = ((kf * 70.0 + s * (3.0 + kf)) % (NI + 40.0) - 30.0).floor();
            let y = 100.0 + kf * 18.0;
            qt(e, x, y, 22.0, 4.0, "#FFFFFF");
            qt(e, x + 4.0, y - 3.0, 12.0, 3.0, "#FFFFFF");
        }
    }
    let mut l = Rng(31);
    match t {
        "city" | "street" => {
            for (h, u, f, p) in [(0.3, r.far, YN - 40.0, 90.0), (0.6, r.mid, YN - 10.0, 70.0)] {
                let mut m = -20.0 + o(h) % 40.0;
                while m < NI + 20.0 {
                    let g = 18.0 + (l.next() * 16.0).floor();
                    let w = 30.0 + (l.next() * p).floor();
                    qt(e, m, f - w, g, w + 50.0, u);
                    let mut y = f - w + 4.0;
                    while y < f - 4.0 {
                        let mut b = m + 3.0;
                        while b < m + g - 3.0 {
                            let v = (if n { 0.55 } else { 0.15 }) > ((b * 12.9 + y * 78.2 + (s * 0.5).floor()).sin() + 1.0) / 2.0;
                            qt(e, b, y, 2.0, 3.0, if v { r.light } else if u == r.far { r.mid } else { r.near });
                            b += 5.0;
                        }
                        y += 6.0;
                    }
                    m += g + 2.0;
                }
            }
            if t == "street" {
                for h in 0..3 {
                    let u = 6.0 + h as f32 * 60.0 + o(0.9) % 60.0;
                    qt(e, u, YN - 46.0, 50.0, 46.0, r.near);
                    let mut f = 0.0;
                    while f < 50.0 {
                        qt(e, u + f, YN - 50.0, 3.0, 6.0, if h % 2 == 1 { "#F2F2F2" } else { r.light });
                        f += 6.0;
                    }
                    qt(e, u + 6.0, YN - 36.0, 18.0, 14.0, if n { r.light } else { "#9AD0F0" });
                    qt(e, u + 32.0, YN - 30.0, 10.0, 30.0, r.ground_dark);
                }
            }
            let c = 150.0 + o(1.0) % 200.0;
            qt(e, c, YN - 60.0, 2.0, 60.0, "#2A2A3A");
            qt(e, c - 3.0, YN - 64.0, 8.0, 4.0, if n { r.light } else { "#D8D8D8" });
        }
        "room" | "office" => {
            qt(e, 0.0, 0.0, NI, YN, r.far);
            qt(e, 0.0, YN - 30.0, NI, 30.0, r.mid);
            let c = 38.0 + o(0.8);
            qt(e, c, 110.0, 50.0, 46.0, "#2A2A3A");
            qt(e, c + 2.0, 112.0, 46.0, 42.0, if n { "#1C2048" } else { "#9FD0F0" });
            if n {
                for h in 0..6 {
                    let hf = h as f32;
                    if (s * (1.5 + hf * 0.7) + hf).sin() > -0.3 {
                        qt(e, c + 4.0 + ((h * 13) % 26) as f32, 115.0 + ((h * 7) % 14) as f32, 1.0, 1.0, "#FFFFFF");
                    }
                }
                qt(e, c + 34.0, 118.0, 6.0, 6.0, "#F8F0C0");
            }
            qt(e, c + 24.0, 112.0, 2.0, 42.0, "#2A2A3A");
            qt(e, c + 2.0, 132.0, 46.0, 2.0, "#2A2A3A");
            if t == "office" {
                for u in 0..2 {
                    let f = 90.0 + u as f32 * 50.0 + o(0.9);
                    qt(e, f, YN - 22.0, 40.0, 4.0, r.near);
                    qt(e, f + 4.0, YN - 18.0, 3.0, 18.0, r.near);
                    qt(e, f + 33.0, YN - 18.0, 3.0, 18.0, r.near);
                    qt(e, f + 12.0, YN - 38.0, 18.0, 13.0, "#1A1A24");
                    qt(e, f + 14.0, YN - 36.0, 14.0, 9.0, if (s * 6.0 + u as f32).sin() > 0.0 { r.light } else { "#5AC0E0" });
                    qt(e, f + 19.0, YN - 25.0, 4.0, 3.0, "#1A1A24");
                }
                let h = 128.0 + o(0.8);
                qt(e, h, 104.0, 14.0, 14.0, "#F2F2F2");
                qt(e, h + 6.0, 105.0, 2.0, 6.0 + (s.floor() % 2.0), "#1A1A24");
            } else {
                qt(e, 100.0 + o(0.9), YN - 18.0, 60.0, 18.0, r.near);
                qt(e, 100.0 + o(0.9), YN - 22.0, 60.0, 5.0, "#E8E8F0");
                qt(e, 102.0 + o(0.9), YN - 28.0, 14.0, 7.0, "#F2F2F2");
                qt(e, 104.0 + o(0.8), 120.0, 18.0, 24.0, "#E8423F");
                qt(e, 107.0 + o(0.8), 124.0, 12.0, 6.0, "#F2C33A");
            }
        }
        "forest" => {
            for (cc, h, u) in [(0.3, r.far, YN - 30.0), (0.6, r.mid, YN - 6.0)] {
                for f in -1..9i32 {
                    let p = f as f32 * 24.0 + o(cc) % 24.0;
                    let m = 40.0 + ((f * 37) % 20) as f32;
                    for g in 0..5 {
                        let gf = g as f32;
                        qt(e, p + 10.0 - gf * 3.0, u - m + gf * 9.0, 4.0 + gf * 6.0, 10.0, h);
                    }
                    qt(e, p + 10.0, u - 8.0, 4.0, 12.0, "#4A3A2A");
                }
            }
            if n {
                let c = 120.0 + o(1.0);
                let h = (s * 8.0).floor() % 3.0;
                qt(e, c, YN - 3.0, 14.0, 3.0, "#5A3A2A");
                qt(e, c + 3.0, YN - 9.0 - h, 8.0, 6.0 + h, "#FF8A2A");
                qt(e, c + 5.0, YN - 13.0 - h, 4.0, 5.0, "#FFE05A");
            }
        }
        "desert" => {
            qt(e, 110.0 + o(0.1), 110.0, 22.0, 22.0, r.light);
            for (h, u, f) in [(0.3f32, r.far, YN - 26.0), (0.6, r.mid, YN - 12.0)] {
                let mut p = -40.0;
                while p < NI + 40.0 {
                    let m = p + o(h) % 80.0;
                    let g = jr(10.0 + (m * 0.05 + h * 9.0).sin() * 8.0);
                    qt(e, p, f - g, 2.0, g + 40.0, u);
                    p += 2.0;
                }
            }
            let c = 40.0 + o(0.9);
            qt(e, c, YN - 30.0, 6.0, 30.0, "#3E8A4E");
            qt(e, c - 6.0, YN - 22.0, 6.0, 4.0, "#3E8A4E");
            qt(e, c - 6.0, YN - 28.0, 3.0, 6.0, "#3E8A4E");
        }
        "space" => {
            qt(e, 44.0 + o(0.2), 104.0, 40.0, 40.0, r.mid);
            qt(e, 44.0 + o(0.2), 104.0, 40.0, 12.0, r.far);
            qt(e, 36.0 + o(0.2), 124.0, 56.0, 3.0, "#C8A0F0");
            let c = (s * 0.4) % 1.0;
            if c < 0.25 {
                qt(e, NI - c * 600.0, 96.0 + c * 80.0, 4.0, 1.0, "#FFFFFF");
            }
        }
        "shop" | "bank" => {
            qt(e, 0.0, 0.0, NI, YN, r.far);
            let mut c = 96.0;
            while c < YN - 40.0 {
                qt(e, 10.0 + o(0.7), c + 18.0, 160.0, 3.0, r.near);
                let mut h = 14.0;
                while h < 166.0 {
                    let cols = ["#E8423F", "#3F8CE8", "#45C46A", r.light];
                    qt(e, h + o(0.7), c + 8.0, 6.0, 10.0, cols[(((h + c) / 10.0).floor() as usize) % 4]);
                    h += 10.0;
                }
                c += 30.0;
            }
            qt(e, o(1.1), YN - 34.0, NI + 60.0, 34.0, r.mid);
            qt(e, o(1.1), YN - 36.0, NI + 60.0, 3.0, r.near);
            if t == "bank" {
                let c = 112.0 + o(0.7);
                qt(e, c, 104.0, 40.0, 40.0, "#8A8A9A");
                qt(e, c + 4.0, 108.0, 32.0, 32.0, "#A8A8B8");
                let h = s * 1.5;
                for u in 0..3 {
                    let f = h + u as f32 * std::f32::consts::PI / 3.0;
                    let mut p = -10.0;
                    while p <= 10.0 {
                        qt(e, c + 19.0 + f.cos() * p, 123.0 + f.sin() * p, 2.0, 2.0, r.light);
                        p += 2.0;
                    }
                }
            }
        }
        _ => {}
    }
    if t != "void" {
        qt(e, 0.0, YN, NI, VX - YN, r.ground);
        let mut x = 0.0;
        while x < NI {
            qt(e, x + (x / 8.0) % 2.0 * 4.0, YN + 4.0, 3.0, 1.0, r.ground_dark);
            x += 8.0;
        }
        qt(e, 0.0, YN, NI, 1.0, r.ground_dark);
    }
    if rain {
        let mut c = Rng(99);
        for _ in 0..60 {
            let x = (c.next() * NI).floor();
            let y = ((c.next() * VX + s * 220.0) % YN).floor();
            qt(e, x, y, 1.0, 4.0, "#9AC8F0");
        }
    }
}

struct Actor<'a> {
    look: Look,
    mv: &'a str,
    t: f32,
    local: f32,
    talk: f32,
    facing: f32,
    prop: Option<&'a str>,
}

/// `Lpe`: one pixel character standing at x = `t`.
fn actor(e: &mut Canvas, t: f32, n: &Actor) {
    let s = &n.look;
    let (i, a, r, o) = (n.mv, n.t, n.local, n.facing);
    let l = |e: &mut Canvas, x: f32, y: f32, w: f32, h: f32, col: &str| qt(e, if o > 0.0 { t + x } else { t - x - w }, YN - y - h, w, h, col);
    let mut c = if matches!(i, "idle" | "talk" | "think") { (a * 2.2).floor() % 2.0 } else { 0.0 };
    let mut h = 0.0;
    if i == "jump" {
        h = jr((kit::clamp01(r / 0.7) * std::f32::consts::PI).sin().max(0.0) * 14.0);
    }
    if i == "happy" || i == "dance" {
        h = if (a * 5.0).floor() % 2.0 != 0.0 { 2.0 } else { 0.0 };
    }
    if i == "sit" {
        c = -6.0;
    }
    let u = (a * if i == "run" { 10.0 } else { 6.0 }).floor() % 2.0;
    if i == "fall" && r > 0.25 {
        l(e, -12.0, 0.0, 24.0, 8.0, HS);
        l(e, -11.0, 1.0, 22.0, 6.0, G1);
        l(e, -14.0, 0.0, 9.0, 9.0, HS);
        l(e, -13.0, 1.0, 7.0, 7.0, G1);
        l(e, -11.0, 3.0, 1.0, 1.0, HS);
        l(e, -9.0, 3.0, 1.0, 1.0, HS);
        for k in 0..3 {
            let tt = a * 4.0 + k as f32 * std::f32::consts::PI * 2.0 / 3.0;
            qt(e, t - o * 10.0 + tt.cos() * 7.0, YN - 14.0 + tt.sin() * 2.0, 2.0, 2.0, "#F2C33A");
        }
        return;
    }
    let f = h + c.max(0.0);
    let p = if i == "sit" { 6.0 } else { 0.0 };
    if i != "sit" {
        let sw = matches!(i, "walk" | "run" | "dance") && u != 0.0;
        l(e, -3.0 + if sw { 1.0 } else { 0.0 }, f, 2.0, 7.0, HS);
        l(e, 1.0 - if sw { 1.0 } else { 0.0 }, f, 2.0, 7.0, HS);
    } else {
        l(e, -3.0, 0.0, 8.0, 2.0, HS);
        l(e, 4.0, 0.0, 2.0, 4.0, HS);
    }
    let m = f + 7.0 - p;
    l(e, -5.0, m, 10.0, 10.0, HS);
    l(e, -4.0, m + 1.0, 8.0, 8.0, G1);
    l(e, -4.0, m + 1.0, 2.0, 8.0, PR);
    if s.mark == "tie" {
        l(e, 0.0, m + 3.0, 2.0, 6.0, s.color);
    }
    if s.mark == "scarf" {
        l(e, -4.0, m + 7.0, 8.0, 2.0, s.color);
        l(e, -3.0 - (a * 4.0).floor() % 2.0, m + 4.0, 2.0, 4.0, s.color);
    }
    let g = |e: &mut Canvas, x: f32, dx: f32, dy: f32| {
        let mm = dx.abs().max(dy.abs());
        let mut k = 0.0;
        while k <= mm {
            l(e, x + jr(dx * k / mm), m + 8.0 - jr(dy * k / mm) - 1.0, 2.0, 2.0, HS);
            k += 1.0;
        }
    };
    let w = (a * 6.0).floor() % 2.0;
    match i {
        "point" => {
            g(e, 4.0, 7.0, -1.0);
            g(e, -6.0, -1.0, 5.0);
        }
        "shock" => {
            g(e, 4.0, 3.0, -6.0);
            g(e, -6.0, -3.0, -6.0);
        }
        "happy" | "dance" => {
            g(e, 4.0, 3.0, -6.0 + w * 2.0);
            g(e, -6.0, -3.0, -6.0 + (1.0 - w) * 2.0);
        }
        "sad" => {
            g(e, 4.0, 1.0, 6.0);
            g(e, -6.0, -1.0, 6.0);
        }
        "think" => {
            g(e, 4.0, 1.0, -5.0);
            g(e, -6.0, -1.0, 5.0);
        }
        "phone" | "type" => {
            g(e, 4.0, 4.0, -2.0);
            g(e, -6.0, 2.0, -2.0);
        }
        "run" => {
            g(e, 4.0, 3.0, if u != 0.0 { -2.0 } else { 3.0 });
            g(e, -6.0, -3.0, if u != 0.0 { 3.0 } else { -2.0 });
        }
        "talk" => {
            g(e, 4.0, 3.0, jr((a * 5.0).sin() * 2.0));
            g(e, -6.0, -1.0, 5.0);
        }
        _ => {
            g(e, 4.0, 1.0, 5.0);
            g(e, -6.0, -1.0, 5.0);
        }
    }
    let y = m + 10.0;
    l(e, -6.0, y, 12.0, 11.0, HS);
    l(e, -5.0, y + 1.0, 10.0, 9.0, G1);
    l(e, -5.0, y + 1.0, 10.0, 2.0, PR);
    let b = (a + s.height * 0.7) % 3.2 < 0.12;
    let v = y + 5.0;
    if i == "sleep" {
        l(e, 0.0, v, 2.0, 1.0, HS);
        l(e, 3.0, v, 2.0, 1.0, HS);
        let ss = (a * 1.5).floor() % 3.0;
        let mut k = 0.0;
        while k <= ss {
            qt(e, t + o * (8.0 + k * 4.0), YN - y - 12.0 - k * 5.0, 3.0, 1.0, "#FFFFFF");
            k += 1.0;
        }
    } else if i == "shock" {
        l(e, 0.0, v - 1.0, 2.0, 3.0, HS);
        l(e, 3.0, v - 1.0, 2.0, 3.0, HS);
    } else if i == "happy" || i == "dance" {
        l(e, 0.0, v + 1.0, 1.0, 1.0, HS);
        l(e, 1.0, v + 2.0, 1.0, 1.0, HS);
        l(e, 3.0, v + 2.0, 1.0, 1.0, HS);
        l(e, 4.0, v + 1.0, 1.0, 1.0, HS);
    } else if i == "sad" {
        l(e, 0.0, v - 1.0, 2.0, 1.0, HS);
        l(e, 3.0, v - 1.0, 2.0, 1.0, HS);
        if (a * 2.0).floor() % 2.0 != 0.0 {
            l(e, 4.0, v - 3.0, 1.0, 2.0, "#5AB0F0");
        }
    } else if b {
        l(e, 0.0, v, 2.0, 1.0, HS);
        l(e, 3.0, v, 2.0, 1.0, HS);
    } else {
        l(e, 0.0, v, 2.0, 2.0, HS);
        l(e, 3.0, v, 2.0, 2.0, HS);
    }
    if s.glasses {
        l(e, -1.0, v + 2.0, 4.0, 1.0, HS);
        l(e, 2.0, v + 2.0, 4.0, 1.0, HS);
    }
    if i == "sad" {
        l(e, 1.0, v - 4.0, 3.0, 1.0, HS);
    } else if n.talk > 0.3 || i == "shock" {
        l(e, 1.0, v - 4.0, 3.0, 2.0, HS);
    } else {
        l(e, 1.0, v - 3.0, 3.0, 1.0, HS);
    }
    let k = y + 11.0;
    match s.mark {
        "cap" => {
            l(e, -6.0, k - 1.0, 12.0, 3.0, s.color);
            l(e, 4.0, k - 1.0, 4.0, 1.0, s.color);
        }
        "bow" => {
            l(e, -2.0, k - 1.0, 6.0, 3.0, s.color);
            l(e, 0.0, k, 2.0, 1.0, "#FFFFFF");
        }
        "phones" => {
            l(e, -6.0, k - 1.0, 12.0, 1.0, s.color);
            l(e, -7.0, y + 4.0, 2.0, 4.0, s.color);
            l(e, 5.0, y + 4.0, 2.0, 4.0, s.color);
        }
        "spikes" => {
            let mut x = -5i32;
            while x < 6 {
                l(e, x as f32, k - 1.0, 2.0, 3.0 + ((x + 6).rem_euclid(2)) as f32, s.color);
                x += 3;
            }
        }
        _ => {}
    }
    if i == "think" {
        let ss = (r * 3.0).floor() % 4.0;
        let mut kk = 0.0;
        while kk < ss {
            qt(e, t + o * (6.0 + kk * 4.0), YN - y - 14.0, 2.0, 2.0, "#FFFFFF");
            kk += 1.0;
        }
    }
    if i == "shock" {
        qt(e, t - 1.0, YN - k - 12.0, 2.0, 6.0, "#F2C33A");
        qt(e, t - 1.0, YN - k - 4.0, 2.0, 2.0, "#F2C33A");
    }
    if i == "phone" {
        l(e, 8.0, m + 7.0, 4.0, 6.0, "#2A2A3A");
        l(e, 9.0, m + 8.0, 2.0, 4.0, if (a * 8.0).sin() > 0.0 { "#7FE0FF" } else { "#4AA0C0" });
    }
    if let Some(pk) = n.prop {
        prop(e, pk, if o > 0.0 { t + 9.0 } else { t - 9.0 - 10.0 }, YN - m - 14.0, a, 1.0);
    }
}

/// `FW`: a 10×10 pixel prop.
fn prop(e: &mut Canvas, t: &str, n: f32, s: f32, i: f32, a: f32) {
    let r = |e: &mut Canvas, l: f32, c: f32, h: f32, u: f32, f: &str| qt(e, n + l * a, s + c * a, h * a, u * a, f);
    let o = (i * 3.0).floor() % 4.0 == 0.0;
    let blink = if (i * 6.0).sin() > 0.0 { "#7FE0FF" } else { "#4AA0C0" };
    let rects: &[(f32, f32, f32, f32, &str)] = match t {
        "coin" => &[(2., 0., 6., 10., "#B8860B"), (1., 1., 8., 8., "#F2C33A"), (4., 2., 2., 6., "#B8860B")],
        "cash" => &[(0., 2., 10., 6., "#2E8A4A"), (1., 3., 8., 4., "#5AC46A"), (4., 4., 2., 2., "#2E8A4A")],
        "letter" => &[(0., 2., 10., 7., "#F2F2F2"), (0., 2., 10., 1., "#C8C8D0"), (1., 3., 4., 3., "#C8C8D0"), (5., 3., 4., 3., "#C8C8D0")],
        "key" => &[(0., 3., 4., 4., "#F2C33A"), (4., 4., 6., 2., "#F2C33A"), (7., 6., 1., 2., "#F2C33A"), (9., 6., 1., 2., "#F2C33A")],
        "chest" => &[(0., 2., 10., 8., "#8A5A2A"), (0., 2., 10., 3., "#A8743A"), (4., 4., 2., 3., "#F2C33A")],
        "heart" => &[(1., 2., 3., 3., "#E8423F"), (6., 2., 3., 3., "#E8423F"), (0., 3., 10., 3., "#E8423F"), (1., 6., 8., 1., "#E8423F"), (2., 7., 6., 1., "#E8423F"), (4., 8., 2., 1., "#E8423F")],
        "star" => &[(4., 0., 2., 10., "#F2C33A"), (0., 4., 10., 2., "#F2C33A"), (2., 2., 6., 6., "#F2C33A")],
        "bag" => &[(1., 3., 8., 7., "#C8A06A"), (3., 1., 4., 2., "#A8804A"), (3., 5., 4., 3., "#2E8A4A")],
        "laptop" => &[(1., 1., 8., 6., "#2A2A3A"), (2., 2., 6., 4., "#7FE0FF"), (0., 7., 10., 2., "#8A8A9A")],
        "chart" => &[(0., 0., 10., 10., "#F2F2F2"), (1., 7., 2., 2., "#45C46A"), (4., 5., 2., 4., "#45C46A"), (7., 2., 2., 7., "#45C46A")],
        "clock" => &[(1., 1., 8., 8., "#F2F2F2"), (4., 2., 2., 3., "#2A2A3A"), (4., 4., 3., 2., "#2A2A3A")],
        "gift" => &[(0., 3., 10., 7., "#E8423F"), (4., 3., 2., 7., "#F2C33A"), (2., 1., 6., 2., "#F2C33A")],
        "cup" => &[(1., 2., 7., 8., "#F2F2F2"), (8., 4., 2., 3., "#F2F2F2"), (2., 3., 5., 2., "#8A5A2A")],
        "pizza" => &[(0., 0., 10., 2., "#C8863A"), (1., 2., 8., 2., "#F2C33A"), (2., 4., 6., 2., "#F2C33A"), (3., 6., 4., 2., "#F2C33A"), (4., 8., 2., 2., "#F2C33A"), (3., 3., 2., 2., "#E8423F")],
        "trophy" => &[(2., 0., 6., 5., "#F2C33A"), (0., 1., 2., 3., "#F2C33A"), (8., 1., 2., 3., "#F2C33A"), (4., 5., 2., 3., "#F2C33A"), (2., 8., 6., 2., "#B8860B")],
        _ => &[],
    };
    for &(x, y, w, h, col) in rects {
        r(e, x, y, w, h, col);
    }
    if t == "coin" && o {
        r(e, 2.0, 2.0, 1.0, 2.0, "#FFFFFF");
    }
    if t == "phone" {
        r(e, 2.0, 0.0, 6.0, 10.0, "#2A2A3A");
        r(e, 3.0, 1.0, 4.0, 7.0, blink);
    }
}

fn pixel_font(c: &mut Canvas, size: f32) {
    kit::set_font(c, size, 400, kit::family::PIXEL);
    c.set_text_baseline_str("top");
}

/// `iE`: wrap words to `max`.
fn wrap(c: &Canvas, t: &str, n: f32) -> Vec<String> {
    let mut out = vec![];
    let mut a = String::new();
    for r in t.split_whitespace() {
        let o = if a.is_empty() { r.to_string() } else { format!("{a} {r}") };
        if c.measure_text(&o) > n && !a.is_empty() {
            out.push(std::mem::replace(&mut a, r.to_string()));
        } else {
            a = o;
        }
    }
    if !a.is_empty() {
        out.push(a);
    }
    out
}

/// `av`: a black box with a white pixel frame.
fn frame_box(e: &mut Canvas, t: f32, n: f32, s: f32, i: f32) {
    e.set_fill_style("#000000");
    e.fill_rect(t, n, s, i);
    e.set_fill_style("#FFFFFF");
    let a = NT;
    e.fill_rect(t + a, n + a, s - a * 2.0, a);
    e.fill_rect(t + a, n + i - a * 2.0, s - a * 2.0, a);
    e.fill_rect(t + a, n + a, a, i - a * 2.0);
    e.fill_rect(t + s - a * 2.0, n + a, a, i - a * 2.0);
}

fn take(s: &str, n: i64) -> String {
    s.chars().take(n.max(0) as usize).collect()
}

/// `Ope`: the typed text box (and the speaker's name tab).
fn text_box(e: &mut Canvas, t: &str, n: i64, s: &str, i: f32) {
    let a = NT * 4.0;
    let r = NT * 246.0;
    let o = W - NT * 8.0;
    let l = NT * 62.0;
    frame_box(e, a, r, o, l);
    pixel_font(e, 40.0);
    let c = wrap(e, t, o - NT * 14.0);
    let mut h = n;
    let mut u = vec![];
    for p in &c {
        if h <= 0 {
            break;
        }
        u.push(take(p, h));
        h -= p.chars().count() as i64 + 1;
    }
    let f = &u[u.len().saturating_sub(3)..];
    e.set_fill_style("#FFFFFF");
    for (m, p) in f.iter().enumerate() {
        e.fill_text(p, a + NT * 7.0, r + NT * 9.0 + m as f32 * 16.0 * NT);
    }
    if n >= t.chars().count() as i64 && (i * 2.5).floor() % 2.0 == 0.0 {
        e.begin_path();
        e.move_to(a + o - NT * 12.0, r + l - NT * 10.0);
        e.line_to(a + o - NT * 6.0, r + l - NT * 10.0);
        e.line_to(a + o - NT * 9.0, r + l - NT * 6.0);
        e.close_path();
        e.fill();
    }
    if !s.is_empty() {
        pixel_font(e, 30.0);
        let p = e.measure_text(s) + NT * 10.0;
        frame_box(e, a + NT * 4.0, r - NT * 13.0, p, NT * 16.0);
        e.set_fill_style("#F2C33A");
        e.fill_text(s, a + NT * 9.0, r - NT * 9.0);
    }
}

/// `Upe`: the choice menu (cursor cycles, then the first option blinks as picked).
fn menu(e: &mut Canvas, t: &[String], n: f32, s: f32, i: f32) {
    pixel_font(e, 40.0);
    let a = t.iter().map(|u| e.measure_text(u)).fold(f32::MIN, f32::max) + NT * 26.0;
    let r = t.len() as f32 * 16.0 * NT + NT * 12.0;
    let o = W - a - NT * 8.0;
    let l = NT * 246.0 - r - NT * 6.0;
    frame_box(e, o, l, a, r);
    let c = n > s * 0.6;
    let h = if c { 0 } else { (n / 0.45).floor() as usize % t.len() };
    for (f, u) in t.iter().enumerate() {
        let ff = f as f32;
        e.set_fill_style(if c && f == 0 && (i * 8.0).floor() % 2.0 != 0.0 { "#F2C33A" } else { "#FFFFFF" });
        e.fill_text(u, o + NT * 18.0, l + NT * 8.0 + ff * 16.0 * NT);
        if f == h {
            e.set_fill_style("#FFFFFF");
            e.begin_path();
            e.move_to(o + NT * 7.0, l + NT * 8.0 + ff * 16.0 * NT);
            e.line_to(o + NT * 13.0, l + NT * 11.0 + ff * 16.0 * NT);
            e.line_to(o + NT * 7.0, l + NT * 14.0 + ff * 16.0 * NT);
            e.close_path();
            e.fill();
        }
    }
}

/// `zpe`: hearts and coin counter.
fn hud(e: &mut Canvas, coins: Option<f32>, hp: Option<f32>, s: f32) {
    pixel_font(e, 34.0);
    if let Some(n) = hp {
        for i in 0..5 {
            let a = (i as f32) < n;
            let r = NT * 6.0 + i as f32 * 13.0 * NT;
            let o = NT * 8.0;
            e.set_fill_style("#000000");
            e.fill_rect(r - NT, o - NT, NT * 12.0, NT * 11.0);
            e.set_fill_style(if a { "#E8423F" } else { "#3A3A4A" });
            for (l, c, h, u) in [(1., 1., 3., 3.), (6., 1., 3., 3.), (0., 2., 10., 3.), (1., 5., 8., 1.), (2., 6., 6., 1.), (4., 7., 2., 1.)] {
                e.fill_rect(r + l * NT, o + c * NT, h * NT, u * NT);
            }
        }
    }
    if let Some(t) = coins {
        let i = format!("x{}", kit::js_string(Some(&serde_json::json!(t))));
        let a = e.measure_text(&i);
        let r = W - a - NT * 8.0;
        let o = NT * 9.0;
        e.set_fill_style("#000000");
        e.fill_rect(r - NT * 16.0, o - NT * 2.0, a + NT * 18.0, NT * 13.0);
        e.set_fill_style(if (s * 3.0).floor() % 4.0 != 0.0 { "#F2C33A" } else { "#FFF3A0" });
        e.fill_rect(r - NT * 13.0, o, NT * 8.0, NT * 9.0);
        e.set_fill_style("#B8860B");
        e.fill_rect(r - NT * 10.0, o + NT * 2.0, NT * 2.0, NT * 5.0);
        e.set_fill_style("#FFFFFF");
        e.fill_text(&i, r, o + NT);
    }
}

/// `Wpe`: the top label.
fn label(e: &mut Canvas, t: &str) {
    let n = toon::no_stars(t).trim().to_uppercase();
    if n.is_empty() {
        return;
    }
    pixel_font(e, 36.0);
    let s = e.measure_text(&n) + NT * 14.0;
    let i = (W - s) / 2.0;
    let a = NT * 26.0;
    frame_box(e, i, a, s, NT * 16.0);
    e.set_fill_style("#FFFFFF");
    e.fill_text(&n, i + NT * 7.0, a + NT * 5.0);
}

/// `$pe`: the title card.
fn title(e: &mut Canvas, t: &str, n: f32, s: f32) {
    e.set_fill_style("#000000");
    e.fill_rect(0.0, 0.0, W, H);
    let i = toon::no_stars(t).trim().to_uppercase();
    pixel_font(e, 76.0);
    let a = wrap(e, &i, W - NT * 20.0);
    let r = if n < 0.12 { 0.6 } else { 1.0 };
    e.save();
    e.translate(W / 2.0, H / 2.0 - NT * 20.0);
    e.scale(r, r);
    for (l, o) in a.iter().enumerate() {
        let c = e.measure_text(o);
        let h = (l as f32 - (a.len() as f32 - 1.0) / 2.0) * 22.0 * NT - 38.0;
        e.set_fill_style("#E8423F");
        e.fill_text(o, -c / 2.0 + NT, h + NT);
        e.set_fill_style(if (s * 4.0).floor() % 2.0 != 0.0 { "#FFFFFF" } else { "#F2C33A" });
        e.fill_text(o, -c / 2.0, h);
    }
    e.restore();
    pixel_font(e, 30.0);
    if (s * 1.6).floor() % 2.0 == 0.0 {
        let o = "PRESS START";
        e.set_fill_style("#FFFFFF");
        let w = e.measure_text(o);
        e.fill_text(o, (W - w) / 2.0, H / 2.0 + NT * 40.0);
    }
}

/// `Hpe`: the end line typed alone on black.
fn end_card(e: &mut Canvas, t: &str, n: i64, s: f32) {
    e.set_fill_style("#000000");
    e.fill_rect(0.0, 0.0, W, H);
    pixel_font(e, 48.0);
    let i = wrap(e, &toon::no_stars(t), W - NT * 24.0);
    let mut a = n;
    let r = H / 2.0 - i.len() as f32 * 20.0 * NT / 2.0;
    let o = 0.85 + (s * 2.0).sin() * 0.15;
    e.set_fill_style(format!("rgba(255,255,255,{o})"));
    let (mut l, mut c) = (0.0, r);
    for (u, h) in i.iter().enumerate() {
        if a <= 0 {
            continue;
        }
        let f = take(h, a);
        a -= h.chars().count() as i64 + 1;
        let m = (W - e.measure_text(h)) / 2.0;
        e.fill_text(&f, m, r + u as f32 * 20.0 * NT);
        l = m + e.measure_text(&f);
        c = r + u as f32 * 20.0 * NT;
    }
    if (s * 2.2).floor() % 2.0 == 0.0 {
        e.fill_rect(l + 6.0, c, NT * 6.0, NT * 8.0);
    }
}

fn place(beats: &[Beat], i: usize, field: &str) -> &'static str {
    let s = toon::sticky(beats, i, "set");
    let s = if s.is_empty() { field.to_string() } else { s };
    SETS.iter().find(|x| **x == s).copied().unwrap_or("city")
}

fn draw_pixel(e: &mut Canvas, f: &kit::Frame, transparent: bool) {
    let n = f.beats();
    if n.is_empty() {
        return;
    }
    let (i, r, s) = toon::current(&n, f.t, f.timing.body);
    let a = &n[i];
    let cf = f.text("cast");
    let o = toon::cast(if cf.is_empty() { "pip;mo" } else { &cf }, &CAST, "pip");
    let l = o.len();
    let c = toon::who(a).min(l - 1);
    let h = toon::no_stars(&a.headline);
    let hl = h.chars().count();
    let has_vo = a.vo_dur > 0.0;
    let typed = if has_vo {
        (kit::clamp01((r - a.vo_start) / (a.vo_dur * 0.92).max(0.3)) * hl as f32).floor()
    } else {
        ((r - 0.1).max(0.0) * 22.0).floor()
    } as i64;
    if toon::has(a, "title") {
        title(e, &h, r, s);
        f.set_light(false);
        return;
    }
    if toon::has(a, "end") {
        end_card(e, &h, typed, s);
        f.set_light(false);
        return;
    }
    let p = f.text("set");
    let m = place(&n, i, &p);
    let g = toon::night(&n, i, &f.text("time"));
    let mut y = Canvas::new(NI as u32, VX as u32);
    y.set_image_smoothing(false);
    let b = toon::has(a, "solo");
    let v: Vec<f32> = if l == 1 || b { vec![90.0] } else if l == 2 { vec![62.0, 118.0] } else { vec![44.0, 90.0, 136.0] };
    let x: Vec<f32> = (0..l).map(|ce| if b { if ce == c { 90.0 } else { -999.0 } } else { v[ce] }).collect();
    let k = jr((x[c] - 90.0) * 0.3 + (s * 0.4).sin() * 3.0);
    if !transparent {
        backdrop(&mut y, m, g, s, k + i as f32 * 7.0, toon::has(a, "rain"));
    }
    let sm = toon::moves(&a.visual, l, c, &MOVES);
    let tp = toon::props(&a.b, &PROPS, false);
    for ce in 0..l {
        if x[ce] < -100.0 {
            continue;
        }
        let mv = sm[ce].as_str();
        let mut ne = x[ce] - k;
        if mv == "walk" || mv == "run" {
            ne += jr((kit::clamp01(r / a.dur.max(0.5)) - 0.5) * if mv == "run" { 60.0 } else { 30.0 });
        }
        let facing = if l > 1 && !b { if x[ce] < 90.0 { 1.0 } else { -1.0 } } else { 1.0 };
        let talk = if mv == "talk" { toon::talk_amount(&h, r, a, (hl as f32 / 22.0).max(0.4)) } else { 0.0 };
        let act = Actor {
            look: look(&o[ce]),
            mv,
            t: s + ce as f32 * 0.37,
            local: r,
            talk,
            facing,
            prop: toon::prop_for(&tp, ce, l, b, c).map(|p| p.kind.as_str()),
        };
        actor(&mut y, ne, &act);
    }
    if let Some(pp) = tp.iter().find(|p| p.who >= l) {
        prop(&mut y, &pp.kind, 75.0, 120.0 + jr((s * 3.0).sin() * 2.0), s, 3.0);
    }
    let sh = toon::shot(a);
    let close = match sh {
        Some(v) => v == "close",
        None => i > 0 && i % 3 == 1 && !b,
    };
    let shake = if toon::has(a, "shake") && r < 0.5 { jr((r * 60.0).sin() * 2.0) } else { 0.0 };
    let wiped = i > 0 && place(&n, i - 1, &p) != m;
    let cam = kit::camera(a, r, kit::Rect::FRAME);
    e.save();
    e.set_image_smoothing(false);
    if kit::camera_moved(&cam) {
        kit::apply_camera(e, &cam, kit::Rect::FRAME);
    }
    let pw = if close { 72.0 } else { 120.0 };
    let nh = pw * H / W;
    let ev: Vec<f32> = x.iter().filter(|d| **d > -100.0).map(|d| d - k).collect();
    let (mn, mx) = (ev.iter().cloned().fold(f32::MAX, f32::min), ev.iter().cloned().fold(f32::MIN, f32::max));
    let j = if ev.is_empty() { 90.0 } else { (mn + mx) / 2.0 };
    let ll = if close { x[c] - k } else { j + (x[c] - k - j) * 0.3 };
    let z = if ev.is_empty() { 0.0 } else { mn - 12.0 };
    let hh = if ev.is_empty() { NI } else { mx + 12.0 };
    let gx = if close || hh - z > pw { ll - pw / 2.0 } else { z.min((hh - pw).max(ll - pw / 2.0)) };
    let jx = gx.clamp(0.0, NI - pw);
    let wy = YN - nh * if close { 0.72 } else { 0.7 };
    e.draw_image_sub(&y.pix, jx, wy, pw, nh, shake * NT, 0.0, W, H);
    e.restore();
    if wiped && r < 0.4 {
        let de = r / 0.4;
        let ce = NT * 20.0;
        e.set_fill_style("#000000");
        let mut yy = 0.0;
        while yy < H {
            let mut xx = 0.0;
            while xx < W {
                if ((xx / ce + yy / ce) % 7.0) / 7.0 > de {
                    e.fill_rect(xx, yy, ce, ce);
                }
                xx += ce;
            }
            yy += ce;
        }
    }
    let num = |k: &str| {
        let v = toon::sticky(&n, i, k);
        if v.is_empty() { None } else { Some(kit::js_number(&serde_json::Value::String(v))) }
    };
    hud(e, num("coins"), num("hp"), s);
    label(e, &a.a);
    if let Some(ch) = a.tags.iter().find_map(|t| t.strip_prefix("choice=")) {
        if r > 0.3 {
            let opts: Vec<String> = ch.split('/').map(|d| d.replace('_', " ").to_uppercase()).take(3).collect();
            menu(e, &opts, r, a.dur, s);
        }
    }
    let speaker = if sm[c] == "talk" && l > 1 { o[c].to_uppercase() } else { String::new() };
    if f.text("captions") != "off" {
        text_box(e, &h, typed, &speaker, s);
    }
    kit::post_effects(e, a, r);
    f.set_light(false);
}

impl Preset for Pixel {
    /// The shared builder plus the `pixel` toon stings and action sounds.
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::plan_from_beats(ctx, &kit::beats(ctx.fields), &crate::audio::Style::detect(ctx.fields).with_toon("pixel"))
    }
    fn id(&self) -> &'static str {
        "pixel"
    }
    fn name(&self) -> &'static str {
        "Pixel story"
    }
    fn about(&self) -> &'static str {
        "A retro pixel-art game cutscene: typed text box, menus, HUD and title cards."
    }
    fn fields(&self) -> Vec<FieldDef> {
        toon::fields("pixel")
    }
    fn ai_help(&self) -> &'static str {
        crate::styles::scene_ai_help("pixel")
    }
    fn duration(&self, ctx: &FrameCtx) -> f32 {
        kit::timing("pixel", ctx.fields).total
    }
    fn narration(&self, ctx: &FrameCtx) -> Vec<Narration> {
        toon::narration(ctx)
    }
    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = kit::FrameAssets::from_fields(ctx.fields);
        let transparent = ctx.transparent;
        kit::render_frame(ctx, c, "pixel", &assets, |c, f| draw_pixel(c, f, transparent));
    }
}
