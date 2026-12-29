//! Monument Champagne vector faceplate renderer built on tiny-skia and fontdue.

use std::f32::consts::PI;
use std::path::Path;

use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Mask, Paint, PathBuilder,
    Pixmap, PixmapPaint, RadialGradient, Rect, SpreadMode, Stroke, Transform,
};

use crate::bridge::{amp_to_db, PluginModel};
use crate::layout::{HeroKind, KnobStyle, LedColor, WidgetSpec};
use crate::text::{draw_text, measure_text, FontFace, TextAlign};

// Strictly Monument Champagne / Smoked Obsidian / Burnished Brass palette.
#[inline] fn obsidian_deep() -> Color { Color::from_rgba8(11, 9, 7, 255) }
#[inline] fn obsidian_bay() -> Color { Color::from_rgba8(16, 13, 10, 255) }
#[inline] fn obsidian_screen() -> Color { Color::from_rgba8(13, 11, 9, 255) }
#[inline] fn brass_hi() -> Color { Color::from_rgba8(238, 202, 128, 255) }
#[inline] fn brass_mid() -> Color { Color::from_rgba8(181, 145, 84, 255) }
#[inline] fn brass_wing() -> Color { Color::from_rgba8(150, 119, 70, 255) }
#[inline] fn amber_glow() -> Color { Color::from_rgba8(242, 202, 120, 255) }
#[inline] fn amber_dim() -> Color { Color::from_rgba8(186, 148, 84, 255) }
#[inline] fn emerald_on() -> Color { Color::from_rgba8(56, 198, 128, 255) }
#[inline] fn emerald_dark() -> Color { Color::from_rgba8(24, 48, 34, 255) }
#[inline] fn vermilion_on() -> Color { Color::from_rgba8(224, 82, 54, 255) }
#[inline] fn vermilion_dark() -> Color { Color::from_rgba8(64, 24, 18, 255) }
#[inline] fn ivory_text() -> Color { Color::from_rgba8(244, 230, 199, 255) }
#[inline] fn muted_light() -> Color { Color::from_rgba8(194, 174, 140, 255) }
#[inline] fn ink_dark() -> Color { Color::from_rgba8(32, 24, 16, 255) }
#[inline] fn ink_mid() -> Color { Color::from_rgba8(74, 58, 40, 255) }
#[inline] fn ink_subtle() -> Color { Color::from_rgba8(102, 82, 58, 255) }

#[inline]
fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba8(r, g, b, a)
}

#[inline]
fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t).round().clamp(0.0, 255.0) as u8
}

#[inline]
fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::from_rgba8(
        lerp_u8((a.red() * 255.0) as u8, (b.red() * 255.0) as u8, t),
        lerp_u8((a.green() * 255.0) as u8, (b.green() * 255.0) as u8, t),
        lerp_u8((a.blue() * 255.0) as u8, (b.blue() * 255.0) as u8, t),
        lerp_u8((a.alpha() * 255.0) as u8, (b.alpha() * 255.0) as u8, t),
    )
}

fn round_rect_path_corners(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r_tl: f32,
    r_tr: f32,
    r_br: f32,
    r_bl: f32,
) -> Option<tiny_skia::Path> {
    let max_r = (w * 0.5).min(h * 0.5).max(0.0);
    let tl = r_tl.min(max_r).max(0.0);
    let tr = r_tr.min(max_r).max(0.0);
    let br = r_br.min(max_r).max(0.0);
    let bl = r_bl.min(max_r).max(0.0);
    let k = 0.5522848_f32;
    let mut pb = PathBuilder::new();
    pb.move_to(x + tl, y);
    pb.line_to(x + w - tr, y);
    if tr > 0.0 {
        pb.cubic_to(x + w - tr + tr * k, y, x + w, y + tr - tr * k, x + w, y + tr);
    }
    pb.line_to(x + w, y + h - br);
    if br > 0.0 {
        pb.cubic_to(
            x + w,
            y + h - br + br * k,
            x + w - br + br * k,
            y + h,
            x + w - br,
            y + h,
        );
    }
    pb.line_to(x + bl, y + h);
    if bl > 0.0 {
        pb.cubic_to(x + bl - bl * k, y + h, x, y + h - bl + bl * k, x, y + h - bl);
    }
    pb.line_to(x, y + tl);
    if tl > 0.0 {
        pb.cubic_to(x, y + tl - tl * k, x + tl - tl * k, y, x + tl, y);
    }
    pb.close();
    pb.finish()
}

fn round_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<tiny_skia::Path> {
    round_rect_path_corners(x, y, w, h, r, r, r, r)
}

fn fill_rr(pixmap: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, color: Color) {
    if let Some(p) = round_rect_path(x, y, w, h, r) {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        pixmap.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
    }
}

fn stroke_rr(pixmap: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, width: f32, color: Color) {
    if let Some(p) = round_rect_path(x, y, w, h, r) {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        let stroke = Stroke { width, ..Stroke::default() };
        pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
    }
}

fn stroke_rr_corners(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r_top: f32,
    r_bot: f32,
    width: f32,
    color: Color,
) {
    if let Some(p) = round_rect_path_corners(x, y, w, h, r_top, r_top, r_bot, r_bot) {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        let stroke = Stroke { width, ..Stroke::default() };
        pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
    }
}

fn fill_vgrad_rr_corners(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r_top: f32,
    r_bot: f32,
    top: Color,
    mid: Color,
    bot: Color,
) {
    if let Some(p) = round_rect_path_corners(x, y, w, h, r_top, r_top, r_bot, r_bot) {
        let stops = vec![
            GradientStop::new(0.0, top),
            GradientStop::new(0.45, mid),
            GradientStop::new(1.0, bot),
        ];
        if let Some(shader) = LinearGradient::new(
            tiny_skia::Point::from_xy(x, y),
            tiny_skia::Point::from_xy(x, y + h),
            stops,
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let paint = Paint { shader, anti_alias: true, ..Paint::default() };
            pixmap.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }
}

fn fill_vgrad_rr(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    top: Color,
    mid: Color,
    bot: Color,
) {
    fill_vgrad_rr_corners(pixmap, x, y, w, h, r, r, top, mid, bot);
}

fn fill_hgrad_rr_corners(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r_tl: f32,
    r_tr: f32,
    r_br: f32,
    r_bl: f32,
    stops: Vec<GradientStop>,
) {
    if let Some(p) = round_rect_path_corners(x, y, w, h, r_tl, r_tr, r_br, r_bl) {
        if let Some(shader) = LinearGradient::new(
            tiny_skia::Point::from_xy(x, y),
            tiny_skia::Point::from_xy(x + w, y),
            stops,
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let paint = Paint { shader, anti_alias: true, ..Paint::default() };
            pixmap.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }
}

fn fill_circle(pixmap: &mut Pixmap, cx: f32, cy: f32, r: f32, color: Color) {
    if let Some(p) = PathBuilder::from_circle(cx, cy, r) {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        pixmap.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
    }
}

fn stroke_circle(pixmap: &mut Pixmap, cx: f32, cy: f32, r: f32, width: f32, color: Color) {
    if let Some(p) = PathBuilder::from_circle(cx, cy, r) {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        let stroke = Stroke { width, ..Stroke::default() };
        pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
    }
}

fn draw_line(pixmap: &mut Pixmap, x1: f32, y1: f32, x2: f32, y2: f32, width: f32, color: Color) {
    let mut pb = PathBuilder::new();
    pb.move_to(x1, y1);
    pb.line_to(x2, y2);
    if let Some(p) = pb.finish() {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        let stroke = Stroke { width, line_cap: LineCap::Round, ..Stroke::default() };
        pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
    }
}

fn draw_radial_glow(pixmap: &mut Pixmap, cx: f32, cy: f32, r: f32, center: Color, edge: Color) {
    if r <= 0.1 {
        return;
    }
    if let Some(p) = PathBuilder::from_circle(cx, cy, r) {
        let stops = vec![GradientStop::new(0.0, center), GradientStop::new(1.0, edge)];
        if let Some(shader) = RadialGradient::new(
            tiny_skia::Point::from_xy(cx, cy),
            0.0,
            tiny_skia::Point::from_xy(cx, cy),
            r,
            stops,
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let paint = Paint { shader, anti_alias: true, ..Paint::default() };
            pixmap.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }
}

fn draw_arc(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    r: f32,
    a0: f32,
    a1: f32,
    width: f32,
    color: Color,
    cap: LineCap,
) {
    let span = a1 - a0;
    if span.abs() < 0.005 || r <= 0.5 {
        return;
    }
    let steps = ((span.abs() * r) * 0.45).ceil().max(12.0) as usize;
    let mut pb = PathBuilder::new();
    for i in 0..=steps {
        let a = a0 + span * (i as f32 / steps as f32);
        let x = cx + a.cos() * r;
        let y = cy + a.sin() * r;
        if i == 0 {
            pb.move_to(x, y);
        } else {
            pb.line_to(x, y);
        }
    }
    if let Some(p) = pb.finish() {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        let stroke = Stroke { width, line_cap: cap, line_join: LineJoin::Round, ..Stroke::default() };
        pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
    }
}

fn hexagon_path(cx: f32, cy: f32, r: f32, rot_offset: f32) -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    for i in 0..6 {
        let a = rot_offset + (i as f32) * (PI / 3.0);
        let x = cx + a.cos() * r;
        let y = cy + a.sin() * r;
        if i == 0 {
            pb.move_to(x, y);
        } else {
            pb.line_to(x, y);
        }
    }
    pb.close();
    pb.finish()
}

pub fn render_to_png(model: &dyn PluginModel, scale: f32, out_path: &Path) -> Result<(), String> {
    let spec = model.spec();
    let pw = ((spec.width as f32) * scale).round().max(1.0) as u32;
    let ph = ((spec.height as f32) * scale).round().max(1.0) as u32;
    let mut pixmap = Pixmap::new(pw, ph).ok_or_else(|| "failed allocating pixmap".to_string())?;
    render_plugin(model, &mut pixmap, scale);
    if let Some(parent) = out_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    pixmap.save_png(out_path).map_err(|e| e.to_string())
}

pub fn render_plugin(model: &dyn PluginModel, pixmap: &mut Pixmap, scale: f32) {
    let spec = model.spec();
    let w = spec.width as f32;
    let h = spec.height as f32;
    let is_feel = model.display_mode_feel();
    pixmap.fill(obsidian_deep());
    draw_scene(model, pixmap, scale, w, h, is_feel);
}

// =========================================================================
// Exact SongPilot Winged-Note Emblem (ported verbatim from
// design/faceplates/passive-aggressive-v2.html lines 2085-2096)
// viewBox="8 18 84 60"
// =========================================================================

fn sp_logo_clip_r() -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(49.0, 20.0);
    pb.line_to(80.0, 20.0);
    pb.line_to(80.0, 63.0);
    pb.line_to(49.0, 63.0);
    pb.close();
    pb.finish()
}

fn sp_logo_clip_s() -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(35.0, 45.0);
    pb.line_to(53.0, 45.0);
    pb.line_to(53.0, 75.0);
    pb.line_to(35.0, 75.0);
    pb.close();
    pb.finish()
}

fn sp_logo_path_1() -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(63.15625, 50.492188);
    pb.cubic_to(61.394531, 51.3125, 59.289062, 52.25, 56.792969, 53.328125);
    pb.cubic_to(55.3125, 53.96875, 54.285156, 55.566406, 53.628906, 57.003906);
    pb.cubic_to(53.226562, 57.878906, 52.914062, 58.785156, 52.683594, 59.722656);
    pb.cubic_to(53.734375, 58.472656, 55.808594, 57.4375, 58.238281, 56.359375);
    pb.cubic_to(60.667969, 55.28125, 63.457031, 54.160156, 65.9375, 52.742188);
    pb.cubic_to(67.753906, 51.703125, 69.03125, 50.5, 69.855469, 49.308594);
    pb.cubic_to(70.679688, 48.121094, 71.054688, 46.941406, 71.070312, 45.949219);
    pb.cubic_to(70.785156, 46.433594, 69.710938, 47.199219, 67.460938, 48.386719);
    pb.cubic_to(66.335938, 48.976562, 64.914062, 49.675781, 63.15625, 50.492188);
    pb.close();
    pb.finish()
}

fn sp_logo_path_2() -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(69.609375, 41.582031);
    pb.cubic_to(68.398438, 42.226562, 66.953125, 42.945312, 65.222656, 43.773438);
    pb.cubic_to(65.023438, 43.867188, 64.820312, 43.964844, 64.613281, 44.0625);
    pb.cubic_to(62.582031, 45.03125, 60.1875, 46.148438, 57.363281, 47.453125);
    pb.cubic_to(55.898438, 48.128906, 54.945312, 49.605469, 54.359375, 50.9375);
    pb.cubic_to(53.996094, 51.769531, 53.722656, 52.632812, 53.542969, 53.523438);
    pb.cubic_to(53.972656, 53.128906, 55.15625, 52.417969, 55.789062, 52.078125);
    pb.cubic_to(57.253906, 51.285156, 58.789062, 50.601562, 60.304688, 49.917969);
    pb.cubic_to(61.546875, 49.355469, 62.761719, 48.816406, 63.941406, 48.277344);
    pb.cubic_to(65.828125, 47.410156, 67.597656, 46.554688, 69.273438, 45.605469);
    pb.cubic_to(69.601562, 45.421875, 69.921875, 45.234375, 70.230469, 45.042969);
    pb.cubic_to(71.875, 44.023438, 72.988281, 42.761719, 73.714844, 41.511719);
    pb.cubic_to(74.5, 40.167969, 74.832031, 38.835938, 74.851562, 37.804688);
    pb.cubic_to(74.226562, 38.761719, 72.941406, 39.75, 70.554688, 41.070312);
    pb.cubic_to(70.257812, 41.234375, 69.941406, 41.40625, 69.609375, 41.582031);
    pb.close();
    pb.finish()
}

fn sp_logo_path_3() -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(66.558594, 37.410156);
    pb.cubic_to(64.15625, 38.578125, 61.308594, 39.9375, 57.929688, 41.578125);
    pb.cubic_to(54.929688, 43.03125, 54.40625, 47.324219, 54.40625, 47.324219);
    pb.cubic_to(54.835938, 47.042969, 56.613281, 46.117188, 57.144531, 45.871094);
    pb.cubic_to(60.832031, 44.167969, 63.859375, 42.816406, 66.523438, 41.5625);
    pb.cubic_to(69.183594, 40.308594, 71.484375, 39.148438, 73.71875, 37.835938);
    pb.cubic_to(75.613281, 36.714844, 76.828125, 35.207031, 77.578125, 33.714844);
    pb.cubic_to(78.328125, 32.21875, 78.609375, 30.734375, 78.632812, 29.664062);
    pb.cubic_to(77.53125, 31.292969, 75.738281, 32.632812, 72.527344, 34.386719);
    pb.cubic_to(70.921875, 35.261719, 68.960938, 36.242188, 66.558594, 37.410156);
    pb.close();
    pb.finish()
}

fn sp_logo_path_4() -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(78.957031, 20.570312);
    pb.cubic_to(79.410156, 22.851562, 74.839844, 26.808594, 56.085938, 36.40625);
    pb.cubic_to(50.335938, 39.347656, 49.3125, 42.082031, 49.378906, 47.167969);
    pb.cubic_to(49.4375, 51.464844, 50.015625, 60.851562, 50.125, 62.449219);
    pb.cubic_to(51.460938, 60.792969, 52.335938, 50.984375, 52.703125, 47.769531);
    pb.cubic_to(53.070312, 44.558594, 53.144531, 42.210938, 57.296875, 40.191406);
    pb.cubic_to(68.90625, 34.550781, 74.105469, 31.703125, 75.992188, 30.257812);
    pb.cubic_to(81.710938, 25.871094, 78.957031, 20.570312, 78.957031, 20.570312);
    pb.close();
    pb.finish()
}

fn sp_logo_path_5() -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(35.996094, 52.191406);
    pb.cubic_to(37.863281, 52.726562, 40.085938, 53.324219, 42.71875, 54.0);
    pb.cubic_to(44.28125, 54.402344, 45.546875, 55.820312, 46.421875, 57.140625);
    pb.cubic_to(46.953125, 57.941406, 47.402344, 58.789062, 47.777344, 59.675781);
    pb.cubic_to(46.542969, 58.605469, 44.332031, 57.90625, 41.765625, 57.21875);
    pb.cubic_to(39.195312, 56.53125, 36.269531, 55.863281, 33.597656, 54.847656);
    pb.cubic_to(31.640625, 54.105469, 30.191406, 53.117188, 29.191406, 52.066406);
    pb.cubic_to(28.191406, 51.019531, 27.636719, 49.914062, 27.46875, 48.9375);
    pb.cubic_to(27.824219, 49.371094, 29.007812, 49.960938, 31.414062, 50.78125);
    pb.cubic_to(32.617188, 51.191406, 34.128906, 51.65625, 35.996094, 52.191406);
    pb.close();
    pb.finish()
}

fn sp_logo_path_6() -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(28.230469, 44.398438);
    pb.cubic_to(29.527344, 44.84375, 31.066406, 45.328125, 32.902344, 45.875);
    pb.cubic_to(33.117188, 45.9375, 33.332031, 46.003906, 33.550781, 46.070312);
    pb.cubic_to(35.707031, 46.707031, 38.246094, 47.441406, 41.242188, 48.285156);
    pb.cubic_to(42.792969, 48.722656, 43.964844, 50.035156, 44.75, 51.261719);
    pb.cubic_to(45.242188, 52.027344, 45.644531, 52.835938, 45.960938, 53.6875);
    pb.cubic_to(45.476562, 53.363281, 44.195312, 52.847656, 43.519531, 52.609375);
    pb.cubic_to(41.949219, 52.054688, 40.324219, 51.617188, 38.722656, 51.179688);
    pb.cubic_to(37.40625, 50.820312, 36.121094, 50.476562, 34.871094, 50.125);
    pb.cubic_to(32.875, 49.5625, 30.992188, 48.992188, 29.1875, 48.320312);
    pb.cubic_to(28.835938, 48.1875, 28.492188, 48.050781, 28.152344, 47.910156);
    pb.cubic_to(26.371094, 47.160156, 25.074219, 46.085938, 24.164062, 44.964844);
    pb.cubic_to(23.179688, 43.757812, 22.644531, 42.496094, 22.464844, 41.484375);
    pb.cubic_to(23.230469, 42.328125, 24.65625, 43.105469, 27.214844, 44.035156);
    pb.cubic_to(27.535156, 44.15625, 27.875, 44.273438, 28.230469, 44.398438);
    pb.close();
    pb.finish()
}

fn sp_logo_path_7() -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(30.59375, 39.800781);
    pb.cubic_to(33.148438, 40.578125, 36.171875, 41.480469, 39.765625, 42.570312);
    pb.cubic_to(42.957031, 43.539062, 44.140625, 47.699219, 44.140625, 47.699219);
    pb.cubic_to(43.675781, 47.488281, 41.773438, 46.851562, 41.210938, 46.691406);
    pb.cubic_to(37.304688, 45.582031, 34.101562, 44.71875, 31.277344, 43.894531);
    pb.cubic_to(28.449219, 43.070312, 26.0, 42.285156, 23.589844, 41.335938);
    pb.cubic_to(21.542969, 40.523438, 20.105469, 39.226562, 19.132812, 37.863281);
    pb.cubic_to(18.160156, 36.503906, 17.652344, 35.082031, 17.460938, 34.027344);
    pb.cubic_to(18.800781, 35.46875, 20.78125, 36.511719, 24.226562, 37.742188);
    pb.cubic_to(25.949219, 38.355469, 28.039062, 39.019531, 30.59375, 39.800781);
    pb.close();
    pb.finish()
}

fn sp_logo_path_8() -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(15.722656, 25.097656);
    pb.cubic_to(15.632812, 27.417969, 20.761719, 30.617188, 40.785156, 37.175781);
    pb.cubic_to(46.917969, 39.183594, 48.355469, 41.726562, 49.082031, 46.761719);
    pb.cubic_to(49.695312, 51.011719, 50.585938, 60.375, 50.726562, 61.96875);
    pb.cubic_to(49.152344, 60.542969, 46.757812, 50.992188, 45.894531, 47.875);
    pb.cubic_to(45.03125, 44.757812, 44.589844, 42.449219, 40.175781, 41.101562);
    pb.cubic_to(27.828125, 37.339844, 22.25, 35.339844, 20.160156, 34.203125);
    pb.cubic_to(13.828125, 30.761719, 15.722656, 25.097656, 15.722656, 25.097656);
    pb.close();
    pb.finish()
}

fn sp_logo_path_9() -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(50.878906, 67.566406);
    pb.cubic_to(50.675781, 70.089844, 48.648438, 72.652344, 45.589844, 73.902344);
    pb.cubic_to(41.636719, 75.515625, 37.457031, 74.324219, 36.253906, 71.242188);
    pb.cubic_to(35.050781, 68.160156, 37.28125, 64.351562, 41.234375, 62.738281);
    pb.cubic_to(43.660156, 61.746094, 47.148438, 61.890625, 49.003906, 62.800781);
    pb.line_to(51.617188, 29.644531);
    pb.line_to(53.757812, 29.808594);
    pb.close();
    pb.finish()
}

fn draw_sp_logo_mark(pixmap: &mut Pixmap, cx: f32, cy: f32, scale: f32, shadow: Option<(f32, Color)>) {
    let pw = pixmap.width();
    let ph = pixmap.height();
    let xform = Transform::from_scale(scale, scale).post_translate(cx - 48.0 * scale, cy - 47.5 * scale);

    let unclipped = [
        sp_logo_path_1(),
        sp_logo_path_2(),
        sp_logo_path_3(),
        sp_logo_path_5(),
        sp_logo_path_6(),
        sp_logo_path_7(),
        sp_logo_path_8(),
    ];
    let p4 = sp_logo_path_4();
    let p9 = sp_logo_path_9();

    let mut mask_r = Mask::new(pw, ph);
    if let (Some(m), Some(cp)) = (mask_r.as_mut(), sp_logo_clip_r()) {
        m.fill_path(&cp, FillRule::Winding, true, xform);
    }
    let mut mask_s = Mask::new(pw, ph);
    if let (Some(m), Some(cp)) = (mask_s.as_mut(), sp_logo_clip_s()) {
        m.fill_path(&cp, FillRule::Winding, true, xform);
    }

    if let Some((dy, scol)) = shadow {
        let sxform = xform.post_translate(0.0, dy);
        let mut smask_r = Mask::new(pw, ph);
        if let (Some(m), Some(cp)) = (smask_r.as_mut(), sp_logo_clip_r()) {
            m.fill_path(&cp, FillRule::Winding, true, sxform);
        }
        let mut smask_s = Mask::new(pw, ph);
        if let (Some(m), Some(cp)) = (smask_s.as_mut(), sp_logo_clip_s()) {
            m.fill_path(&cp, FillRule::Winding, true, sxform);
        }
        let mut sp = Paint::default();
        sp.set_color(scol);
        sp.anti_alias = true;
        for path in unclipped.iter().flatten() {
            pixmap.fill_path(path, &sp, FillRule::Winding, sxform, None);
        }
        if let Some(ref path) = p4 {
            pixmap.fill_path(path, &sp, FillRule::Winding, sxform, smask_r.as_ref());
        }
        if let Some(ref path) = p9 {
            pixmap.fill_path(path, &sp, FillRule::Winding, sxform, smask_s.as_ref());
        }
    }

    // Metallic gold vertical gradient (#fff2c6 -> #e8be6a -> #b88936)
    let y_top = cy + (20.5 - 47.5) * scale;
    let y_bot = cy + (74.5 - 47.5) * scale;
    let stops = vec![
        GradientStop::new(0.0, rgba(255, 242, 198, 255)),
        GradientStop::new(0.48, rgba(232, 190, 106, 255)),
        GradientStop::new(1.0, rgba(184, 137, 54, 255)),
    ];
    let mut paint = Paint::default();
    paint.anti_alias = true;
    if let Some(shader) = LinearGradient::new(
        tiny_skia::Point::from_xy(cx, y_top),
        tiny_skia::Point::from_xy(cx, y_bot),
        stops,
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        paint.shader = shader;
    } else {
        paint.set_color(brass_hi());
    }

    for path in unclipped.iter().flatten() {
        pixmap.fill_path(path, &paint, FillRule::Winding, xform, None);
    }
    if let Some(ref path) = p4 {
        pixmap.fill_path(path, &paint, FillRule::Winding, xform, mask_r.as_ref());
    }
    if let Some(ref path) = p9 {
        pixmap.fill_path(path, &paint, FillRule::Winding, xform, mask_s.as_ref());
    }
}

fn draw_sp_logo_mini(pixmap: &mut Pixmap, cx: f32, cy: f32, target_w: f32) {
    let side = (target_w * 1.45).ceil().max(12.0) as u32;
    let Some(mut local) = Pixmap::new(side, side) else {
        return;
    };
    let mc = side as f32 * 0.5;
    let scale = target_w / 66.0;
    draw_sp_logo_mark(&mut local, mc, mc, scale, None);
    pixmap.draw_pixmap(
        (cx - mc).round() as i32,
        (cy - mc).round() as i32,
        local.as_ref(),
        &PixmapPaint::default(),
        Transform::identity(),
        None,
    );
}

fn sample_brass_conic(angle_rad: f32) -> Color {
    // Matches CSS conic-gradient(from 315deg, #f7e4b2 0deg, #b89146 82deg,
    //   #624618 168deg, #d7b266 250deg, #f7e4b2 360deg)
    let mut deg = angle_rad.to_degrees() + 90.0 - 315.0;
    deg = deg.rem_euclid(360.0);
    let c0 = rgba(247, 228, 178, 255);
    let c1 = rgba(184, 145, 70, 255);
    let c2 = rgba(98, 70, 24, 255);
    let c3 = rgba(215, 178, 102, 255);
    if deg < 82.0 {
        lerp_color(c0, c1, deg / 82.0)
    } else if deg < 168.0 {
        lerp_color(c1, c2, (deg - 82.0) / 86.0)
    } else if deg < 250.0 {
        lerp_color(c2, c3, (deg - 168.0) / 82.0)
    } else {
        lerp_color(c3, c0, (deg - 250.0) / 110.0)
    }
}

fn draw_medallion(pixmap: &mut Pixmap, cx: f32, cy: f32, r: f32) {
    let side = (r * 2.6).ceil().max(16.0) as u32;
    let Some(mut local) = Pixmap::new(side, side) else {
        return;
    };
    let mc = side as f32 * 0.5;

    // 1. Deep contact shadow + recessed outer groove + faint brass halo
    fill_circle(&mut local, mc, mc + r * 0.09, r * 1.12, rgba(0, 0, 0, 155));
    stroke_circle(&mut local, mc, mc, r * 1.07, (r * 0.032).max(0.8), rgba(196, 158, 88, 92));
    fill_circle(&mut local, mc, mc, r * 1.045, rgba(11, 8, 7, 255));

    // 2. Sculpted turned-brass conic bezel (72 smooth wedges)
    let segs = 72;
    let r_out = r;
    let r_in = r * 0.855;
    for i in 0..segs {
        let a0 = (i as f32 / segs as f32) * 2.0 * PI - 0.015;
        let a1 = ((i + 1) as f32 / segs as f32) * 2.0 * PI + 0.015;
        let mid = 0.5 * (a0 + a1);
        let col = sample_brass_conic(mid);
        let mut pb = PathBuilder::new();
        pb.move_to(mc + a0.cos() * r_in, mc + a0.sin() * r_in);
        pb.line_to(mc + a0.cos() * r_out, mc + a0.sin() * r_out);
        pb.line_to(mc + a1.cos() * r_out, mc + a1.sin() * r_out);
        pb.line_to(mc + a1.cos() * r_in, mc + a1.sin() * r_in);
        pb.close();
        if let Some(p) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color(col);
            paint.anti_alias = true;
            local.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }
    stroke_circle(&mut local, mc, mc, r_out, (r * 0.025).max(0.7), rgba(43, 31, 14, 210));
    stroke_circle(&mut local, mc, mc, r_out * 0.96, (r * 0.02).max(0.5), rgba(255, 248, 224, 90));
    stroke_circle(&mut local, mc, mc, r_in, (r * 0.025).max(0.7), rgba(14, 10, 7, 240));

    // 3. Smoked-obsidian enamel inner face + warm ambient tungsten halo
    if let Some(p) = PathBuilder::from_circle(mc, mc, r_in) {
        let stops = vec![
            GradientStop::new(0.0, rgba(31, 25, 20, 255)),
            GradientStop::new(0.68, rgba(16, 12, 9, 255)),
            GradientStop::new(1.0, rgba(8, 7, 5, 255)),
        ];
        if let Some(shader) = RadialGradient::new(
            tiny_skia::Point::from_xy(mc, mc - r * 0.05),
            0.0,
            tiny_skia::Point::from_xy(mc, mc),
            r_in,
            stops,
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let paint = Paint { shader, anti_alias: true, ..Paint::default() };
            local.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }
    draw_radial_glow(&mut local, mc, mc + r * 0.02, r * 0.72, rgba(238, 152, 68, 86), rgba(196, 86, 36, 0));

    // 4. 24-tick watchmaker chapter ring inside the dark enamel rim
    stroke_circle(&mut local, mc, mc, r * 0.835, (r * 0.018).max(0.5), rgba(235, 206, 138, 86));
    stroke_circle(&mut local, mc, mc, r * 0.725, (r * 0.014).max(0.4), rgba(218, 184, 118, 48));
    for i in 0..24 {
        let a = (i as f32) * (2.0 * PI / 24.0) - PI * 0.5;
        let major = i % 6 == 0;
        let r0 = r * if major { 0.73 } else { 0.77 };
        let r1 = r * if major { 0.832 } else { 0.824 };
        let col = if major { rgba(237, 208, 138, 225) } else { rgba(200, 165, 92, 138) };
        let tw = (r * if major { 0.028 } else { 0.015 }).max(0.55);
        draw_line(
            &mut local,
            mc + a.cos() * r0,
            mc + a.sin() * r0,
            mc + a.cos() * r1,
            mc + a.sin() * r1,
            tw,
            col,
        );
    }

    // 5. Exact 9-path SongPilot winged-note mark with vertical metallic gold gradient
    let logo_scale = (r * 1.32) / 84.0;
    draw_sp_logo_mark(&mut local, mc, mc, logo_scale, Some((r * 0.035, rgba(0, 0, 0, 168))));

    // 6. Domed sapphire-glass crescent catchlight masked strictly inside the inner bezel
    if let Some(mut glass_mask) = Mask::new(side, side) {
        if let Some(disc) = PathBuilder::from_circle(mc, mc, r_in) {
            glass_mask.fill_path(&disc, FillRule::Winding, true, Transform::identity());
            // Diagonal crystal sheen (142 deg)
            let mut sheen_paint = Paint::default();
            sheen_paint.anti_alias = true;
            if let Some(shader) = LinearGradient::new(
                tiny_skia::Point::from_xy(mc - r * 0.7, mc - r * 0.7),
                tiny_skia::Point::from_xy(mc + r * 0.4, mc + r * 0.5),
                vec![
                    GradientStop::new(0.0, rgba(255, 248, 228, 34)),
                    GradientStop::new(0.44, rgba(255, 248, 228, 0)),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                sheen_paint.shader = shader;
                local.fill_path(&disc, &sheen_paint, FillRule::Winding, Transform::identity(), Some(&glass_mask));
            }
            // Upper-left domed crescent specular ellipse
            if let Some(rect) = Rect::from_ltrb(mc - r * 0.62, mc - r * 0.76, mc + r * 0.34, mc - r * 0.14) {
                if let Some(oval) = PathBuilder::from_oval(rect) {
                    let rot = Transform::from_rotate_at(-16.0, mc - r * 0.14, mc - r * 0.45);
                    if let Some(shader) = RadialGradient::new(
                        tiny_skia::Point::from_xy(mc - r * 0.22, mc - r * 0.54),
                        0.0,
                        tiny_skia::Point::from_xy(mc - r * 0.18, mc - r * 0.48),
                        r * 0.54,
                        vec![
                            GradientStop::new(0.0, rgba(255, 250, 236, 58)),
                            GradientStop::new(0.55, rgba(255, 248, 228, 16)),
                            GradientStop::new(1.0, rgba(255, 248, 228, 0)),
                        ],
                        SpreadMode::Pad,
                        rot,
                    ) {
                        let gp = Paint { shader, anti_alias: true, ..Paint::default() };
                        local.fill_path(&oval, &gp, FillRule::Winding, rot, Some(&glass_mask));
                    }
                }
            }
        }
    }

    pixmap.draw_pixmap(
        (cx - mc).round() as i32,
        (cy - mc).round() as i32,
        local.as_ref(),
        &PixmapPaint::default(),
        Transform::identity(),
        None,
    );
}

// =========================================================================
// Main Scene: Monument Champagne Plate + Satin Rack Ears + Smoked Obsidian Bays
// =========================================================================

fn draw_scene(model: &dyn PluginModel, pixmap: &mut Pixmap, s: f32, w: f32, h: f32, is_feel: bool) {
    let spec = model.spec();
    let px = |v: f32| v * s;

    // Outer casing border (#5f5445)
    fill_rr(pixmap, 0.0, 0.0, px(w), px(h), px(9.0), rgba(95, 84, 69, 255));

    // Left & right brushed satin-champagne rack ears
    let ear = 23.0;
    fill_hgrad_rr_corners(
        pixmap,
        px(1.5),
        px(1.5),
        px(ear - 1.5),
        px(h - 3.0),
        px(8.0),
        0.0,
        0.0,
        px(8.0),
        vec![
            GradientStop::new(0.0, rgba(168, 155, 134, 255)),
            GradientStop::new(0.42, rgba(207, 196, 176, 255)),
            GradientStop::new(0.65, rgba(224, 215, 197, 255)),
            GradientStop::new(1.0, rgba(181, 168, 146, 255)),
        ],
    );
    fill_hgrad_rr_corners(
        pixmap,
        px(w - ear),
        px(1.5),
        px(ear - 1.5),
        px(h - 3.0),
        0.0,
        px(8.0),
        px(8.0),
        0.0,
        vec![
            GradientStop::new(0.0, rgba(181, 168, 146, 255)),
            GradientStop::new(0.35, rgba(224, 215, 197, 255)),
            GradientStop::new(0.58, rgba(207, 196, 176, 255)),
            GradientStop::new(1.0, rgba(168, 155, 134, 255)),
        ],
    );

    // Main brushed Monument Champagne faceplate
    let fx = ear;
    let fy = 1.5;
    let fw = w - ear * 2.0;
    let fh = h - 3.0;
    fill_vgrad_rr_corners(
        pixmap,
        px(fx),
        px(fy),
        px(fw),
        px(fh),
        0.0,
        0.0,
        rgba(237, 230, 215, 255),
        rgba(221, 212, 193, 255),
        rgba(199, 187, 164, 255),
    );

    // Subtle horizontal brushed-aluminum micro-grain across entire plate & ears
    let grain_step = (2.0 * s).max(1.0) as i32;
    let y0 = px(fy + 3.0) as i32;
    let y1 = px(fy + fh - 3.0) as i32;
    let mut gy = y0;
    while gy < y1 {
        let hash = ((gy as u32).wrapping_mul(2654435761)) & 15;
        let col = if hash < 8 {
            rgba(255, 252, 244, 14)
        } else {
            rgba(88, 72, 52, 10)
        };
        draw_line(pixmap, px(2.0), gy as f32, px(w - 2.0), gy as f32, 1.0, col);
        gy += grain_step;
    }

    // Rack ear inner bevel seams
    draw_line(pixmap, px(ear), px(1.5), px(ear), px(h - 1.5), px(1.0), rgba(125, 112, 94, 235));
    draw_line(pixmap, px(ear - 1.0), px(1.5), px(ear - 1.0), px(h - 1.5), px(0.9), rgba(255, 252, 244, 145));
    draw_line(pixmap, px(w - ear), px(1.5), px(w - ear), px(h - 1.5), px(1.0), rgba(125, 112, 94, 235));
    draw_line(pixmap, px(w - ear + 1.0), px(1.5), px(w - ear + 1.0), px(h - 1.5), px(0.9), rgba(255, 252, 244, 145));

    // Top studio sheen + bottom bevel line on main plate
    draw_line(pixmap, px(fx + 1.0), px(fy + 1.2), px(fx + fw - 1.0), px(fy + 1.2), px(1.5), rgba(255, 252, 246, 185));
    draw_line(pixmap, px(fx + 1.0), px(fy + fh - 1.2), px(fx + fw - 1.0), px(fy + fh - 1.2), px(1.4), rgba(102, 88, 69, 130));

    // Rack ear mounting slots + machined hex socket screws
    for &ex in &[12.0, w - 12.0] {
        for &sy in &[32.0, h - 32.0] {
            draw_rack_slot(pixmap, px(ex), px(sy), px(10.0), px(22.0));
        }
        for &hy in &[68.0, h - 68.0] {
            draw_hex_screw(pixmap, px(ex), px(hy), px(5.6));
        }
    }

    // Four subtle brass corner plate rivets
    for &(rx, ry) in &[
        (fx + 6.0, fy + 6.0),
        (fx + fw - 6.0, fy + 6.0),
        (fx + 6.0, fy + fh - 34.0),
        (fx + fw - 6.0, fy + fh - 34.0),
    ] {
        draw_plate_rivet(pixmap, px(rx), px(ry), px(3.0));
    }

    // Outer casing crisp highlight stroke
    stroke_rr(pixmap, px(0.75), px(0.75), px(w - 1.5), px(h - 1.5), px(8.8), px(1.2), rgba(74, 62, 48, 220));

    // Top smoked-obsidian header bar
    let hx = 34.0;
    let hy = 12.0;
    let hw = w - 68.0;
    let hh = 48.0;
    fill_rr(pixmap, px(hx), px(hy + 1.5), px(hw), px(hh), px(5.0), rgba(38, 28, 16, 85));
    fill_vgrad_rr(
        pixmap,
        px(hx),
        px(hy),
        px(hw),
        px(hh),
        px(5.0),
        rgba(42, 35, 28, 255),
        rgba(24, 20, 16, 255),
        rgba(14, 12, 10, 255),
    );
    stroke_rr(pixmap, px(hx), px(hy), px(hw), px(hh), px(5.0), px(1.4), brass_mid());
    stroke_rr(pixmap, px(hx + 2.0), px(hy + 2.0), px(hw - 4.0), px(hh - 4.0), px(3.5), px(0.8), rgba(218, 184, 118, 42));

    // Header wordmark & subtitle
    draw_text(
        pixmap,
        FontFace::SansBold,
        px(17.5),
        px(hx + 20.0),
        px(hy + 18.0),
        TextAlign::Left,
        ivory_text(),
        px(2.4),
        &spec.name.to_uppercase(),
    );
    let sub = if is_feel { spec.subtitle_feel } else { spec.subtitle_specs };
    draw_text(
        pixmap,
        FontFace::SansRegular,
        px(9.6),
        px(hx + 20.0),
        px(hy + 35.0),
        TextAlign::Left,
        rgba(218, 200, 166, 195),
        px(0.6),
        sub,
    );

    // Header right: inline mini gold winged-note mark + SONGPILOT AUDIO + model code badge
    let badge_w = 64.0;
    let badge_x = hx + hw - 18.0 - badge_w;
    fill_rr(pixmap, px(badge_x), px(hy + 13.0), px(badge_w), px(22.0), px(3.0), rgba(10, 8, 6, 255));
    stroke_rr(pixmap, px(badge_x), px(hy + 13.0), px(badge_w), px(22.0), px(3.0), px(1.0), brass_mid());
    draw_text(
        pixmap,
        FontFace::MonoBold,
        px(11.0),
        px(badge_x + badge_w * 0.5),
        px(hy + 24.0),
        TextAlign::Center,
        brass_hi(),
        px(1.2),
        spec.code,
    );
    let maker_lbl = "SONGPILOT AUDIO";
    let maker_track = 1.6;
    let maker_x = badge_x - 14.0;
    let maker_w = measure_text(FontFace::MonoBold, px(8.8), px(maker_track), maker_lbl) / s;
    draw_text(
        pixmap,
        FontFace::MonoBold,
        px(8.8),
        px(maker_x),
        px(hy + 24.0),
        TextAlign::Right,
        rgba(226, 194, 126, 215),
        px(maker_track),
        maker_lbl,
    );
    draw_sp_logo_mini(pixmap, px(maker_x - maker_w - 17.0), px(hy + 24.0), px(22.0));

    // Sculpted smoked-obsidian recessed bay towers
    let center_idx = spec.sections.len() / 2;
    for (sec_idx, sec) in spec.sections.iter().enumerate() {
        let is_center = sec_idx == center_idx;
        let r_top = if is_center { 15.0 } else { 13.0 };
        let r_bot = 8.0;

        // Subtle outer cast shadow on champagne plate
        fill_vgrad_rr_corners(
            pixmap,
            px(sec.x),
            px(sec.y + 1.8),
            px(sec.w),
            px(sec.h),
            px(r_top),
            px(r_bot),
            rgba(48, 36, 20, 72),
            rgba(48, 36, 20, 56),
            rgba(255, 252, 244, 110),
        );

        // Obsidian tower body
        let (top_c, mid_c, bot_c, border_c, border_w) = if is_center {
            (
                rgba(48, 41, 34, 255),
                rgba(30, 25, 20, 255),
                rgba(18, 15, 12, 255),
                brass_mid(),
                1.8,
            )
        } else {
            (
                rgba(36, 32, 28, 255),
                rgba(22, 19, 16, 255),
                rgba(14, 12, 10, 255),
                brass_wing(),
                1.4,
            )
        };
        fill_vgrad_rr_corners(pixmap, px(sec.x), px(sec.y), px(sec.w), px(sec.h), px(r_top), px(r_bot), top_c, mid_c, bot_c);

        // Subtle warm top rim ambient glow inside bay
        draw_radial_glow(
            pixmap,
            px(sec.x + sec.w * 0.5),
            px(sec.y + 12.0),
            px(sec.w * 0.52),
            rgba(224, 186, 114, if is_center { 30 } else { 20 }),
            rgba(0, 0, 0, 0),
        );

        // Brass perimeter & delicate inner hairline
        stroke_rr_corners(pixmap, px(sec.x), px(sec.y), px(sec.w), px(sec.h), px(r_top), px(r_bot), px(border_w), border_c);
        stroke_rr_corners(
            pixmap,
            px(sec.x + 3.0),
            px(sec.y + 3.0),
            px(sec.w - 6.0),
            px(sec.h - 6.0),
            px((r_top - 3.0).max(2.0)),
            px((r_bot - 3.0).max(2.0)),
            px(0.8),
            rgba(218, 184, 118, if is_center { 46 } else { 32 }),
        );

        // Subtle vertical brass pillar inlays flanking center citadel
        if is_center {
            let py0 = px(sec.y + 24.0);
            let py1 = px(sec.y + sec.h - 14.0);
            draw_line(pixmap, px(sec.x + 5.5), py0, px(sec.x + 5.5), py1, px(1.1), rgba(218, 184, 118, 72));
            draw_line(pixmap, px(sec.x + sec.w - 5.5), py0, px(sec.x + sec.w - 5.5), py1, px(1.1), rgba(218, 184, 118, 72));
        }

        let t = if is_feel { sec.title_feel } else { sec.title_specs };
        if !t.is_empty() {
            let track = 1.4;
            let tw = (measure_text(FontFace::MonoBold, px(8.8), px(track), t) / s).min(sec.w - 36.0);
            let cy_hdr = sec.y + 13.5;
            let rule_l_end = sec.x + sec.w * 0.5 - tw * 0.5 - 8.0;
            let rule_r_start = sec.x + sec.w * 0.5 + tw * 0.5 + 8.0;
            if rule_l_end > sec.x + 14.0 {
                draw_line(pixmap, px(sec.x + 14.0), px(cy_hdr), px(rule_l_end), px(cy_hdr), px(0.8), rgba(218, 184, 118, 92));
            }
            if sec.x + sec.w - 14.0 > rule_r_start {
                draw_line(pixmap, px(rule_r_start), px(cy_hdr), px(sec.x + sec.w - 14.0), px(cy_hdr), px(0.8), rgba(218, 184, 118, 92));
            }
            draw_text(
                pixmap,
                FontFace::MonoBold,
                px(8.8),
                px(sec.x + sec.w * 0.5),
                px(cy_hdr),
                TextAlign::Center,
                if is_center { brass_hi() } else { ivory_text() },
                px(track),
                t,
            );
        }
    }

    // Draw all widgets
    for wspec in spec.widgets {
        match *wspec {
            WidgetSpec::HeroScope { kind, x, y, w: hw, h: hh } => {
                draw_hero(model, pixmap, s, kind, x, y, hw, hh, is_feel);
            }
            WidgetSpec::FeelSpecsRocker { x, y, w: rw, h: rh } => {
                draw_feel_specs_rocker(pixmap, s, x, y, rw, rh, is_feel);
            }
            WidgetSpec::Medallion { cx, cy, r } => {
                draw_medallion(pixmap, px(cx), px(cy), px(r));
            }
            WidgetSpec::StatusBadge {
                label_feel,
                label_specs,
                sub_feel,
                sub_specs,
                x,
                y,
                w: bw,
                h: bh,
                param_id,
            } => {
                let active = param_id.map(|id| model.get_param(id) >= 0.5).unwrap_or(true);
                let l = if is_feel { label_feel } else { label_specs };
                let sub_t = if is_feel { sub_feel } else { sub_specs };
                draw_status_badge(pixmap, s, x, y, bw, bh, l, sub_t, active);
            }
            WidgetSpec::Knob {
                param_id,
                label_feel,
                label_specs,
                cx,
                cy,
                radius,
                ticks,
                ticks_feel,
                style,
                zero_center,
            } => {
                let val = model.get_param(param_id);
                let meta = model.param_meta(param_id);
                let norm = meta
                    .map(|m| {
                        let span = (m.max - m.min).max(1e-9);
                        ((val - m.min) / span).clamp(0.0, 1.0) as f32
                    })
                    .unwrap_or(0.5);
                let lbl = if is_feel { label_feel } else { label_specs };
                let tks = if is_feel && !ticks_feel.is_empty() { ticks_feel } else { ticks };
                let formatted = model.format_param(param_id, val);
                draw_knob(pixmap, s, cx, cy, radius, norm, lbl, tks, &formatted, style, zero_center);
            }
            WidgetSpec::BatToggle {
                param_id,
                label_feel,
                label_specs,
                cx,
                cy,
                positions,
                pos_labels_feel,
                pos_labels_specs,
                led_color,
                invert_led,
            } => {
                let val = model
                    .get_param(param_id)
                    .round()
                    .clamp(0.0, (positions.saturating_sub(1)) as f64) as u32;
                let lbl = if is_feel { label_feel } else { label_specs };
                let plbls = if is_feel { pos_labels_feel } else { pos_labels_specs };
                let cur_lbl = plbls.get(val as usize).copied().unwrap_or("");
                let zero_is_center = positions == 3 && pos_labels_specs.first().copied() == Some("OFF");
                let last_is_off = positions == 3 && pos_labels_specs.last().copied() == Some("OFF");
                draw_bat_toggle(
                    pixmap,
                    s,
                    cx,
                    cy,
                    val,
                    positions,
                    lbl,
                    cur_lbl,
                    led_color,
                    invert_led,
                    zero_is_center,
                    last_is_off,
                );
            }
            WidgetSpec::StepBank {
                param_id,
                title_feel,
                title_specs,
                x,
                y,
                w: bw,
                h: bh,
                steps_feel,
                steps_specs,
                accent_last_crimson,
                vertical,
            } => {
                let steps = if is_feel { steps_feel } else { steps_specs };
                let title = if is_feel { title_feel } else { title_specs };
                let active_idx = model.get_param(param_id).round().max(0.0) as usize;
                draw_step_bank(
                    pixmap,
                    s,
                    x,
                    y,
                    bw,
                    bh,
                    title,
                    steps,
                    active_idx.min(steps.len().saturating_sub(1)),
                    accent_last_crimson,
                    vertical,
                );
            }
        }
    }

    // Engraved champagne footer strip
    let rule_y = h - 30.0;
    let ft_y = h - 16.5;
    draw_line(pixmap, px(34.0), px(rule_y), px(w - 34.0), px(rule_y), px(0.9), rgba(112, 88, 56, 115));
    draw_line(pixmap, px(34.0), px(rule_y + 1.0), px(w - 34.0), px(rule_y + 1.0), px(0.7), rgba(255, 250, 238, 120));
    draw_text(
        pixmap,
        FontFace::MonoBold,
        px(8.2),
        px(36.0),
        px(ft_y),
        TextAlign::Left,
        ink_subtle(),
        px(1.1),
        spec.footer_tag,
    );
    draw_text(
        pixmap,
        FontFace::MonoBold,
        px(8.2),
        px(w - 36.0),
        px(ft_y),
        TextAlign::Right,
        ink_mid(),
        px(1.0),
        "PURE-MIT RUST  |  ZERO TELEMETRY",
    );
}

// =========================================================================
// Hardware Fasteners & Jewel LEDs
// =========================================================================

fn draw_rack_slot(pixmap: &mut Pixmap, cx: f32, cy: f32, w: f32, h: f32) {
    let x = cx - w * 0.5;
    let y = cy - h * 0.5;
    let r = w * 0.5;
    stroke_rr(pixmap, x - 0.8, y + 0.4, w + 1.6, h + 1.0, r + 0.6, 1.0, rgba(255, 250, 238, 140));
    fill_vgrad_rr(
        pixmap,
        x,
        y,
        w,
        h,
        r,
        rgba(22, 19, 15, 255),
        rgba(46, 40, 32, 255),
        rgba(84, 74, 62, 255),
    );
    stroke_rr(pixmap, x, y, w, h, r, 0.9, rgba(28, 22, 16, 220));
}

fn draw_hex_screw(pixmap: &mut Pixmap, cx: f32, cy: f32, r: f32) {
    fill_circle(pixmap, cx, cy + r * 0.14, r * 1.14, rgba(0, 0, 0, 110));
    fill_circle(pixmap, cx, cy, r, rgba(90, 80, 68, 255));
    fill_circle(pixmap, cx - r * 0.18, cy - r * 0.18, r * 0.72, rgba(162, 149, 128, 225));
    stroke_circle(pixmap, cx, cy, r, (r * 0.16).max(0.8), rgba(28, 24, 19, 230));
    if let Some(hex) = hexagon_path(cx, cy, r * 0.52, PI / 6.0) {
        let mut p = Paint::default();
        p.set_color(rgba(20, 17, 14, 255));
        p.anti_alias = true;
        pixmap.fill_path(&hex, &p, FillRule::Winding, Transform::identity(), None);
    }
}

fn draw_plate_rivet(pixmap: &mut Pixmap, cx: f32, cy: f32, r: f32) {
    fill_circle(pixmap, cx, cy + r * 0.2, r * 1.15, rgba(0, 0, 0, 80));
    fill_circle(pixmap, cx, cy, r, rgba(155, 125, 76, 255));
    fill_circle(pixmap, cx - r * 0.25, cy - r * 0.25, r * 0.55, rgba(241, 230, 202, 230));
    stroke_circle(pixmap, cx, cy, r, (r * 0.2).max(0.6), rgba(40, 30, 18, 175));
}

fn draw_led(pixmap: &mut Pixmap, cx: f32, cy: f32, r: f32, color: LedColor, on: bool) {
    let (hi_c, on_c, off_c, glow_c) = match color {
        LedColor::Emerald => (rgba(216, 255, 234, 255), emerald_on(), emerald_dark(), rgba(56, 198, 128, 130)),
        LedColor::Amber => (rgba(255, 243, 202, 255), amber_glow(), rgba(60, 44, 20, 255), rgba(238, 184, 78, 138)),
        LedColor::Vermilion => (rgba(255, 224, 212, 255), vermilion_on(), vermilion_dark(), rgba(224, 82, 54, 145)),
    };
    if on {
        draw_radial_glow(pixmap, cx, cy, r * 2.6, glow_c, rgba(0, 0, 0, 0));
    }
    fill_circle(pixmap, cx, cy, r * 1.3, rgba(12, 9, 7, 255));
    stroke_circle(pixmap, cx, cy, r * 1.28, (r * 0.24).max(0.7), rgba(181, 145, 84, 150));
    if on {
        if let Some(p) = PathBuilder::from_circle(cx, cy, r) {
            if let Some(shader) = RadialGradient::new(
                tiny_skia::Point::from_xy(cx - r * 0.26, cy - r * 0.28),
                0.0,
                tiny_skia::Point::from_xy(cx, cy),
                r,
                vec![GradientStop::new(0.0, hi_c), GradientStop::new(0.55, on_c), GradientStop::new(1.0, off_c)],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                let paint = Paint { shader, anti_alias: true, ..Paint::default() };
                pixmap.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
            }
        }
        fill_circle(pixmap, cx - r * 0.28, cy - r * 0.30, r * 0.32, rgba(255, 252, 244, 215));
    } else {
        fill_circle(pixmap, cx, cy, r, off_c);
        fill_circle(pixmap, cx - r * 0.26, cy - r * 0.26, r * 0.28, rgba(255, 248, 230, 56));
    }
}

// =========================================================================
// 4x-Verified Machined Brass FEEL / SPECS Rocker
// =========================================================================

fn draw_feel_specs_rocker(pixmap: &mut Pixmap, s: f32, x: f32, y: f32, w: f32, h: f32, is_feel: bool) {
    let px = |v: f32| v * s;
    // Soft contact shadow below rocker housing
    fill_rr(pixmap, px(x), px(y + 1.5), px(w), px(h), px(5.0), rgba(0, 0, 0, 145));
    // Machined brushed brass housing (#c6a564 -> #9b7a42 -> #7d6030)
    fill_vgrad_rr(
        pixmap,
        px(x),
        px(y),
        px(w),
        px(h),
        px(5.0),
        rgba(198, 165, 100, 255),
        rgba(155, 122, 66, 255),
        rgba(125, 96, 48, 255),
    );
    draw_line(pixmap, px(x + 4.0), px(y + 1.0), px(x + w - 4.0), px(y + 1.0), px(0.9), rgba(255, 248, 224, 145));
    stroke_rr(pixmap, px(x), px(y), px(w), px(h), px(5.0), px(1.0), rgba(53, 39, 18, 245));

    let pad = 2.5;
    let gap = 2.0;
    let half_w = (w - pad * 2.0 - gap) * 0.5;
    let cell_h = h - pad * 2.0;
    let font_sz = 9.2;
    let track = 1.1;

    for (idx, (lbl, active, col)) in [
        ("FEEL", is_feel, LedColor::Vermilion),
        ("SPECS", !is_feel, LedColor::Amber),
    ]
    .iter()
    .enumerate()
    {
        let cx = x + pad + (idx as f32) * (half_w + gap);
        let cy = y + pad;
        if *active {
            fill_vgrad_rr(
                pixmap,
                px(cx),
                px(cy),
                px(half_w),
                px(cell_h),
                px(3.0),
                rgba(37, 31, 25, 255),
                rgba(20, 17, 14, 255),
                rgba(14, 12, 10, 255),
            );
            draw_line(pixmap, px(cx + 3.0), px(cy + 1.0), px(cx + half_w - 3.0), px(cy + 1.0), px(0.8), rgba(255, 244, 214, 38));
            stroke_rr(pixmap, px(cx), px(cy), px(half_w), px(cell_h), px(3.0), px(0.9), rgba(14, 11, 8, 245));
        }

        let mid_y = cy + cell_h * 0.5;
        let text_col = if *active { rgba(246, 235, 213, 255) } else { rgba(29, 21, 11, 255) };
        let dot_r = 2.6;
        let pip_gap = 5.5;
        let txt_w = measure_text(FontFace::SansBold, px(font_sz), px(track), lbl) / s;
        let group_w = dot_r * 2.0 + pip_gap + txt_w;
        let start_x = cx + (half_w - group_w) * 0.5;

        let pip_cx = px(start_x + dot_r);
        let pip_cy = px(mid_y);
        if *active {
            let (hi_c, main_c, deep_c, halo_c) = match col {
                LedColor::Vermilion => (
                    rgba(255, 216, 204, 255),
                    rgba(228, 85, 56, 255),
                    rgba(142, 31, 13, 255),
                    rgba(228, 85, 56, 155),
                ),
                _ => (
                    rgba(255, 245, 212, 255),
                    rgba(236, 196, 122, 255),
                    rgba(140, 94, 24, 255),
                    rgba(236, 196, 122, 155),
                ),
            };
            draw_radial_glow(pixmap, pip_cx, pip_cy, px(dot_r * 2.8), halo_c, rgba(0, 0, 0, 0));
            if let Some(p) = PathBuilder::from_circle(pip_cx, pip_cy, px(dot_r)) {
                if let Some(shader) = RadialGradient::new(
                    tiny_skia::Point::from_xy(pip_cx - px(dot_r * 0.3), pip_cy - px(dot_r * 0.35)),
                    0.0,
                    tiny_skia::Point::from_xy(pip_cx, pip_cy),
                    px(dot_r),
                    vec![
                        GradientStop::new(0.0, hi_c),
                        GradientStop::new(0.55, main_c),
                        GradientStop::new(1.0, deep_c),
                    ],
                    SpreadMode::Pad,
                    Transform::identity(),
                ) {
                    let paint = Paint { shader, anti_alias: true, ..Paint::default() };
                    pixmap.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
                }
            }
            fill_circle(pixmap, pip_cx - px(dot_r * 0.3), pip_cy - px(dot_r * 0.3), px(0.9), rgba(255, 252, 244, 220));
        } else {
            // Recessed bronze inactive pip engraved into brass rocker
            fill_circle(pixmap, pip_cx, pip_cy + px(0.4), px(dot_r + 0.3), rgba(255, 244, 212, 80));
            fill_circle(pixmap, pip_cx, pip_cy, px(dot_r), rgba(44, 32, 16, 255));
            fill_circle(pixmap, pip_cx - px(0.5), pip_cy - px(0.5), px(dot_r * 0.45), rgba(92, 72, 38, 175));
        }

        draw_text(
            pixmap,
            FontFace::SansBold,
            px(font_sz),
            px(start_x + dot_r * 2.0 + pip_gap),
            px(mid_y),
            TextAlign::Left,
            text_col,
            px(track),
            lbl,
        );
    }
}

// =========================================================================
// Machined Bakelite & Brass Rotary Knobs
// =========================================================================

#[allow(clippy::too_many_arguments)]
fn draw_knob(
    pixmap: &mut Pixmap,
    s: f32,
    cx: f32,
    cy: f32,
    radius: f32,
    norm: f32,
    label: &str,
    ticks: &[&str],
    value_text: &str,
    style: KnobStyle,
    zero_center: bool,
) {
    let px = |v: f32| v * s;
    let lcx = px(cx);
    let lcy = px(cy);
    let lr = px(radius);

    let start_ang = 135.0_f32.to_radians();
    let sweep = 270.0_f32.to_radians();
    let clamped = norm.clamp(0.0, 1.0);
    let cur_ang = start_ang + clamped * sweep;

    // Label above knob (generous clearance over optional 12 o'clock tick label)
    let has_top_tick = ticks.len() >= 3 && ticks.len() % 2 == 1;
    let lbl_px = match style {
        KnobStyle::Hero => 9.8,
        KnobStyle::Standard => 9.2,
        KnobStyle::Mini => 8.2,
        KnobStyle::Bipolar => 9.2,
    };
    let lbl_offset = if has_top_tick { radius * 0.34 + 17.5 } else { 15.5 };
    draw_text(
        pixmap,
        FontFace::SansBold,
        px(lbl_px),
        lcx,
        px(cy - radius - lbl_offset),
        TextAlign::Center,
        ivory_text(),
        px(1.2),
        label,
    );

    // Calibrated recessed track arc + glowing amber active value arc
    let arc_r = lr * 1.13;
    draw_arc(pixmap, lcx, lcy, arc_r, start_ang, start_ang + sweep, px(1.8), rgba(218, 184, 118, 42), LineCap::Round);
    let (va0, va1) = if zero_center {
        let mid_ang = start_ang + sweep * 0.5;
        if clamped >= 0.5 { (mid_ang, cur_ang) } else { (cur_ang, mid_ang) }
    } else {
        (start_ang, cur_ang)
    };
    if (va1 - va0).abs() > 0.02 {
        draw_arc(pixmap, lcx, lcy, arc_r, va0, va1, px(4.0), rgba(238, 186, 78, 52), LineCap::Round);
        draw_arc(pixmap, lcx, lcy, arc_r, va0, va1, px(1.8), amber_glow(), LineCap::Round);
    }

    // Calibrated radial ticks around knob
    let tick_count = 11;
    for i in 0..tick_count {
        let t = i as f32 / (tick_count - 1) as f32;
        let a = start_ang + t * sweep;
        let major = i == 0 || i == tick_count - 1 || (zero_center && i == 5);
        let r_in = lr * 1.19;
        let r_out = lr * if major { 1.34 } else { 1.27 };
        let active = if zero_center {
            (clamped >= 0.5 && t >= 0.5 && t <= clamped + 0.02)
                || (clamped < 0.5 && t <= 0.5 && t >= clamped - 0.02)
        } else {
            t <= clamped + 0.02
        };
        draw_line(
            pixmap,
            lcx + a.cos() * r_in,
            lcy + a.sin() * r_in,
            lcx + a.cos() * r_out,
            lcy + a.sin() * r_out,
            px(if major { 1.5 } else { 0.9 }),
            if active { brass_hi() } else { rgba(218, 198, 162, 102) },
        );
    }

    // Tick value labels (placed cleanly outside outer radial tick end at every knob size)
    if !ticks.is_empty() {
        let n = ticks.len();
        let r_tick_out = lr * 1.34;
        for (i, tk) in ticks.iter().enumerate() {
            let t = if n == 1 { 0.5 } else { i as f32 / (n - 1) as f32 };
            let a = start_ang + t * sweep;
            let tr = r_tick_out + px(if a.sin() < -0.75 { 6.8 } else { 7.2 });
            let tx = lcx + a.cos() * tr;
            let ty = lcy + a.sin() * tr;
            let align = if a.cos() < -0.35 {
                TextAlign::Right
            } else if a.cos() > 0.35 {
                TextAlign::Left
            } else {
                TextAlign::Center
            };
            draw_text(
                pixmap,
                FontFace::MonoBold,
                px(7.0),
                tx,
                ty,
                align,
                rgba(222, 202, 166, 205),
                0.0,
                tk,
            );
        }
    }

    // Deep drop shadow onto obsidian bay
    fill_circle(pixmap, lcx, lcy + lr * 0.16, lr * 1.07, rgba(0, 0, 0, 155));

    // Machined bakelite dark fluted skirt
    fill_circle(pixmap, lcx, lcy, lr, rgba(22, 19, 16, 255));
    let knurls = if radius >= 30.0 { 24 } else { 18 };
    for i in 0..knurls {
        let a = (i as f32) * (2.0 * PI / knurls as f32);
        let col = if a.sin() < -0.1 { rgba(244, 218, 164, 58) } else { rgba(12, 9, 7, 130) };
        draw_line(
            pixmap,
            lcx + a.cos() * lr * 0.80,
            lcy + a.sin() * lr * 0.80,
            lcx + a.cos() * lr * 0.96,
            lcy + a.sin() * lr * 0.96,
            px(if radius >= 30.0 { 1.4 } else { 1.1 }),
            col,
        );
    }
    stroke_circle(pixmap, lcx, lcy, lr * 0.99, px(1.3), brass_mid());

    // Recessed brushed dark aluminum cap with fixed 10:30 overhead specular
    let cap_r = lr * 0.77;
    if let Some(p) = PathBuilder::from_circle(lcx, lcy, cap_r) {
        if let Some(shader) = RadialGradient::new(
            tiny_skia::Point::from_xy(lcx - cap_r * 0.34, lcy - cap_r * 0.36),
            0.0,
            tiny_skia::Point::from_xy(lcx, lcy),
            cap_r * 1.15,
            vec![
                GradientStop::new(0.0, rgba(96, 82, 62, 255)),
                GradientStop::new(0.55, rgba(42, 34, 26, 255)),
                GradientStop::new(1.0, rgba(16, 13, 10, 255)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let paint = Paint { shader, anti_alias: true, ..Paint::default() };
            pixmap.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }
    stroke_circle(pixmap, lcx, lcy, cap_r, px(0.95), rgba(218, 184, 118, 145));

    // Turned brass inner collar ring & small dome rivet
    let hub_r = lr * 0.24;
    fill_circle(pixmap, lcx, lcy, hub_r, rgba(162, 128, 68, 255));
    fill_circle(pixmap, lcx - hub_r * 0.22, lcy - hub_r * 0.22, hub_r * 0.65, rgba(238, 208, 142, 195));
    stroke_circle(pixmap, lcx, lcy, hub_r, px(0.7), rgba(44, 32, 16, 220));

    // High-contrast ivory/brass pointer needle with subtle dark shadow
    let p_r0 = hub_r * 0.9;
    let p_r1 = lr * 0.75;
    draw_line(
        pixmap,
        lcx + cur_ang.cos() * p_r0,
        lcy + cur_ang.sin() * p_r0 + px(1.0),
        lcx + cur_ang.cos() * p_r1,
        lcy + cur_ang.sin() * p_r1 + px(1.0),
        px(2.8),
        rgba(0, 0, 0, 150),
    );
    draw_line(
        pixmap,
        lcx + cur_ang.cos() * p_r0,
        lcy + cur_ang.sin() * p_r0,
        lcx + cur_ang.cos() * p_r1,
        lcy + cur_ang.sin() * p_r1,
        px(2.2),
        brass_hi(),
    );
    fill_circle(
        pixmap,
        lcx + cur_ang.cos() * (lr * 0.62),
        lcy + cur_ang.sin() * (lr * 0.62),
        px(1.5),
        rgba(255, 250, 236, 255),
    );

    // Auto-sized recessed obsidian readout pill below knob (zero overflow)
    let max_pill_w = match style {
        KnobStyle::Hero => 114.0,
        KnobStyle::Standard | KnobStyle::Bipolar => 94.0,
        KnobStyle::Mini => 88.0,
    };
    let min_pill_w = 58.0;
    let mut r_font = 8.0_f32;
    let mut txt_w = measure_text(FontFace::MonoBold, px(r_font), px(0.25), value_text) / s;
    if txt_w + 14.0 > max_pill_w {
        r_font = 7.1;
        txt_w = measure_text(FontFace::MonoBold, px(r_font), px(0.15), value_text) / s;
    }
    if txt_w + 12.0 > max_pill_w {
        r_font = 6.3;
        txt_w = measure_text(FontFace::MonoBold, px(r_font), 0.0, value_text) / s;
    }
    let pill_w = (txt_w + 16.0).clamp(min_pill_w, max_pill_w);
    let pill_h = 15.5;
    let pill_y = cy + radius + 11.5;

    fill_rr(pixmap, px(cx - pill_w * 0.5), px(pill_y), px(pill_w), px(pill_h), px(3.0), rgba(10, 8, 6, 255));
    stroke_rr(pixmap, px(cx - pill_w * 0.5), px(pill_y), px(pill_w), px(pill_h), px(3.0), px(0.85), rgba(176, 142, 82, 165));
    draw_text(
        pixmap,
        FontFace::MonoBold,
        px(r_font),
        lcx,
        px(pill_y + pill_h * 0.5),
        TextAlign::Center,
        amber_glow(),
        px(if r_font >= 8.0 { 0.25 } else if r_font >= 7.0 { 0.15 } else { 0.0 }),
        value_text,
    );
}

// =========================================================================
// Shaft-Centered Chrome Bat Toggles (compact inline LED + fixed invert/3-way)
// =========================================================================

#[allow(clippy::too_many_arguments)]
fn draw_bat_toggle(
    pixmap: &mut Pixmap,
    s: f32,
    cx: f32,
    cy: f32,
    pos: u32,
    positions: u32,
    label: &str,
    pos_label: &str,
    led_color: LedColor,
    invert_led: bool,
    zero_is_center: bool,
    last_is_off: bool,
) {
    let px = |v: f32| v * s;

    // Determine exact jewel LED state & color
    let (resolved_col, is_on, readout_col) = if invert_led {
        if pos == 0 {
            (LedColor::Emerald, true, emerald_on())
        } else {
            (LedColor::Vermilion, true, vermilion_on())
        }
    } else {
        let active = if positions == 3 && last_is_off {
            pos < 2
        } else {
            pos > 0
        };
        let col = if zero_is_center && matches!(pos_label, "BOOST" | "MORE") {
            LedColor::Vermilion
        } else if zero_is_center && matches!(pos_label, "CUT" | "LESS") {
            LedColor::Amber
        } else {
            led_color
        };
        let rc = if active {
            match col {
                LedColor::Vermilion => vermilion_on(),
                LedColor::Emerald => emerald_on(),
                LedColor::Amber => amber_glow(),
            }
        } else {
            muted_light()
        };
        (col, active, rc)
    };

    // Compact inline LED + label optically centered above bushing (zero overlap!)
    let lbl_font = 8.0;
    let lbl_track = 0.9;
    let dot_r = 2.8;
    let gap = 4.5;
    let lbl_w = measure_text(FontFace::SansBold, px(lbl_font), px(lbl_track), label) / s;
    let grp_w = dot_r * 2.0 + gap + lbl_w;
    let hdr_y = cy - 19.0;
    let start_x = cx - grp_w * 0.5;
    draw_led(pixmap, px(start_x + dot_r), px(hdr_y), px(dot_r), resolved_col, is_on);
    draw_text(
        pixmap,
        FontFace::SansBold,
        px(lbl_font),
        px(start_x + dot_r * 2.0 + gap),
        px(hdr_y),
        TextAlign::Left,
        ivory_text(),
        px(lbl_track),
        label,
    );

    // True 6-sided machined brass hex nut bushing + dark recess
    fill_circle(pixmap, px(cx), px(cy + 1.5), px(10.0), rgba(0, 0, 0, 130));
    if let Some(hex) = hexagon_path(px(cx), px(cy), px(10.2), PI / 6.0) {
        let mut hp = Paint::default();
        hp.anti_alias = true;
        if let Some(shader) = LinearGradient::new(
            tiny_skia::Point::from_xy(px(cx - 10.0), px(cy - 10.0)),
            tiny_skia::Point::from_xy(px(cx + 10.0), px(cy + 10.0)),
            vec![
                GradientStop::new(0.0, rgba(235, 204, 138, 255)),
                GradientStop::new(0.5, rgba(168, 134, 76, 255)),
                GradientStop::new(1.0, rgba(96, 72, 34, 255)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            hp.shader = shader;
        } else {
            hp.set_color(brass_mid());
        }
        pixmap.fill_path(&hex, &hp, FillRule::Winding, Transform::identity(), None);
        let mut sp = Paint::default();
        sp.set_color(rgba(36, 26, 14, 235));
        sp.anti_alias = true;
        pixmap.stroke_path(&hex, &sp, &Stroke { width: px(0.9), ..Stroke::default() }, Transform::identity(), None);
    }
    fill_circle(pixmap, px(cx), px(cy), px(5.4), rgba(20, 16, 12, 255));
    stroke_circle(pixmap, px(cx), px(cy), px(5.4), px(0.8), rgba(226, 194, 128, 120));

    // Machined 3D chrome bat lever shaft
    let dy = if positions <= 2 {
        if pos == 0 { 8.5 } else { -8.5 }
    } else if zero_is_center {
        match pos {
            0 => 0.0,
            1 => -8.5,
            _ => 8.5,
        }
    } else {
        match pos {
            0 => -8.5,
            1 => 0.0,
            _ => 8.5,
        }
    };
    draw_line(pixmap, px(cx + 0.8), px(cy + 1.2), px(cx + 0.8), px(cy + dy + 1.2), px(5.6), rgba(0, 0, 0, 125));
    draw_line(pixmap, px(cx), px(cy), px(cx), px(cy + dy), px(5.0), rgba(188, 182, 170, 255));
    draw_line(pixmap, px(cx - 1.0), px(cy), px(cx - 1.0), px(cy + dy), px(1.5), rgba(248, 242, 230, 245));
    fill_circle(pixmap, px(cx), px(cy + dy), px(3.8), rgba(224, 218, 206, 255));
    fill_circle(pixmap, px(cx - 1.0), px(cy + dy - 1.0), px(1.4), rgba(255, 252, 246, 235));
    stroke_circle(pixmap, px(cx), px(cy + dy), px(3.8), px(0.75), rgba(62, 52, 38, 210));

    // Auto-sized recessed readout pill below toggle
    let p_font = 7.4;
    let pw = (measure_text(FontFace::MonoBold, px(p_font), px(0.3), pos_label) / s + 14.0).clamp(50.0, 66.0);
    fill_rr(pixmap, px(cx - pw * 0.5), px(cy + 15.0), px(pw), px(14.0), px(2.5), rgba(10, 8, 6, 255));
    stroke_rr(pixmap, px(cx - pw * 0.5), px(cy + 15.0), px(pw), px(14.0), px(2.5), px(0.75), rgba(168, 134, 72, 150));
    draw_text(
        pixmap,
        FontFace::MonoBold,
        px(p_font),
        px(cx),
        px(cy + 22.0),
        TextAlign::Center,
        readout_col,
        px(0.3),
        pos_label,
    );
}

// =========================================================================
// Tactile Ratio / Mode Step Banks (hit-test geometry matches window.rs)
// =========================================================================

#[allow(clippy::too_many_arguments)]
fn draw_step_bank(
    pixmap: &mut Pixmap,
    s: f32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    title: &str,
    steps: &[&str],
    active_idx: usize,
    accent_last_crimson: bool,
    vertical: bool,
) {
    let px = |v: f32| v * s;
    fill_rr(pixmap, px(x), px(y), px(w), px(h), px(4.5), rgba(10, 8, 6, 255));
    stroke_rr(pixmap, px(x), px(y), px(w), px(h), px(4.5), px(1.1), brass_mid());
    draw_text(
        pixmap,
        FontFace::MonoBold,
        px(8.2),
        px(x + w * 0.5),
        px(y + 10.5),
        TextAlign::Center,
        brass_hi(),
        px(1.2),
        title,
    );

    let pad = 6.0;
    let body_y = y + 20.0;
    let body_h = h - 25.0;
    let n = steps.len().max(1);

    if vertical {
        let gap = 3.0;
        let row_h = (body_h - gap * (n - 1) as f32) / n as f32;
        for (i, lbl) in steps.iter().enumerate() {
            let ry = body_y + i as f32 * (row_h + gap);
            let active = i == active_idx;
            let is_crimson = accent_last_crimson && i + 1 == n;
            fill_vgrad_rr(
                pixmap,
                px(x + pad),
                px(ry),
                px(w - pad * 2.0),
                px(row_h),
                px(2.5),
                if active {
                    if is_crimson { rgba(140, 38, 28, 255) } else { rgba(84, 62, 34, 255) }
                } else {
                    rgba(32, 26, 20, 255)
                },
                if active {
                    if is_crimson { rgba(102, 26, 18, 255) } else { rgba(58, 42, 22, 255) }
                } else {
                    rgba(22, 18, 14, 255)
                },
                rgba(16, 13, 10, 255),
            );
            stroke_rr(
                pixmap,
                px(x + pad),
                px(ry),
                px(w - pad * 2.0),
                px(row_h),
                px(2.5),
                px(0.85),
                if active {
                    if is_crimson { vermilion_on() } else { brass_hi() }
                } else {
                    rgba(102, 82, 56, 120)
                },
            );
            let dot_col = if is_crimson { LedColor::Vermilion } else { LedColor::Amber };
            draw_led(pixmap, px(x + pad + 10.0), px(ry + row_h * 0.5), px(2.5), dot_col, active);
            draw_text(
                pixmap,
                FontFace::MonoBold,
                px(7.8),
                px(x + pad + 20.0),
                px(ry + row_h * 0.5),
                TextAlign::Left,
                if active { ivory_text() } else { muted_light() },
                px(0.4),
                lbl,
            );
        }
    } else {
        let gap = 3.5;
        let col_w = (w - pad * 2.0 - gap * (n - 1) as f32) / n as f32;
        let step_font = if n >= 8 { 6.2 } else if n >= 6 { 7.0 } else { 7.9 };
        let step_track = if n >= 8 { 0.0 } else if n >= 6 { 0.15 } else { 0.35 };
        for (i, lbl) in steps.iter().enumerate() {
            let cx = x + pad + i as f32 * (col_w + gap);
            let active = i == active_idx;
            let is_crimson = accent_last_crimson && i + 1 == n;
            fill_vgrad_rr(
                pixmap,
                px(cx),
                px(body_y),
                px(col_w),
                px(body_h),
                px(3.0),
                if active {
                    if is_crimson { rgba(144, 40, 28, 255) } else { rgba(88, 66, 36, 255) }
                } else {
                    rgba(34, 28, 22, 255)
                },
                if active {
                    if is_crimson { rgba(102, 26, 18, 255) } else { rgba(58, 42, 22, 255) }
                } else {
                    rgba(22, 18, 14, 255)
                },
                if active {
                    if is_crimson { rgba(72, 18, 12, 255) } else { rgba(38, 28, 15, 255) }
                } else {
                    rgba(16, 13, 10, 255)
                },
            );
            if active {
                draw_line(
                    pixmap,
                    px(cx + 3.0),
                    px(body_y + 1.1),
                    px(cx + col_w - 3.0),
                    px(body_y + 1.1),
                    px(0.8),
                    rgba(255, 244, 214, 70),
                );
            }
            stroke_rr(
                pixmap,
                px(cx),
                px(body_y),
                px(col_w),
                px(body_h),
                px(3.0),
                px(0.95),
                if active {
                    if is_crimson { vermilion_on() } else { brass_hi() }
                } else {
                    rgba(102, 82, 56, 118)
                },
            );
            let dot_col = if is_crimson { LedColor::Vermilion } else { LedColor::Amber };
            let dot_y = body_y + (body_h * 0.30).max(9.0);
            let txt_y = body_y + (body_h * 0.72).min(body_h - 8.5);
            draw_led(pixmap, px(cx + col_w * 0.5), px(dot_y), px(2.5), dot_col, active);
            draw_text(
                pixmap,
                FontFace::MonoBold,
                px(step_font),
                px(cx + col_w * 0.5),
                px(txt_y),
                TextAlign::Center,
                if active { ivory_text() } else { muted_light() },
                px(step_track),
                lbl,
            );
        }
    }
}

fn draw_status_badge(
    pixmap: &mut Pixmap,
    s: f32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: &str,
    sub: &str,
    active: bool,
) {
    let px = |v: f32| v * s;
    fill_vgrad_rr(
        pixmap,
        px(x),
        px(y),
        px(w),
        px(h),
        px(4.0),
        rgba(22, 18, 14, 255),
        rgba(14, 11, 9, 255),
        rgba(10, 8, 6, 255),
    );
    stroke_rr(pixmap, px(x), px(y), px(w), px(h), px(4.0), px(0.9), rgba(164, 128, 66, 155));
    draw_led(pixmap, px(x + 12.0), px(y + h * 0.5), px(2.8), LedColor::Emerald, active);
    draw_text(
        pixmap,
        FontFace::MonoBold,
        px(7.8),
        px(x + 22.0),
        px(y + h * 0.35),
        TextAlign::Left,
        if active { ivory_text() } else { muted_light() },
        px(0.55),
        label,
    );
    draw_text(
        pixmap,
        FontFace::MonoRegular,
        px(6.8),
        px(x + 22.0),
        px(y + h * 0.69),
        TextAlign::Left,
        amber_dim(),
        px(0.35),
        sub,
    );
}

// =========================================================================
// Hero Modules: EQ Scope, Analog VU, Tubes, Harmonics, Tape Hysteresis
// =========================================================================

#[allow(clippy::too_many_arguments)]
fn draw_hero(
    model: &dyn PluginModel,
    pixmap: &mut Pixmap,
    s: f32,
    kind: HeroKind,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    is_feel: bool,
) {
    let px = |v: f32| v * s;
    fill_rr(pixmap, px(x), px(y), px(w), px(h), px(6.0), obsidian_screen());
    stroke_rr(pixmap, px(x), px(y), px(w), px(h), px(6.0), px(1.6), brass_mid());
    stroke_rr(pixmap, px(x + 1.8), px(y + 1.8), px(w - 3.6), px(h - 3.6), px(4.5), px(0.8), rgba(62, 48, 28, 220));

    match kind {
        HeroKind::EqScope { min_db, max_db } => {
            draw_eq_scope(model, pixmap, s, x + 6.0, y + 6.0, w - 12.0, h - 12.0, min_db, max_db);
        }
        HeroKind::VuMeter {
            show_led_ladder,
            show_thd_leds,
            ratio_param_id,
            crimson_ratio_idx,
            meter_label,
        } => {
            let meters = model.meters();
            let crimson = ratio_param_id
                .zip(crimson_ratio_idx)
                .map(|(pid, cidx)| model.get_param(pid).round() as u32 == cidx)
                .unwrap_or(false);
            let vu_w = if show_led_ladder { w - 74.0 } else { w - 18.0 };
            draw_analog_vu(
                pixmap,
                s,
                x + 9.0,
                y + 9.0,
                vu_w,
                h - 18.0,
                meters.gr_db,
                meter_label,
                crimson,
            );
            if show_led_ladder {
                draw_gr_ladder(
                    pixmap,
                    s,
                    x + vu_w + 15.0,
                    y + 9.0,
                    50.0,
                    h - 18.0,
                    meters.gr_db,
                    show_thd_leds,
                    crimson,
                );
            }
        }
        HeroKind::DualTubesVu { limit_param_id } => {
            let meters = model.meters();
            let is_lim = model.get_param(limit_param_id) >= 0.5;
            let tw = 68.0;
            draw_vacuum_tube(pixmap, s, x + 9.0, y + 10.0, tw, h - 20.0, "V1", (0.45 + meters.gr_db * 0.04).min(1.0));
            draw_analog_vu(
                pixmap,
                s,
                x + tw + 16.0,
                y + 9.0,
                w - tw * 2.0 - 32.0,
                h - 18.0,
                meters.gr_db,
                if is_lim { "LIMIT GR" } else { "COMP GR" },
                false,
            );
            draw_vacuum_tube(pixmap, s, x + w - tw - 9.0, y + 10.0, tw, h - 20.0, "V2", (0.45 + meters.gr_db * 0.04).min(1.0));
        }
        HeroKind::DualTubesHarmonic {
            drive_param_id,
            bias_param_id,
            overdrive_param_id,
        } => {
            let drive = (model.get_param(drive_param_id) / 10.0).clamp(0.0, 1.0) as f32;
            let bias = (model.get_param(bias_param_id) / 10.0).clamp(0.0, 1.0) as f32;
            let od = model.get_param(overdrive_param_id) >= 0.5;
            let glow = (0.30 + drive * 0.55 + if od { 0.25 } else { 0.0 }).clamp(0.0, 1.0);
            draw_vacuum_tube(pixmap, s, x + 12.0, y + 11.0, 76.0, h - 22.0, "V1", glow);
            draw_vacuum_tube(pixmap, s, x + 98.0, y + 11.0, 76.0, h - 22.0, "V2", glow);

            let sx = x + 186.0;
            let sw = w - 198.0;
            let bias_ma = 0.12 + bias * 0.80;
            draw_harmonic_bars(pixmap, s, sx, y + 10.0, sw, h - 54.0, drive, bias, od, is_feel);
            // Live bias bar
            let by = y + h - 24.0;
            fill_rr(pixmap, px(sx), px(by), px(sw), px(12.0), px(2.5), rgba(20, 15, 11, 255));
            stroke_rr(pixmap, px(sx), px(by), px(sw), px(12.0), px(2.5), px(0.75), rgba(152, 120, 66, 130));
            let fill_w = (sw - 4.0) * (bias_ma / 0.92).clamp(0.05, 1.0);
            fill_rr(pixmap, px(sx + 2.0), px(by + 2.0), px(fill_w), px(8.0), px(1.5), if od { vermilion_on() } else { amber_glow() });
            draw_text(
                pixmap,
                FontFace::MonoBold,
                px(7.6),
                px(sx),
                px(by - 7.5),
                TextAlign::Left,
                muted_light(),
                px(0.5),
                "GRID BIAS",
            );
            draw_text(
                pixmap,
                FontFace::MonoBold,
                px(7.6),
                px(sx + sw),
                px(by - 7.5),
                TextAlign::Right,
                amber_glow(),
                px(0.3),
                &format!("{bias_ma:.2} mA"),
            );
        }
        HeroKind::TapeHysteresisVu {
            gain_param_id,
            bias_param_id,
            hf_param_id,
        } => {
            let gain = ((model.get_param(gain_param_id) + 20.0) / 40.0).clamp(0.0, 1.0) as f32;
            let bias = ((model.get_param(bias_param_id) + 4.0) / 10.0).clamp(0.0, 1.0) as f32;
            let hf = (model.get_param(hf_param_id) / 8.0).clamp(0.0, 1.0) as f32;
            let meter_db = amp_to_db(0.5 * (model.meters().out_rms_l + model.meters().out_rms_r));
            let vu_val = if meter_db > -45.0 { meter_db } else { -12.0 + gain * 18.5 };
            draw_hysteresis_scope(pixmap, s, x + 10.0, y + 10.0, w - 102.0, h - 20.0, gain, bias, hf);
            draw_vu_4led(pixmap, s, x + w - 84.0, y + 10.0, 74.0, h - 20.0, vu_val);
        }
        HeroKind::HeavyCreamBay { min_db, max_db } => {
            // Stacked full-width VU above full-width passive shelf EQ strip (zero cramping!)
            let vu_h = (h * 0.54).round();
            draw_analog_vu(
                pixmap,
                s,
                x + 8.0,
                y + 8.0,
                w - 16.0,
                vu_h - 8.0,
                model.meters().gr_db,
                "GAIN RED.",
                false,
            );
            let eq_y = y + vu_h + 6.0;
            let eq_h = (y + h - 8.0) - eq_y;
            draw_eq_scope(model, pixmap, s, x + 8.0, eq_y, w - 16.0, eq_h, min_db, max_db);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_eq_scope(
    model: &dyn PluginModel,
    pixmap: &mut Pixmap,
    s: f32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    min_db: f32,
    max_db: f32,
) {
    let px = |v: f32| v * s;
    let compact = h < 72.0;
    let pad_l = if compact { 26.0 } else { 30.0 };
    let pad_t = if compact { 5.0 } else { 9.0 };
    let pad_b = if compact { 13.0 } else { 18.0 };
    let plot_x = x + pad_l;
    let plot_y = y + pad_t;
    let plot_w = w - pad_l - 12.0;
    let plot_h = (h - pad_t - pad_b).max(18.0);

    let log_min = 20.0_f32.log10();
    let log_max = 20_000.0_f32.log10();
    let fx = |f: f32| plot_x + ((f.max(20.0).min(20_000.0).log10() - log_min) / (log_max - log_min)) * plot_w;
    let fy = |db: f32| plot_y + (1.0 - (db.clamp(min_db, max_db) - min_db) / (max_db - min_db)) * plot_h;
    let zero_y = fy(0.0);

    fill_rr(pixmap, px(plot_x), px(plot_y), px(plot_w), px(plot_h), px(2.5), rgba(14, 11, 8, 255));

    // Horizontal dB lines + labels
    let step = if compact {
        if max_db >= 12.0 { 6.0 } else { 3.0 }
    } else if max_db >= 16.0 {
        6.0
    } else {
        3.0
    };
    let mut db = (min_db / step).ceil() * step;
    while db <= max_db + 0.01 {
        let yy = fy(db);
        let is_zero = db.abs() < 0.01;
        if is_zero {
            let mut dx = plot_x;
            while dx < plot_x + plot_w - 2.0 {
                let x_end = (dx + 4.0).min(plot_x + plot_w);
                draw_line(pixmap, px(dx), px(yy), px(x_end), px(yy), px(0.85), rgba(208, 168, 92, 130));
                dx += 7.0;
            }
        } else {
            draw_line(pixmap, px(plot_x), px(yy), px(plot_x + plot_w), px(yy), px(0.65), rgba(92, 74, 48, 60));
        }
        let show_lbl = if compact {
            is_zero || (db - max_db).abs() < 0.1 || (db - min_db).abs() < 0.1
        } else {
            is_zero
                || ((db - min_db).abs() > 2.0
                    && (max_db - db).abs() > 2.0
                    && (db as i32) % (step as i32 * 2) == 0)
        };
        if show_lbl {
            draw_text(
                pixmap,
                FontFace::MonoRegular,
                px(if compact { 6.2 } else { 7.0 }),
                px(plot_x - 3.5),
                px(yy),
                TextAlign::Right,
                rgba(218, 198, 162, 175),
                0.0,
                &format!("{:+.0}", db),
            );
        }
        db += step;
    }

    // Log frequency grid + unclipped ticks
    for &(freq, lbl) in &[(50.0, "50"), (200.0, "200"), (1000.0, "1k"), (5000.0, "5k"), (15000.0, "15k")] {
        let xx = fx(freq);
        draw_line(pixmap, px(xx), px(plot_y), px(xx), px(plot_y + plot_h), px(0.65), rgba(92, 74, 48, 60));
        let lbl_x = if freq >= 14_000.0 {
            xx.min(plot_x + plot_w - 8.0)
        } else {
            xx
        };
        draw_text(
            pixmap,
            FontFace::MonoRegular,
            px(if compact { 6.2 } else { 7.2 }),
            px(lbl_x),
            px(plot_y + plot_h + if compact { 6.8 } else { 9.0 }),
            TextAlign::Center,
            rgba(218, 198, 162, 175),
            0.0,
            lbl,
        );
    }

    // Live evaluated EQ curve with translucent amber fill to 0 dB
    let n = 128;
    let freqs: Vec<f32> = (0..n)
        .map(|i| 10.0_f32.powf(log_min + (i as f32 / (n - 1) as f32) * (log_max - log_min)))
        .collect();
    let mags = model.eq_curve_db(&freqs);

    let mut fill_pb = PathBuilder::new();
    let mut line_pb = PathBuilder::new();
    for (i, (&f, &m)) in freqs.iter().zip(mags.iter()).enumerate() {
        let cx = px(fx(f));
        let cy = px(fy(m));
        if i == 0 {
            fill_pb.move_to(cx, px(zero_y));
            fill_pb.line_to(cx, cy);
            line_pb.move_to(cx, cy);
        } else {
            fill_pb.line_to(cx, cy);
            line_pb.line_to(cx, cy);
        }
    }
    fill_pb.line_to(px(plot_x + plot_w), px(zero_y));
    fill_pb.close();

    if let Some(fp) = fill_pb.finish() {
        if let Some(shader) = LinearGradient::new(
            tiny_skia::Point::from_xy(px(plot_x), px(plot_y)),
            tiny_skia::Point::from_xy(px(plot_x), px(plot_y + plot_h)),
            vec![
                GradientStop::new(0.0, rgba(242, 194, 96, 82)),
                GradientStop::new(0.55, rgba(224, 154, 62, 34)),
                GradientStop::new(1.0, rgba(204, 102, 48, 52)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let paint = Paint { shader, anti_alias: true, ..Paint::default() };
            pixmap.fill_path(&fp, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }

    if let Some(path) = line_pb.finish() {
        let mut glow_paint = Paint::default();
        glow_paint.set_color(rgba(238, 186, 78, 78));
        glow_paint.anti_alias = true;
        pixmap.stroke_path(
            &path,
            &glow_paint,
            &Stroke { width: px(if compact { 3.6 } else { 4.8 }), line_join: LineJoin::Round, ..Stroke::default() },
            Transform::identity(),
            None,
        );
        let mut core_paint = Paint::default();
        core_paint.set_color(amber_glow());
        core_paint.anti_alias = true;
        pixmap.stroke_path(
            &path,
            &core_paint,
            &Stroke { width: px(if compact { 1.5 } else { 1.9 }), line_join: LineJoin::Round, ..Stroke::default() },
            Transform::identity(),
            None,
        );
    }

    // Subtle glass reflection diagonal across upper corner
    draw_line(
        pixmap,
        px(plot_x + 4.0),
        px(plot_y + 1.5),
        px(plot_x + plot_w - 4.0),
        px(plot_y + 1.5),
        px(0.8),
        rgba(255, 248, 232, 32),
    );
    stroke_rr(pixmap, px(plot_x), px(plot_y), px(plot_w), px(plot_h), px(2.5), px(0.95), rgba(154, 122, 68, 138));
}

#[allow(clippy::too_many_arguments)]
fn draw_analog_vu(
    pixmap: &mut Pixmap,
    s: f32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    gr_db: f32,
    label: &str,
    crimson: bool,
) {
    let px = |v: f32| v * s;

    // Warm incandescent studio glass (or deep crimson ALL/NUKE state)
    let (top_c, mid_c, bot_c) = if crimson {
        (rgba(218, 92, 64, 255), rgba(144, 42, 28, 255), rgba(56, 16, 11, 255))
    } else {
        (rgba(246, 218, 146, 255), rgba(207, 160, 80, 255), rgba(114, 80, 32, 255))
    };
    fill_vgrad_rr(pixmap, px(x), px(y), px(w), px(h), px(4.5), top_c, mid_c, bot_c);

    // Subtle incandescent top-center bulb glow + bezel border
    draw_radial_glow(
        pixmap,
        px(x + w * 0.5),
        px(y + h * 0.34),
        px(w * 0.55),
        if crimson { rgba(255, 196, 168, 60) } else { rgba(255, 246, 210, 74) },
        rgba(0, 0, 0, 0),
    );

    let plaque_h = (h * 0.21).clamp(15.0, 18.0);
    let plaque_y = y + h - plaque_h - 4.0;
    let pivot_x = x + w * 0.5;

    // Aspect-aware arc geometry: always fills upper meter window cleanly at ANY width/height!
    let a0 = (-132.0_f32).to_radians();
    let a1 = (-48.0_f32).to_radians();
    let sin_half = 42.0_f32.to_radians().sin();
    let max_r_x = ((w * 0.5 - 15.0).max(20.0)) / sin_half;
    let avail_y = (plaque_y - y - 14.0).max(24.0);
    let max_r_y = avail_y / 0.56;
    let arc_r = max_r_x.min(max_r_y);
    let pivot_y = y + 12.0 + arc_r;

    // Continuous curved scale arc (dark ink 0..10, crimson danger 10..20)
    let arc_split = a0 + 0.6 * (a1 - a0);
    draw_arc(
        pixmap,
        px(pivot_x),
        px(pivot_y),
        px(arc_r * 0.90),
        a0,
        arc_split,
        px(1.3),
        if crimson { rgba(255, 240, 224, 190) } else { rgba(38, 26, 14, 215) },
        LineCap::Round,
    );
    draw_arc(
        pixmap,
        px(pivot_x),
        px(pivot_y),
        px(arc_r * 0.90),
        arc_split,
        a1,
        px(2.2),
        if crimson { rgba(255, 216, 188, 235) } else { rgba(162, 30, 20, 235) },
        LineCap::Round,
    );

    // Minor ticks
    for i in 0..=20 {
        let t = i as f32 / 20.0;
        let a = a0 + t * (a1 - a0);
        let r0 = arc_r * 0.86;
        let r1 = arc_r * 0.92;
        let tc = if i >= 12 {
            if crimson { rgba(255, 224, 198, 205) } else { rgba(154, 28, 18, 200) }
        } else if crimson {
            rgba(255, 242, 226, 155)
        } else {
            rgba(40, 28, 14, 155)
        };
        draw_line(
            pixmap,
            px(pivot_x + a.cos() * r0),
            px(pivot_y + a.sin() * r0),
            px(pivot_x + a.cos() * r1),
            px(pivot_y + a.sin() * r1),
            px(0.8),
            tc,
        );
    }

    // Major ticks + crisp scale labels
    let labels = ["0", "3", "6", "10", "15", "20"];
    let num_font = if h < 86.0 { 6.5 } else { 7.6 };
    for (i, lbl) in labels.iter().enumerate() {
        let t = i as f32 / (labels.len() - 1) as f32;
        let a = a0 + t * (a1 - a0);
        let r0 = arc_r * 0.80;
        let r1 = arc_r * 0.95;
        let tc = if i >= 4 {
            if crimson { rgba(255, 226, 200, 250) } else { rgba(154, 28, 18, 250) }
        } else if crimson {
            ivory_text()
        } else {
            rgba(32, 22, 12, 245)
        };
        draw_line(
            pixmap,
            px(pivot_x + a.cos() * r0),
            px(pivot_y + a.sin() * r0),
            px(pivot_x + a.cos() * r1),
            px(pivot_y + a.sin() * r1),
            px(1.5),
            tc,
        );
        let lr_txt = arc_r * if h < 86.0 { 0.65 } else { 0.68 };
        let ty = pivot_y + a.sin() * lr_txt;
        if ty < plaque_y - 4.0 {
            draw_text(
                pixmap,
                FontFace::MonoBold,
                px(num_font),
                px(pivot_x + a.cos() * lr_txt),
                px(ty),
                TextAlign::Center,
                if crimson { ivory_text() } else { ink_dark() },
                0.0,
                lbl,
            );
        }
    }

    // Micro "dB GR" marking inside meter face (generous headroom above plaque)
    if h >= 92.0 {
        draw_text(
            pixmap,
            FontFace::MonoBold,
            px(6.4),
            px(pivot_x),
            px(plaque_y - 11.5),
            TextAlign::Center,
            if crimson { rgba(255, 232, 210, 175) } else { rgba(62, 42, 18, 175) },
            px(0.8),
            "dB GR",
        );
    }

    // Damped VU needle: piecewise-interpolated to match labeled scale marks (0, 3, 6, 10, 15, 20)
    // and clipped strictly inside top of readout plaque (NEVER pokes below!).
    let gr = gr_db.clamp(0.0, 20.0);
    let norm = if gr <= 3.0 {
        0.0 + (gr / 3.0) * 0.2
    } else if gr <= 6.0 {
        0.2 + ((gr - 3.0) / 3.0) * 0.2
    } else if gr <= 10.0 {
        0.4 + ((gr - 6.0) / 4.0) * 0.2
    } else if gr <= 15.0 {
        0.6 + ((gr - 10.0) / 5.0) * 0.2
    } else {
        0.8 + ((gr - 15.0) / 5.0) * 0.2
    };
    let na = a0 + norm * (a1 - a0);
    let y_clip = plaque_y + 1.5;
    let sin_n = na.sin().min(-0.15);
    let t_start = ((y_clip - pivot_y) / sin_n).max(0.0);
    let nx0 = pivot_x + na.cos() * t_start;
    let ny0 = pivot_y + sin_n * t_start;
    let nx1 = pivot_x + na.cos() * arc_r * 0.94;
    let ny1 = pivot_y + na.sin() * arc_r * 0.94;
    draw_line(pixmap, px(nx0 + 1.2), px(ny0), px(nx1 + 1.2), px(ny1), px(2.0), rgba(0, 0, 0, 75));
    draw_line(
        pixmap,
        px(nx0),
        px(ny0),
        px(nx1),
        px(ny1),
        px(1.65),
        if crimson { rgba(255, 246, 232, 245) } else { rgba(28, 18, 10, 248) },
    );

    // Subtle glass top highlight
    draw_line(pixmap, px(x + 6.0), px(y + 1.8), px(x + w - 6.0), px(y + 1.8), px(1.0), rgba(255, 250, 236, 90));
    stroke_rr(pixmap, px(x), px(y), px(w), px(h), px(4.5), px(1.1), rgba(54, 38, 18, 225));

    // Dark recessed readout plaque cleanly hiding the clipped needle base
    let pw = (w * 0.78).clamp(96.0, 146.0);
    let p_font = if w < 190.0 { 7.0 } else { 7.8 };
    fill_rr(pixmap, px(pivot_x - pw * 0.5), px(plaque_y), px(pw), px(plaque_h), px(2.5), rgba(12, 9, 7, 255));
    stroke_rr(pixmap, px(pivot_x - pw * 0.5), px(plaque_y), px(pw), px(plaque_h), px(2.5), px(0.9), brass_mid());
    draw_text(
        pixmap,
        FontFace::MonoBold,
        px(p_font),
        px(pivot_x),
        px(plaque_y + plaque_h * 0.5),
        TextAlign::Center,
        if crimson { vermilion_on() } else { amber_glow() },
        px(0.55),
        &format!("{label}  {gr_db:.1}"),
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_gr_ladder(
    pixmap: &mut Pixmap,
    s: f32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    gr_db: f32,
    show_thd: bool,
    crimson: bool,
) {
    let px = |v: f32| v * s;
    fill_rr(pixmap, px(x), px(y), px(w), px(h), px(3.5), rgba(14, 11, 8, 255));
    stroke_rr(pixmap, px(x), px(y), px(w), px(h), px(3.5), px(0.85), rgba(142, 112, 60, 130));

    let segs = 12;
    let top_pad = if show_thd { 28.0 } else { 6.0 };
    if show_thd {
        draw_led(pixmap, px(x + 14.0), px(y + 10.0), px(2.7), LedColor::Amber, gr_db > 5.0);
        draw_led(pixmap, px(x + w - 14.0), px(y + 10.0), px(2.7), LedColor::Vermilion, crimson || gr_db > 11.0);
        draw_text(pixmap, FontFace::MonoBold, px(5.6), px(x + 14.0), px(y + 20.0), TextAlign::Center, muted_light(), 0.0, "1%");
        draw_text(pixmap, FontFace::MonoBold, px(5.6), px(x + w - 14.0), px(y + 20.0), TextAlign::Center, muted_light(), 0.0, "PK");
    }
    let gap = 2.4;
    let avail = h - top_pad - 6.0;
    let sh = (avail - gap * (segs - 1) as f32) / segs as f32;
    for i in 0..segs {
        let idx_from_bot = segs - 1 - i;
        let threshold = (idx_from_bot as f32 + 1.0) * (18.0 / segs as f32);
        let on = gr_db >= threshold;
        let col = if idx_from_bot >= 9 {
            if on { vermilion_on() } else { vermilion_dark() }
        } else if idx_from_bot >= 5 {
            if on { amber_glow() } else { rgba(58, 44, 22, 255) }
        } else if on {
            emerald_on()
        } else {
            emerald_dark()
        };
        let sy = y + top_pad + i as f32 * (sh + gap);
        fill_rr(pixmap, px(x + 7.0), px(sy), px(w - 14.0), px(sh), px(1.4), col);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_vacuum_tube(pixmap: &mut Pixmap, s: f32, x: f32, y: f32, w: f32, h: f32, tag: &str, glow: f32) {
    let px = |v: f32| v * s;
    let cx = x + w * 0.5;
    fill_vgrad_rr(
        pixmap,
        px(x),
        px(y),
        px(w),
        px(h),
        px(4.5),
        rgba(22, 17, 13, 255),
        rgba(14, 11, 8, 255),
        rgba(10, 8, 6, 255),
    );
    stroke_rr(pixmap, px(x), px(y), px(w), px(h), px(4.5), px(0.9), rgba(142, 112, 60, 138));
    draw_text(pixmap, FontFace::MonoBold, px(7.8), px(cx), px(y + 9.0), TextAlign::Center, brass_hi(), px(0.9), tag);

    // Warm filament ambient bloom inside enclosure
    let ga = (glow.clamp(0.1, 1.0) * 195.0) as u8;
    draw_radial_glow(pixmap, px(cx), px(y + h * 0.56), px(w * 0.52), rgba(242, 146, 52, ga), rgba(242, 120, 32, 0));

    // Glass envelope geometry
    let gw = (w * 0.58).min(42.0);
    let base_h = 12.0;
    let gx = cx - gw * 0.5;
    let gy = y + 18.0;
    let gh = (h - 26.0 - base_h).max(40.0);

    // Domed glass envelope with smooth metallic silver-grey top getter flash fade
    fill_rr(pixmap, px(gx), px(gy), px(gw), px(gh + 4.0), px(gw * 0.48), rgba(44, 34, 24, 210));
    if let Some(dome_p) = round_rect_path(px(gx + 1.0), px(gy + 1.0), px(gw - 2.0), px(gh + 2.0), px(gw * 0.46)) {
        if let Some(shader) = LinearGradient::new(
            tiny_skia::Point::from_xy(px(cx), px(gy + 1.0)),
            tiny_skia::Point::from_xy(px(cx), px(gy + gh * 0.30)),
            vec![
                GradientStop::new(0.0, rgba(164, 158, 150, 155)),
                GradientStop::new(0.45, rgba(112, 106, 98, 92)),
                GradientStop::new(1.0, rgba(44, 34, 24, 0)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let gp = Paint { shader, anti_alias: true, ..Paint::default() };
            pixmap.fill_path(&dome_p, &gp, FillRule::Winding, Transform::identity(), None);
        }
    }
    // Internal upper/lower mica discs & dark anode cage
    let plate_w = gw * 0.58;
    let plate_y = gy + gh * 0.28;
    let plate_h = gh * 0.48;
    fill_rr(pixmap, px(cx - gw * 0.34), px(plate_y - 2.5), px(gw * 0.68), px(3.0), px(1.0), rgba(124, 112, 96, 190));
    fill_rr(pixmap, px(cx - gw * 0.34), px(plate_y + plate_h - 0.5), px(gw * 0.68), px(3.0), px(1.0), rgba(124, 112, 96, 190));
    fill_rr(pixmap, px(cx - plate_w * 0.5), px(plate_y), px(plate_w), px(plate_h), px(2.0), rgba(28, 22, 18, 240));
    stroke_rr(pixmap, px(cx - plate_w * 0.5), px(plate_y), px(plate_w), px(plate_h), px(2.0), px(0.6), rgba(102, 86, 68, 140));

    // Dual glowing tungsten-amber heater filaments
    let fa = (135.0 + glow * 120.0).min(255.0) as u8;
    for dx in [-3.4_f32, 3.4_f32] {
        fill_rr(pixmap, px(cx + dx - 1.5), px(plate_y + plate_h * 0.18), px(3.0), px(plate_h * 0.64), px(1.5), rgba(255, 178, 72, fa));
        fill_rr(pixmap, px(cx + dx - 0.7), px(plate_y + plate_h * 0.22), px(1.4), px(plate_h * 0.56), px(0.7), rgba(255, 242, 200, fa));
    }

    // Glass rim + dual specular reflections
    stroke_rr(pixmap, px(gx), px(gy), px(gw), px(gh + 4.0), px(gw * 0.48), px(1.05), rgba(232, 212, 180, 128));
    draw_line(pixmap, px(gx + 5.0), px(gy + 12.0), px(gx + 5.0), px(gy + gh - 8.0), px(1.9), rgba(255, 248, 234, 72));
    draw_line(pixmap, px(gx + gw - 5.5), px(gy + 16.0), px(gx + gw - 5.5), px(gy + gh - 12.0), px(1.0), rgba(255, 242, 218, 34));

    // Ceramic / brass socket base collar
    let sock_w = gw * 1.12;
    let sock_y = gy + gh;
    fill_vgrad_rr(
        pixmap,
        px(cx - sock_w * 0.5),
        px(sock_y),
        px(sock_w),
        px(base_h),
        px(2.5),
        rgba(178, 146, 86, 255),
        rgba(112, 86, 44, 255),
        rgba(46, 34, 18, 255),
    );
    stroke_rr(pixmap, px(cx - sock_w * 0.5), px(sock_y), px(sock_w), px(base_h), px(2.5), px(0.8), rgba(235, 206, 138, 110));
    for i in 0..5 {
        let px_pin = cx - sock_w * 0.34 + i as f32 * (sock_w * 0.17);
        draw_line(pixmap, px(px_pin), px(sock_y + 3.0), px(px_pin), px(sock_y + base_h - 3.0), px(0.8), rgba(32, 24, 14, 160));
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_harmonic_bars(
    pixmap: &mut Pixmap,
    s: f32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    drive: f32,
    bias: f32,
    od: bool,
    _is_feel: bool,
) {
    let px = |v: f32| v * s;
    let labels = ["H2", "H3", "H4", "H5"];
    let even_wt = 1.0 - (bias - 0.5).abs() * 1.1;
    let vals = [
        (0.18 + drive * 0.62 * even_wt).clamp(0.06, 0.96),
        (0.12 + drive * 0.58 + if od { 0.24 } else { 0.0 }).clamp(0.05, 0.96),
        (0.06 + drive * 0.36 * even_wt).clamp(0.03, 0.85),
        (0.05 + drive * 0.42 + if od { 0.18 } else { 0.0 }).clamp(0.03, 0.88),
    ];
    let thd = (drive * drive * 16.0 + if od { 12.0 } else { 0.0 }).min(48.0);
    draw_text(pixmap, FontFace::MonoBold, px(7.8), px(x), px(y + 8.0), TextAlign::Left, muted_light(), px(0.6), "HARMONICS");
    draw_text(pixmap, FontFace::MonoBold, px(8.2), px(x + w), px(y + 8.0), TextAlign::Right, amber_glow(), px(0.35), &format!("THD {thd:.1}%"));

    let bar_top = y + 20.0;
    let bar_h = (h - 36.0).max(40.0);
    let gap = 7.0;
    let bw = (w - gap * 3.0) / 4.0;
    let segs = 10;
    let sgap = 2.0;
    let sh = (bar_h - 4.0 - sgap * (segs - 1) as f32) / segs as f32;

    for (i, (&v, lbl)) in vals.iter().zip(labels.iter()).enumerate() {
        let bx = x + i as f32 * (bw + gap);
        fill_rr(pixmap, px(bx), px(bar_top), px(bw), px(bar_h), px(2.5), rgba(18, 14, 10, 255));
        stroke_rr(pixmap, px(bx), px(bar_top), px(bw), px(bar_h), px(2.5), px(0.65), rgba(92, 72, 46, 95));
        let lit_segs = (v * segs as f32).ceil().clamp(1.0, segs as f32) as usize;
        for j in 0..segs {
            let from_bot = segs - 1 - j;
            let on = from_bot < lit_segs;
            let sy = bar_top + 2.0 + j as f32 * (sh + sgap);
            let col = if from_bot >= 8 {
                if on { vermilion_on() } else { vermilion_dark() }
            } else if from_bot >= 5 {
                if on { rgba(232, 134, 58, 255) } else { rgba(56, 34, 18, 255) }
            } else if on {
                amber_glow()
            } else {
                rgba(48, 36, 20, 255)
            };
            fill_rr(pixmap, px(bx + 2.5), px(sy), px(bw - 5.0), px(sh), px(1.0), col);
            if on {
                draw_line(
                    pixmap,
                    px(bx + 4.0),
                    px(sy + 1.0),
                    px(bx + bw - 4.0),
                    px(sy + 1.0),
                    px(0.65),
                    rgba(255, 250, 232, 95),
                );
            }
        }
        draw_text(pixmap, FontFace::MonoBold, px(7.6), px(bx + bw * 0.5), px(bar_top + bar_h + 9.0), TextAlign::Center, muted_light(), 0.0, lbl);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_hysteresis_scope(
    pixmap: &mut Pixmap,
    s: f32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    gain: f32,
    bias: f32,
    hf: f32,
) {
    let px = |v: f32| v * s;
    fill_rr(pixmap, px(x), px(y), px(w), px(h), px(3.5), rgba(14, 11, 8, 255));
    // 4x4 phosphor oscilloscope graticule
    for i in 1..4 {
        let gx = x + w * (i as f32 / 4.0);
        let gy = y + h * (i as f32 / 4.0);
        draw_line(pixmap, px(gx), px(y + 6.0), px(gx), px(y + h - 6.0), px(0.55), rgba(112, 90, 56, 52));
        draw_line(pixmap, px(x + 6.0), px(gy), px(x + w - 6.0), px(gy), px(0.55), rgba(112, 90, 56, 52));
    }
    let cx = x + w * 0.5;
    let cy = y + h * 0.52;
    draw_line(pixmap, px(x + 10.0), px(cy), px(x + w - 10.0), px(cy), px(0.8), rgba(168, 134, 76, 98));
    draw_line(pixmap, px(cx), px(y + 10.0), px(cx), px(y + h - 10.0), px(0.8), rgba(168, 134, 76, 98));
    draw_text(pixmap, FontFace::MonoBold, px(7.0), px(x + 8.0), px(y + 9.0), TextAlign::Left, rgba(218, 198, 162, 185), px(0.6), "FLUX B-H LOOP");

    let amp_x = w * 0.38;
    let amp_y = h * 0.36;
    let sat = 1.2 + gain * 4.2;
    let width = 0.08 + (1.0 - bias) * 0.38;
    let mut pb = PathBuilder::new();
    let steps = 96;
    for i in 0..=steps {
        let th = (i as f32 / steps as f32) * 2.0 * PI;
        let drive_x = th.cos();
        let hyst = th.sin() * width;
        let yy = ((drive_x + hyst) * sat).tanh() / sat.tanh();
        let xx = cx + drive_x * amp_x;
        let py = cy - yy * amp_y;
        if i == 0 {
            pb.move_to(px(xx), px(py));
        } else {
            pb.line_to(px(xx), px(py));
        }
    }
    if let Some(p) = pb.finish() {
        let mut gp = Paint::default();
        gp.set_color(rgba(238, 186, 78, 74));
        gp.anti_alias = true;
        pixmap.stroke_path(&p, &gp, &Stroke { width: px(5.0), ..Stroke::default() }, Transform::identity(), None);
        let mut cp = Paint::default();
        cp.set_color(amber_glow());
        cp.anti_alias = true;
        pixmap.stroke_path(&p, &cp, &Stroke { width: px(2.0), ..Stroke::default() }, Transform::identity(), None);
    }
    // Ghost HF phase-lead loop
    if hf > 0.1 {
        let mut pb2 = PathBuilder::new();
        for i in 0..=steps {
            let th = (i as f32 / steps as f32) * 2.0 * PI;
            let dx = th.cos();
            let yy = ((dx + th.sin() * (width + hf * 0.14)) * (sat * 0.92)).tanh() / (sat * 0.92).tanh();
            let xx = cx + dx * amp_x * 0.94;
            let py = cy - yy * amp_y * 0.92;
            if i == 0 {
                pb2.move_to(px(xx), px(py));
            } else {
                pb2.line_to(px(xx), px(py));
            }
        }
        if let Some(p2) = pb2.finish() {
            let mut hp = Paint::default();
            hp.set_color(rgba(224, 108, 66, 138));
            hp.anti_alias = true;
            pixmap.stroke_path(&p2, &hp, &Stroke { width: px(1.25), ..Stroke::default() }, Transform::identity(), None);
        }
    }
    stroke_rr(pixmap, px(x), px(y), px(w), px(h), px(3.5), px(0.95), rgba(154, 122, 68, 138));
}

fn draw_vu_4led(pixmap: &mut Pixmap, s: f32, x: f32, y: f32, w: f32, h: f32, vu_db: f32) {
    let px = |v: f32| v * s;
    fill_rr(pixmap, px(x), px(y), px(w), px(h), px(3.5), rgba(14, 11, 8, 255));
    stroke_rr(pixmap, px(x), px(y), px(w), px(h), px(3.5), px(0.95), rgba(154, 122, 68, 138));
    draw_text(pixmap, FontFace::MonoBold, px(6.8), px(x + w * 0.5), px(y + 11.0), TextAlign::Center, brass_hi(), px(0.9), "VU");
    let marks = [
        (6.0, "+6", LedColor::Vermilion),
        (0.0, "0", LedColor::Amber),
        (-6.0, "-6", LedColor::Emerald),
        (-12.0, "-12", LedColor::Emerald),
    ];
    let avail = (h - 52.0).max(60.0);
    let gap = avail / 4.0;
    let start_y = y + 26.0 + gap * 0.25;
    for (i, &(thr, lbl, col)) in marks.iter().enumerate() {
        let my = start_y + i as f32 * gap;
        draw_led(pixmap, px(x + 21.0), px(my), px(4.4), col, vu_db >= thr - 0.5);
        draw_text(pixmap, FontFace::MonoBold, px(8.2), px(x + 34.0), px(my), TextAlign::Left, ivory_text(), px(0.35), lbl);
    }
    let py = y + h - 22.0;
    fill_rr(pixmap, px(x + 7.0), px(py), px(w - 14.0), px(15.0), px(2.5), obsidian_bay());
    stroke_rr(pixmap, px(x + 7.0), px(py), px(w - 14.0), px(15.0), px(2.5), px(0.75), brass_mid());
    draw_text(
        pixmap,
        FontFace::MonoBold,
        px(7.4),
        px(x + w * 0.5),
        px(py + 7.5),
        TextAlign::Center,
        amber_glow(),
        0.0,
        &format!("{vu_db:+.1} dB"),
    );
}
