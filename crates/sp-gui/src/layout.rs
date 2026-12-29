//! Declarative hardware control primitives and faceplate specifications.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LedColor {
    Emerald,
    Amber,
    Vermilion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnobStyle {
    Standard,
    Hero,
    Mini,
    Bipolar,
}

#[derive(Clone, Copy, Debug)]
pub struct SectionBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub title_feel: &'static str,
    pub title_specs: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub enum HeroKind {
    EqScope {
        min_db: f32,
        max_db: f32,
    },
    VuMeter {
        show_led_ladder: bool,
        show_thd_leds: bool,
        ratio_param_id: Option<u32>,
        crimson_ratio_idx: Option<u32>,
        meter_label: &'static str,
    },
    DualTubesVu {
        limit_param_id: u32,
    },
    DualTubesHarmonic {
        drive_param_id: u32,
        bias_param_id: u32,
        overdrive_param_id: u32,
    },
    TapeHysteresisVu {
        gain_param_id: u32,
        bias_param_id: u32,
        hf_param_id: u32,
    },
    HeavyCreamBay {
        min_db: f32,
        max_db: f32,
    },
}

#[derive(Clone, Copy, Debug)]
pub enum WidgetSpec {
    Knob {
        param_id: u32,
        label_feel: &'static str,
        label_specs: &'static str,
        cx: f32,
        cy: f32,
        radius: f32,
        ticks: &'static [&'static str],
        ticks_feel: &'static [&'static str],
        style: KnobStyle,
        zero_center: bool,
    },
    BatToggle {
        param_id: u32,
        label_feel: &'static str,
        label_specs: &'static str,
        cx: f32,
        cy: f32,
        positions: u32,
        pos_labels_feel: &'static [&'static str],
        pos_labels_specs: &'static [&'static str],
        led_color: LedColor,
        /// Optional bypass behavior: highlight vermilion when value >= 0.5
        invert_led: bool,
    },
    StepBank {
        param_id: u32,
        title_feel: &'static str,
        title_specs: &'static str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        steps_feel: &'static [&'static str],
        steps_specs: &'static [&'static str],
        accent_last_crimson: bool,
        vertical: bool,
    },
    HeroScope {
        kind: HeroKind,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    },
    FeelSpecsRocker {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    },
    Medallion {
        cx: f32,
        cy: f32,
        r: f32,
    },
    StatusBadge {
        label_feel: &'static str,
        label_specs: &'static str,
        sub_feel: &'static str,
        sub_specs: &'static str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        param_id: Option<u32>,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct PluginGuiSpec {
    pub slug: &'static str,
    pub name: &'static str,
    pub code: &'static str,
    pub subtitle_feel: &'static str,
    pub subtitle_specs: &'static str,
    pub footer_tag: &'static str,
    pub width: u32,
    pub height: u32,
    pub sections: &'static [SectionBox],
    pub widgets: &'static [WidgetSpec],
}

impl PluginGuiSpec {
    pub fn hit_test(&self, lx: f32, ly: f32) -> Option<(usize, WidgetSpec)> {
        for (idx, w) in self.widgets.iter().enumerate() {
            let hit = match *w {
                WidgetSpec::Knob { cx, cy, radius, .. } => {
                    let dx = lx - cx;
                    let dy = ly - cy;
                    dx * dx + dy * dy <= (radius + 14.0) * (radius + 14.0)
                }
                WidgetSpec::BatToggle { cx, cy, .. } => {
                    (lx - cx).abs() <= 30.0 && (ly - cy).abs() <= 32.0
                }
                WidgetSpec::StepBank { x, y, w, h, .. } => {
                    lx >= x && lx <= x + w && ly >= y && ly <= y + h
                }
                WidgetSpec::FeelSpecsRocker { x, y, w, h } => {
                    lx >= x && lx <= x + w && ly >= y && ly <= y + h
                }
                _ => false,
            };
            if hit {
                return Some((idx, *w));
            }
        }
        None
    }
}
