//! The PlayStation 2 picture: what makes low-poly read as "PS2" rather than
//! modern indie. Applied to a small (≈360×640) 3D render:
//!
//! 1. console colour: a touch more saturation and contrast, then 15-bit colour
//!    (RGB555) with 4×4 ordered dithering;
//! 2. over-bright bloom around lights and highlights;
//! 3. a chunky upscale (nearest ×2, then soft to full size) like composite video;
//! 4. CRT finish at full size: chroma bleed, interlace scanlines, noise, vignette.
//!
//! Vertex snapping and surface grit come from the 3D renderer itself
//! ([`crate::gfx3d::Renderer::vertex_snap`] / `grit`).

use tiny_skia::Pixmap;

use crate::{canvas::radial_gradient, Canvas, H, W};

const BAYER4: [[f32; 4]; 4] = [[0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0]];

/// Grade, bloom and dither a small 3D render in place.
pub fn ps2_grade(p: &mut Pixmap) {
    let (w, h) = (p.width() as usize, p.height() as usize);
    // Bloom source: bright parts only, blurred.
    let mut glow = p.clone();
    for px in glow.data_mut().chunks_exact_mut(4) {
        let l = (0.299 * px[0] as f32 + 0.587 * px[1] as f32 + 0.114 * px[2] as f32) / 255.0;
        let k = ((l - 0.62) / 0.38).clamp(0.0, 1.0);
        for c in px.iter_mut().take(3) {
            *c = (*c as f32 * k) as u8;
        }
    }
    crate::canvas::blur_pixmap(&mut glow, 6.0);
    let g = glow.data().to_vec();
    let data = p.data_mut();
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            let mut rgb = [data[i] as f32 / 255.0, data[i + 1] as f32 / 255.0, data[i + 2] as f32 / 255.0];
            // bloom (screen-ish add)
            for (k, c) in rgb.iter_mut().enumerate() {
                *c += g[i + k] as f32 / 255.0 * 0.55;
            }
            // saturation +18%, contrast +8%, a slight warm lift in the blacks
            let l = 0.299 * rgb[0] + 0.587 * rgb[1] + 0.114 * rgb[2];
            for c in rgb.iter_mut() {
                *c = l + (*c - l) * 1.18;
                *c = (*c - 0.5) * 1.08 + 0.5 + 0.015;
            }
            // 15-bit colour with ordered dither
            let d = (BAYER4[y % 4][x % 4] / 16.0 - 0.5) / 31.0;
            for (k, c) in rgb.iter().enumerate() {
                let q = ((c + d).clamp(0.0, 1.0) * 31.0).round() / 31.0;
                data[i + k] = (q * 255.0) as u8;
            }
            data[i + 3] = 255;
        }
    }
}

/// Nearest-neighbour ×2 (the chunky console pixels before the TV smears them).
fn upscale2(p: &Pixmap) -> Pixmap {
    let (w, h) = (p.width(), p.height());
    let mut o = Pixmap::new(w * 2, h * 2).expect("upscale");
    let (src, dst) = (p.data(), o.data_mut());
    for y in 0..h as usize * 2 {
        for x in 0..w as usize * 2 {
            let s = ((y / 2) * w as usize + x / 2) * 4;
            let d = (y * w as usize * 2 + x) * 4;
            dst[d..d + 4].copy_from_slice(&src[s..s + 4]);
        }
    }
    o
}

/// Draw a graded low-res render full-frame, soft like composite video.
pub fn ps2_present(c: &mut Canvas, small: &Pixmap) {
    let big = upscale2(small);
    c.set_image_smoothing(true);
    c.draw_image(&big, 0.0, 0.0, W, H);
}

/// CRT / composite finish over the whole frame (call after overlays like the dialogue box).
pub fn ps2_crt(c: &mut Canvas, frame: u64) {
    let (w, h) = (c.pix.width() as usize, c.pix.height() as usize);
    let data = c.pix.data_mut();
    // Chroma bleed: red smeared right, blue left (composite video), per row.
    let shift = 3usize;
    let mut row = vec![0u8; w * 4];
    for y in 0..h {
        let r0 = y * w * 4;
        row.copy_from_slice(&data[r0..r0 + w * 4]);
        for x in 0..w {
            let i = r0 + x * 4;
            let xr = x.saturating_sub(shift);
            let xb = (x + shift).min(w - 1);
            data[i] = ((row[xr * 4] as u16 * 2 + row[x * 4] as u16) / 3) as u8;
            data[i + 2] = ((row[xb * 4 + 2] as u16 * 2 + row[x * 4 + 2] as u16) / 3) as u8;
        }
        // Interlace scanlines: every third output row (one source line = 3 rows) dimmed.
        if y % 3 == 2 {
            for x in 0..w {
                let i = r0 + x * 4;
                for k in 0..3 {
                    data[i + k] = (data[i + k] as f32 * 0.78) as u8;
                }
            }
        }
    }
    // Analogue noise.
    let mut seed = (frame as u32).wrapping_mul(2_654_435_761).wrapping_add(12345);
    for px in data.chunks_exact_mut(4) {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let n = ((seed & 0xff) as i16 - 128) / 22;
        for c in px.iter_mut().take(3) {
            *c = (*c as i16 + n).clamp(0, 255) as u8;
        }
    }
    c.set_fill_style(radial_gradient(W / 2.0, H / 2.0, H * 0.3, W / 2.0, H / 2.0, H * 0.75, &[(0.0, "rgba(0,0,0,0)"), (1.0, "rgba(0,0,0,0.5)")]));
    c.fill_rect(0.0, 0.0, W, H);
}
