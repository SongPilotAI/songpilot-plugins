//! Native embedded baseview + softbuffer window handler with mouse interactions.

use std::cell::RefCell;
use std::num::NonZeroU32;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use baseview::{
    Event, EventStatus, MouseButton, MouseCursor, MouseEvent, ScrollDelta, TimerHandle,
    WindowContext, WindowHandler, WindowSize,
};
use keyboard_types::Modifiers;
use tiny_skia::Pixmap;

use crate::bridge::{GuiParamEvent, PluginModel};
use crate::layout::WidgetSpec;
use crate::render::render_plugin;

struct DragState {
    param_id: u32,
    start_y: f64,
    start_val: f64,
    min: f64,
    max: f64,
    stepped: bool,
}

pub(crate) struct WindowLifecycle {
    visible: AtomicBool,
    closing: AtomicBool,
}

impl WindowLifecycle {
    pub(crate) fn new() -> Self {
        Self {
            visible: AtomicBool::new(false),
            closing: AtomicBool::new(false),
        }
    }

    pub(crate) fn is_visible(&self) -> bool {
        self.visible.load(Ordering::Acquire)
    }

    pub(crate) fn set_visible(&self, visible: bool) {
        self.visible.store(visible, Ordering::Release);
    }

    pub(crate) fn is_closing(&self) -> bool {
        self.closing.load(Ordering::Acquire)
    }

    pub(crate) fn request_close(&self) {
        self.closing.store(true, Ordering::Release);
    }
}

pub(crate) fn compute_render_scale(
    physical_w: u32,
    physical_h: u32,
    spec_w: u32,
    spec_h: u32,
) -> f64 {
    let sx = physical_w as f64 / spec_w.max(1) as f64;
    let sy = physical_h as f64 / spec_h.max(1) as f64;
    sx.min(sy).max(0.5)
}

struct HandlerInner {
    model: Arc<dyn PluginModel>,
    ctx: WindowContext,
    lifecycle: Arc<WindowLifecycle>,
    _timer: Option<TimerHandle>,
    pixmap: Option<Pixmap>,
    sb_ctx: Option<softbuffer::Context<baseview::PlatformHandle>>,
    sb_surface: Option<softbuffer::Surface<baseview::PlatformHandle, baseview::PlatformHandle>>,
    last_surface_size: (u32, u32),
    cursor_x: f64,
    cursor_y: f64,
    modifiers: Modifiers,
    drag: Option<DragState>,
    last_click: Option<(Instant, u32)>,
    last_meters_key: (u32, u32, u32),
    needs_redraw: bool,
}

pub struct MonumentWindowHandler {
    inner: RefCell<HandlerInner>,
}

impl MonumentWindowHandler {
    pub(crate) fn new(
        model: Arc<dyn PluginModel>,
        ctx: WindowContext,
        lifecycle: Arc<WindowLifecycle>,
    ) -> Self {
        let timer = ctx.create_timer(Duration::from_millis(33)).ok();
        Self {
            inner: RefCell::new(HandlerInner {
                model,
                ctx,
                lifecycle,
                _timer: timer,
                pixmap: None,
                sb_ctx: None,
                sb_surface: None,
                last_surface_size: (0, 0),
                cursor_x: 0.0,
                cursor_y: 0.0,
                modifiers: Modifiers::empty(),
                drag: None,
                last_click: None,
                last_meters_key: (0, 0, 0),
                needs_redraw: true,
            }),
        }
    }

    fn apply_param(inner: &mut HandlerInner, id: u32, raw_val: f64) {
        let clamped = inner.model.set_param(id, raw_val);
        inner.model.bridge().push_event(GuiParamEvent::Value(id, clamped));
        inner.needs_redraw = true;
        inner.ctx.request_redraw();
    }

    fn ensure_surface(inner: &mut HandlerInner, pw: u32, ph: u32) {
        if pw == 0 || ph == 0 {
            return;
        }
        if inner.sb_ctx.is_none() {
            let ph_handle = inner.ctx.platform_handle();
            if let Ok(sb_ctx) = softbuffer::Context::new(ph_handle.clone()) {
                if let Ok(surface) = softbuffer::Surface::new(&sb_ctx, ph_handle) {
                    inner.sb_ctx = Some(sb_ctx);
                    inner.sb_surface = Some(surface);
                }
            }
        }
        if inner.last_surface_size != (pw, ph) {
            if let Some(surface) = inner.sb_surface.as_mut() {
                if let (Some(nw), Some(nh)) = (NonZeroU32::new(pw), NonZeroU32::new(ph)) {
                    let _ = surface.resize(nw, nh);
                    inner.last_surface_size = (pw, ph);
                }
            }
        }
    }
}

impl WindowHandler for MonumentWindowHandler {
    fn draw(&self) -> Result<(), baseview::HandlerError> {
        let mut inner_guard = self.inner.borrow_mut();
        let inner = &mut *inner_guard;
        if inner.lifecycle.is_closing() || !inner.lifecycle.is_visible() {
            return Ok(());
        }
        let size = inner.ctx.size();
        let pw = size.physical.width;
        let ph = size.physical.height;
        if pw == 0 || ph == 0 {
            return Ok(());
        }

        let spec = inner.model.spec();
        let scale = compute_render_scale(pw, ph, spec.width, spec.height) as f32;

        let need_alloc = match &inner.pixmap {
            Some(pm) => pm.width() != pw || pm.height() != ph,
            None => true,
        };
        if need_alloc {
            inner.pixmap = Pixmap::new(pw, ph);
        }

        if let Some(pm) = inner.pixmap.as_mut() {
            render_plugin(inner.model.as_ref(), pm, scale);
        }
        inner.needs_redraw = false;

        Self::ensure_surface(inner, pw, ph);
        if let (Some(surface), Some(pm)) = (inner.sb_surface.as_mut(), inner.pixmap.as_ref()) {
            if let Ok(mut buf) = surface.buffer_mut() {
                let pixels = pm.pixels();
                let count = buf.len().min(pixels.len());
                for i in 0..count {
                    let p = pixels[i];
                    buf[i] = ((p.red() as u32) << 16)
                        | ((p.green() as u32) << 8)
                        | (p.blue() as u32);
                }
                let _ = buf.present();
            }
        }
        Ok(())
    }

    fn poll(&self) {
        let mut inner = self.inner.borrow_mut();
        if inner.lifecycle.is_closing() {
            inner.sb_surface = None;
            inner.sb_ctx = None;
            inner.ctx.request_close();
            return;
        }
        if !inner.lifecycle.is_visible() {
            return;
        }
        let dirty = inner.model.bridge().take_dirty();
        let m = inner.model.meters();
        let mkey = (
            (m.gr_db * 10.0).round() as u32,
            (m.out_rms_l * 200.0).round() as u32,
            (m.out_rms_r * 200.0).round() as u32,
        );
        if dirty || mkey != inner.last_meters_key || inner.needs_redraw {
            inner.last_meters_key = mkey;
            inner.needs_redraw = true;
            inner.ctx.request_redraw();
        }
    }

    fn on_timer(&self, _timer: &TimerHandle) {
        self.poll();
    }

    fn resized(&self, _new_size: WindowSize) -> Result<(), baseview::HandlerError> {
        let mut inner = self.inner.borrow_mut();
        inner.needs_redraw = true;
        inner.ctx.request_redraw();
        Ok(())
    }

    fn on_event(&self, event: Event) -> EventStatus {
        let mut inner = self.inner.borrow_mut();
        if matches!(event, Event::Mouse(_))
            && (!inner.lifecycle.is_visible() || inner.lifecycle.is_closing())
        {
            return EventStatus::Ignored;
        }
        let size = inner.ctx.size();
        let spec = inner.model.spec();
        let scale = compute_render_scale(
            size.physical.width,
            size.physical.height,
            spec.width,
            spec.height,
        );
        match event {
            Event::Mouse(MouseEvent::CursorMoved { position, modifiers }) => {
                inner.cursor_x = position.x / scale;
                inner.cursor_y = position.y / scale;
                inner.modifiers = modifiers;

                if let Some(drag) = inner.drag.as_ref() {
                    let dy = drag.start_y - inner.cursor_y;
                    let sensitivity = if modifiers.contains(Modifiers::SHIFT) {
                        0.0012
                    } else {
                        0.0055
                    };
                    let span = (drag.max - drag.min).max(1e-9);
                    let mut next = drag.start_val + dy * sensitivity * span;
                    if drag.stepped {
                        next = next.round();
                    }
                    let id = drag.param_id;
                    Self::apply_param(&mut inner, id, next);
                    return EventStatus::Captured;
                }

                let cursor = match inner.model.spec().hit_test(inner.cursor_x as f32, inner.cursor_y as f32) {
                    Some((_, WidgetSpec::Knob { .. })) => MouseCursor::NsResize,
                    Some((_, WidgetSpec::BatToggle { .. } | WidgetSpec::StepBank { .. } | WidgetSpec::FeelSpecsRocker { .. })) => {
                        MouseCursor::Hand
                    }
                    _ => MouseCursor::Default,
                };
                let _ = inner.ctx.set_mouse_cursor(cursor);
                EventStatus::Ignored
            }
            Event::Mouse(MouseEvent::ButtonPressed { button: MouseButton::Left, modifiers }) => {
                inner.modifiers = modifiers;
                let lx = inner.cursor_x as f32;
                let ly = inner.cursor_y as f32;
                let hit = inner.model.spec().hit_test(lx, ly);
                let Some((_, widget)) = hit else {
                    return EventStatus::Ignored;
                };
                match widget {
                    WidgetSpec::FeelSpecsRocker { .. } => {
                        let next_feel = !inner.model.display_mode_feel();
                        inner.model.set_display_mode_feel(next_feel);
                        inner.model.bridge().push_event(GuiParamEvent::Begin(0));
                        inner.model.bridge().push_event(GuiParamEvent::Value(0, if next_feel { 0.0 } else { 1.0 }));
                        inner.model.bridge().push_event(GuiParamEvent::End(0));
                        inner.needs_redraw = true;
                        inner.ctx.request_redraw();
                        EventStatus::Captured
                    }
                    WidgetSpec::BatToggle { param_id, positions, .. } => {
                        let cur = inner.model.get_param(param_id).round().max(0.0) as u32;
                        let next = (cur + 1) % positions.max(2);
                        inner.model.bridge().push_event(GuiParamEvent::Begin(param_id));
                        Self::apply_param(&mut inner, param_id, next as f64);
                        inner.model.bridge().push_event(GuiParamEvent::End(param_id));
                        EventStatus::Captured
                    }
                    WidgetSpec::StepBank { param_id, x, y, w, h, steps_specs, vertical, .. } => {
                        let n = steps_specs.len().max(1);
                        let body_y = y + 20.0;
                        let body_h = (h - 25.0).max(1.0);
                        let idx = if vertical {
                            (((ly - body_y) / body_h).clamp(0.0, 0.999) * n as f32) as usize
                        } else {
                            let body_x = x + 6.0;
                            let body_w = (w - 12.0).max(1.0);
                            (((lx - body_x) / body_w).clamp(0.0, 0.999) * n as f32) as usize
                        };
                        inner.model.bridge().push_event(GuiParamEvent::Begin(param_id));
                        Self::apply_param(&mut inner, param_id, idx as f64);
                        inner.model.bridge().push_event(GuiParamEvent::End(param_id));
                        EventStatus::Captured
                    }
                    WidgetSpec::Knob { param_id, .. } => {
                        let Some(meta) = inner.model.param_meta(param_id) else {
                            return EventStatus::Ignored;
                        };
                        // Double-click resets knob to default
                        let now = Instant::now();
                        if let Some((prev_t, prev_id)) = inner.last_click {
                            if prev_id == param_id && now.duration_since(prev_t) <= Duration::from_millis(320) {
                                inner.last_click = None;
                                inner.model.bridge().push_event(GuiParamEvent::Begin(param_id));
                                Self::apply_param(&mut inner, param_id, meta.default);
                                inner.model.bridge().push_event(GuiParamEvent::End(param_id));
                                return EventStatus::Captured;
                            }
                        }
                        inner.last_click = Some((now, param_id));
                        let cur = inner.model.get_param(param_id);
                        inner.model.bridge().push_event(GuiParamEvent::Begin(param_id));
                        inner.drag = Some(DragState {
                            param_id,
                            start_y: inner.cursor_y,
                            start_val: cur,
                            min: meta.min,
                            max: meta.max,
                            stepped: meta.stepped,
                        });
                        EventStatus::Captured
                    }
                    _ => EventStatus::Ignored,
                }
            }
            Event::Mouse(MouseEvent::ButtonReleased { button: MouseButton::Left, .. }) => {
                if let Some(drag) = inner.drag.take() {
                    inner.model.bridge().push_event(GuiParamEvent::End(drag.param_id));
                    return EventStatus::Captured;
                }
                EventStatus::Ignored
            }
            Event::Mouse(MouseEvent::WheelScrolled { delta, modifiers }) => {
                let lx = inner.cursor_x as f32;
                let ly = inner.cursor_y as f32;
                let Some((_, WidgetSpec::Knob { param_id, .. })) = inner.model.spec().hit_test(lx, ly) else {
                    return EventStatus::Ignored;
                };
                let Some(meta) = inner.model.param_meta(param_id) else {
                    return EventStatus::Ignored;
                };
                let dy = match delta {
                    ScrollDelta::Lines { y, .. } => y,
                    ScrollDelta::Pixels { y, .. } => y / 40.0,
                };
                if dy.abs() < 1e-4 {
                    return EventStatus::Ignored;
                }
                let step = if meta.stepped {
                    if dy > 0.0 { 1.0 } else { -1.0 }
                } else {
                    let frac = if modifiers.contains(Modifiers::SHIFT) { 0.01 } else { 0.04 };
                    (dy as f64) * frac * (meta.max - meta.min)
                };
                let cur = inner.model.get_param(param_id);
                inner.model.bridge().push_event(GuiParamEvent::Begin(param_id));
                Self::apply_param(&mut inner, param_id, cur + step);
                inner.model.bridge().push_event(GuiParamEvent::End(param_id));
                EventStatus::Captured
            }
            _ => EventStatus::Ignored,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins_ui::PANIC_ATTACK_SPEC;

    #[test]
    fn compute_render_scale_matches_physical_canvas() {
        assert!((compute_render_scale(980, 500, 980, 500) - 1.0).abs() < 1e-9);
        assert!((compute_render_scale(1960, 1000, 980, 500) - 2.0).abs() < 1e-9);
        assert!((compute_render_scale(1470, 750, 980, 500) - 1.5).abs() < 1e-9);
        assert!((compute_render_scale(1960, 1200, 980, 500) - 2.0).abs() < 1e-9);
        assert!((compute_render_scale(1000, 1000, 980, 500) - (1000.0 / 980.0)).abs() < 1e-9);
        assert!((compute_render_scale(100, 50, 980, 500) - 0.5).abs() < 1e-9);
    }

    #[test]
    fn hit_test_uses_render_scale_at_1x_and_2x() {
        let spec = &PANIC_ATTACK_SPEC;
        let expected_widgets: &[(f64, f64, Option<u32>, &str)] = &[
            (90.0, 384.0, Some(7), "SUB SAFE toggle"),
            (174.0, 384.0, Some(8), "6K EDGE toggle"),
            (258.0, 384.0, Some(9), "TRIM LOW toggle"),
            (750.0, 384.0, Some(11), "CRUSH toggle"),
            (862.0, 384.0, Some(1), "POWER toggle"),
            (490.0, 316.0, Some(2), "PANIC LADDER step bank"),
            (806.0, 276.0, Some(10), "COLOR step bank"),
            (106.0, 164.0, Some(3), "PUSH knob"),
        ];

        for &(pw, ph) in &[(spec.width, spec.height), (spec.width * 2, spec.height * 2)] {
            let scale = compute_render_scale(pw, ph, spec.width, spec.height);
            for &(lx, ly, expected_id, label) in expected_widgets {
                let px = lx * scale;
                let py = ly * scale;
                let hit = spec.hit_test((px / scale) as f32, (py / scale) as f32);
                let got_id = hit.and_then(|(_, w)| match w {
                    WidgetSpec::BatToggle { param_id, .. }
                    | WidgetSpec::StepBank { param_id, .. }
                    | WidgetSpec::Knob { param_id, .. } => Some(param_id),
                    _ => None,
                });
                assert_eq!(got_id, expected_id, "{label} failed at {pw}x{ph}");
            }

            let rx = 490.0 * scale;
            let ry = 108.0 * scale;
            let rocker = spec.hit_test((rx / scale) as f32, (ry / scale) as f32);
            assert!(
                matches!(rocker, Some((_, WidgetSpec::FeelSpecsRocker { .. }))),
                "FeelSpecsRocker failed at {pw}x{ph}"
            );
        }

        // Regression: at 1x physical canvas, halving mouse coordinates (scale_factor=2.0) misses toggles.
        assert!(spec.hit_test(90.0 / 2.0, 384.0 / 2.0).is_none());
    }

    #[test]
    fn window_lifecycle_transitions() {
        let lc = WindowLifecycle::new();
        assert!(!lc.is_visible());
        assert!(!lc.is_closing());
        lc.set_visible(true);
        assert!(lc.is_visible());
        assert!(!lc.is_closing());
        lc.set_visible(false);
        assert!(!lc.is_visible());
        lc.request_close();
        assert!(lc.is_closing());
    }
}
