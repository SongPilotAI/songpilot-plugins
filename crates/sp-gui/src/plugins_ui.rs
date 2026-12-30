//! Carefully proportioned Monument Champagne layouts for all 11 SongPilot plugins.
//! Every parameter ID matches its plugin crate's `src/params.rs` exactly.

use crate::layout::{HeroKind, KnobStyle, LedColor, PluginGuiSpec, SectionBox, WidgetSpec};

// ---- 1. Passive Aggressive (PA-4P): 4-band parallel passive tube mastering EQ (1020 x 560) ----
const PA_SECS: &[SectionBox] = &[
    SectionBox { x: 34.0, y: 70.0, w: 176.0, h: 446.0, title_feel: "LOW WEIGHT", title_specs: "BAND 1" },
    SectionBox { x: 218.0, y: 70.0, w: 176.0, h: 446.0, title_feel: "LOW BODY", title_specs: "BAND 2" },
    SectionBox { x: 402.0, y: 70.0, w: 216.0, h: 446.0, title_feel: "MASTER", title_specs: "MASTER & SCOPE" },
    SectionBox { x: 626.0, y: 70.0, w: 176.0, h: 446.0, title_feel: "PRESENCE", title_specs: "BAND 3" },
    SectionBox { x: 810.0, y: 70.0, w: 176.0, h: 446.0, title_feel: "AIR & SILK", title_specs: "BAND 4" },
];

macro_rules! pa_band_toggle_mode {
    ($bx:expr, $id:expr) => {
        WidgetSpec::BatToggle {
            param_id: $id,
            label_feel: "ACTION",
            label_specs: "MODE",
            cx: $bx + 50.0,
            cy: 128.0,
            positions: 3,
            pos_labels_feel: &["OFF", "MORE", "LESS"],
            pos_labels_specs: &["OFF", "BOOST", "CUT"],
            led_color: LedColor::Emerald,
            invert_led: false,
        }
    };
}

macro_rules! pa_band_toggle_shape {
    ($bx:expr, $id:expr) => {
        WidgetSpec::BatToggle {
            param_id: $id + 1,
            label_feel: "SHAPE",
            label_specs: "CURVE",
            cx: $bx + 126.0,
            cy: 128.0,
            positions: 2,
            pos_labels_feel: &["BROAD", "FOCUS"],
            pos_labels_specs: &["SHELF", "BELL"],
            led_color: LedColor::Amber,
            invert_led: false,
        }
    };
}

macro_rules! pa_band_knob_gain {
    ($bx:expr, $id:expr) => {
        WidgetSpec::Knob {
            param_id: $id + 3,
            label_feel: "AMOUNT",
            label_specs: "GAIN",
            cx: $bx + 88.0,
            cy: 222.0,
            radius: 28.0,
            ticks: &["0", "5", "10"],
            ticks_feel: &["SOFT", "MID", "DEEP"],
            style: KnobStyle::Hero,
            zero_center: false,
        }
    };
}

macro_rules! pa_band_knob_bw {
    ($bx:expr, $id:expr) => {
        WidgetSpec::Knob {
            param_id: $id + 4,
            label_feel: "SPREAD",
            label_specs: "BANDWIDTH",
            cx: $bx + 88.0,
            cy: 332.0,
            radius: 24.0,
            ticks: &["W", "N"],
            ticks_feel: &["WIDE", "TIGHT"],
            style: KnobStyle::Standard,
            zero_center: false,
        }
    };
}

macro_rules! pa_band_knob_freq {
    ($bx:expr, $id:expr) => {
        WidgetSpec::Knob {
            param_id: $id + 2,
            label_feel: "RANGE",
            label_specs: "FREQUENCY",
            cx: $bx + 88.0,
            cy: 438.0,
            radius: 26.0,
            ticks: &[],
            ticks_feel: &[],
            style: KnobStyle::Standard,
            zero_center: false,
        }
    };
}

const PA_WIDGETS: &[WidgetSpec] = &[
    pa_band_toggle_mode!(34.0, 100),
    pa_band_toggle_shape!(34.0, 100),
    pa_band_knob_gain!(34.0, 100),
    pa_band_knob_bw!(34.0, 100),
    pa_band_knob_freq!(34.0, 100),
    pa_band_toggle_mode!(218.0, 110),
    pa_band_toggle_shape!(218.0, 110),
    pa_band_knob_gain!(218.0, 110),
    pa_band_knob_bw!(218.0, 110),
    pa_band_knob_freq!(218.0, 110),
    // Center Master Citadel
    WidgetSpec::FeelSpecsRocker { x: 430.0, y: 94.0, w: 160.0, h: 28.0 },
    WidgetSpec::HeroScope { kind: HeroKind::EqScope { min_db: -18.0, max_db: 18.0 }, x: 414.0, y: 132.0, w: 192.0, h: 100.0 },
    // ---- 1. Passive Aggressive (PA-4P) center citadel spacing ----
    WidgetSpec::Knob {
        param_id: 3, label_feel: "WARMTH", label_specs: "TUBE DRIVE",
        cx: 460.0, cy: 294.0, radius: 22.0, ticks: &[], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 4, label_feel: "OUTPUT", label_specs: "GAIN TRIM",
        cx: 560.0, cy: 294.0, radius: 22.0, ticks: &["-12", "0", "+12"], ticks_feel: &[],
        style: KnobStyle::Bipolar, zero_center: true,
    },
    WidgetSpec::Knob {
        param_id: 5, label_feel: "SUB CUT", label_specs: "HPF",
        cx: 460.0, cy: 388.0, radius: 19.0, ticks: &[], ticks_feel: &[],
        style: KnobStyle::Mini, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 6, label_feel: "TOP CUT", label_specs: "LPF",
        cx: 560.0, cy: 388.0, radius: 19.0, ticks: &[], ticks_feel: &[],
        style: KnobStyle::Mini, zero_center: false,
    },
    WidgetSpec::BatToggle {
        param_id: 1, label_feel: "TONE", label_specs: "VOICING",
        cx: 452.0, cy: 472.0, positions: 2,
        pos_labels_feel: &["WIDE", "STD"], pos_labels_specs: &["MAST", "STD"],
        led_color: LedColor::Amber, invert_led: false,
    },
    WidgetSpec::Medallion { cx: 510.0, cy: 472.0, r: 24.0 },
    WidgetSpec::BatToggle {
        param_id: 2, label_feel: "POWER", label_specs: "BYPASS",
        cx: 568.0, cy: 472.0, positions: 2,
        pos_labels_feel: &["IN", "BYP"], pos_labels_specs: &["IN", "BYP"],
        led_color: LedColor::Emerald, invert_led: true,
    },
    pa_band_toggle_mode!(626.0, 120),
    pa_band_toggle_shape!(626.0, 120),
    pa_band_knob_gain!(626.0, 120),
    pa_band_knob_bw!(626.0, 120),
    pa_band_knob_freq!(626.0, 120),
    pa_band_toggle_mode!(810.0, 130),
    pa_band_toggle_shape!(810.0, 130),
    pa_band_knob_gain!(810.0, 130),
    pa_band_knob_bw!(810.0, 130),
    pa_band_knob_freq!(810.0, 130),
];

pub static PASSIVE_AGGRESSIVE_SPEC: PluginGuiSpec = PluginGuiSpec {
    slug: "passive-aggressive",
    name: "Passive Aggressive",
    code: "PA-4P",
    subtitle_feel: "Parallel Passive Tube Mastering Equalizer",
    subtitle_specs: "4-Band Parallel Passive Tube Mastering EQ  |  4x Oversampled",
    footer_tag: "PARALLEL RLC TOPOLOGY  |  4X OS TUBE STAGE  |  PA-4P",
    width: 1020,
    height: 560,
    sections: PA_SECS,
    widgets: PA_WIDGETS,
};

// ---- 2. Panic Attack (PK-1N): Fast VCA/opto compressor (980 x 500) ----
const PK_SECS: &[SectionBox] = &[
    SectionBox { x: 34.0, y: 70.0, w: 280.0, h: 386.0, title_feel: "ENERGY", title_specs: "INPUT & LEVEL" },
    SectionBox { x: 322.0, y: 70.0, w: 336.0, h: 386.0, title_feel: "METER & MOOD", title_specs: "GR METER & RATIO" },
    SectionBox { x: 666.0, y: 70.0, w: 280.0, h: 386.0, title_feel: "TIMING", title_specs: "ENVELOPE & COLOR" },
];

const PK_WIDGETS: &[WidgetSpec] = &[
    // Left Wing
    WidgetSpec::Knob {
        param_id: 3, label_feel: "PUSH", label_specs: "INPUT",
        cx: 106.0, cy: 164.0, radius: 32.0, ticks: &["0", "5", "10"], ticks_feel: &[],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 4, label_feel: "LEVEL", label_specs: "OUTPUT",
        cx: 242.0, cy: 164.0, radius: 32.0, ticks: &["0", "5", "10"], ticks_feel: &[],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 12, label_feel: "BLEND", label_specs: "MIX",
        cx: 174.0, cy: 274.0, radius: 24.0, ticks: &["0%", "100%"], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::BatToggle {
        param_id: 7, label_feel: "SUB SAFE", label_specs: "DET HPF",
        cx: 90.0, cy: 384.0, positions: 2,
        pos_labels_feel: &["OFF", "ON"], pos_labels_specs: &["OFF", "HPF"],
        led_color: LedColor::Amber, invert_led: false,
    },
    WidgetSpec::BatToggle {
        param_id: 8, label_feel: "6K EDGE", label_specs: "DET EMPH",
        cx: 174.0, cy: 384.0, positions: 2,
        pos_labels_feel: &["FLAT", "EMPH"], pos_labels_specs: &["OFF", "6K"],
        led_color: LedColor::Amber, invert_led: false,
    },
    WidgetSpec::BatToggle {
        param_id: 9, label_feel: "TRIM LOW", label_specs: "AUD HPF",
        cx: 258.0, cy: 384.0, positions: 2,
        pos_labels_feel: &["FULL", "CUT"], pos_labels_specs: &["OFF", "HPF"],
        led_color: LedColor::Emerald, invert_led: false,
    },
    // Center Bay
    WidgetSpec::FeelSpecsRocker { x: 406.0, y: 94.0, w: 168.0, h: 28.0 },
    WidgetSpec::HeroScope {
        kind: HeroKind::VuMeter {
            show_led_ladder: true,
            show_thd_leds: true,
            ratio_param_id: Some(2),
            crimson_ratio_idx: Some(7),
            meter_label: "GAIN RED.",
        },
        x: 334.0, y: 132.0, w: 312.0, h: 136.0,
    },
    WidgetSpec::StepBank {
        param_id: 2, title_feel: "PANIC LADDER", title_specs: "RATIO",
        x: 334.0, y: 280.0, w: 312.0, h: 72.0,
        steps_feel: &["FINE", "MILD", "UNEASY", "TENSE", "STRESS", "OPTO", "SPIRAL", "PANIC"],
        steps_specs: &["1:1", "2:1", "3:1", "4:1", "6:1", "10:1", "20:1", "NUKE"],
        accent_last_crimson: true, vertical: false,
    },
    WidgetSpec::StatusBadge {
        label_feel: "VCA / OPTO", label_specs: "DETECTOR",
        sub_feel: "FAST KNEE", sub_specs: "FEEDBACK",
        x: 336.0, y: 378.0, w: 118.0, h: 42.0, param_id: None,
    },
    WidgetSpec::Medallion { cx: 490.0, cy: 399.0, r: 25.0 },
    WidgetSpec::StatusBadge {
        label_feel: "HARMONIC", label_specs: "DIST STAGE",
        sub_feel: "WARM / BITE", sub_specs: "CLEAN / D2 / D3",
        x: 526.0, y: 378.0, w: 118.0, h: 42.0, param_id: None,
    },
    // Right Wing
    WidgetSpec::Knob {
        param_id: 5, label_feel: "PUNCH", label_specs: "ATTACK",
        cx: 738.0, cy: 164.0, radius: 32.0, ticks: &["0", "5", "10"], ticks_feel: &[],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 6, label_feel: "LET GO", label_specs: "RELEASE",
        cx: 874.0, cy: 164.0, radius: 32.0, ticks: &["0", "5", "10"], ticks_feel: &[],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::StepBank {
        param_id: 10, title_feel: "COLOR", title_specs: "DISTORTION",
        x: 686.0, y: 242.0, w: 240.0, h: 68.0,
        steps_feel: &["PURE", "WARM", "BITE"],
        steps_specs: &["CLEAN", "DIST 2", "DIST 3"],
        accent_last_crimson: false, vertical: false,
    },
    WidgetSpec::BatToggle {
        param_id: 11, label_feel: "CRUSH", label_specs: "ALL-IN",
        cx: 750.0, cy: 384.0, positions: 2,
        pos_labels_feel: &["NORM", "CRUSH"], pos_labels_specs: &["OFF", "ON"],
        led_color: LedColor::Vermilion, invert_led: false,
    },
    WidgetSpec::BatToggle {
        param_id: 1, label_feel: "POWER", label_specs: "BYPASS",
        cx: 862.0, cy: 384.0, positions: 2,
        pos_labels_feel: &["IN", "BYP"], pos_labels_specs: &["IN", "BYP"],
        led_color: LedColor::Emerald, invert_led: true,
    },
];

pub static PANIC_ATTACK_SPEC: PluginGuiSpec = PluginGuiSpec {
    slug: "panic-attack",
    name: "Panic Attack",
    code: "PK-1N",
    subtitle_feel: "Fast VCA / Opto Vocal & Drum Compressor",
    subtitle_specs: "VCA / Opto Compressor  |  Harmonic Modes & All-In Crush",
    footer_tag: "FAST FEEDBACK DYNAMICS  |  SWITCHABLE HARMONICS  |  PK-1N",
    width: 980,
    height: 500,
    sections: PK_SECS,
    widgets: PK_WIDGETS,
};

// ---- 3. Uncultured (UC-2T): Dual-channel all-tube harmonic saturator (980 x 500) ----
const UC_SECS: &[SectionBox] = &[
    SectionBox { x: 34.0, y: 70.0, w: 280.0, h: 386.0, title_feel: "HEAT", title_specs: "VOICING & DRIVE" },
    SectionBox { x: 322.0, y: 70.0, w: 336.0, h: 386.0, title_feel: "GLOW & BITE", title_specs: "TUBES & HARMONICS" },
    SectionBox { x: 666.0, y: 70.0, w: 280.0, h: 386.0, title_feel: "TONE", title_specs: "OUTPUT & FILTER" },
];

const UC_WIDGETS: &[WidgetSpec] = &[
    WidgetSpec::StepBank {
        param_id: 2, title_feel: "CHARACTER", title_specs: "VOICING",
        x: 52.0, y: 98.0, w: 244.0, h: 72.0,
        steps_feel: &["SMOOTH", "CRUNCH", "RAW"],
        steps_specs: &["TRIODE", "P1", "P2"],
        accent_last_crimson: true, vertical: false,
    },
    WidgetSpec::Knob {
        param_id: 3, label_feel: "FILTH", label_specs: "DRIVE",
        cx: 108.0, cy: 256.0, radius: 32.0, ticks: &["0", "5", "10"], ticks_feel: &[],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 4, label_feel: "HUNGER", label_specs: "BIAS",
        cx: 240.0, cy: 256.0, radius: 32.0, ticks: &["0", "5", "10"], ticks_feel: &[],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::BatToggle {
        param_id: 8, label_feel: "ROAR", label_specs: "OVERDRIVE",
        cx: 174.0, cy: 384.0, positions: 2,
        pos_labels_feel: &["NORM", "OD ON"], pos_labels_specs: &["OFF", "ON"],
        led_color: LedColor::Vermilion, invert_led: false,
    },
    // Center
    WidgetSpec::FeelSpecsRocker { x: 406.0, y: 94.0, w: 168.0, h: 28.0 },
    WidgetSpec::HeroScope {
        kind: HeroKind::DualTubesHarmonic { drive_param_id: 3, bias_param_id: 4, overdrive_param_id: 8 },
        x: 334.0, y: 136.0, w: 312.0, h: 210.0,
    },
    WidgetSpec::StatusBadge {
        label_feel: "TRIODE / PENT", label_specs: "STAGE TOPO",
        sub_feel: "4X OVERSAMPLED", sub_specs: "ALL-TUBE MODEL",
        x: 336.0, y: 392.0, w: 118.0, h: 40.0, param_id: None,
    },
    WidgetSpec::Medallion { cx: 490.0, cy: 412.0, r: 24.0 },
    WidgetSpec::StatusBadge {
        label_feel: "LIVE BIAS", label_specs: "GRID CURRENT",
        sub_feel: "STARVED-OVERFED", sub_specs: "0.12 - 0.92 mA",
        x: 526.0, y: 392.0, w: 118.0, h: 40.0, param_id: None,
    },
    // Right Wing
    WidgetSpec::Knob {
        param_id: 5, label_feel: "LEVEL", label_specs: "OUTPUT",
        cx: 738.0, cy: 176.0, radius: 32.0, ticks: &["0", "5", "10"], ticks_feel: &[],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 9, label_feel: "BLEND", label_specs: "MIX",
        cx: 874.0, cy: 176.0, radius: 28.0, ticks: &["0%", "100%"], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::BatToggle {
        param_id: 6, label_feel: "SPARKLE", label_specs: "PRESENCE",
        cx: 726.0, cy: 332.0, positions: 3,
        pos_labels_feel: &["FLAT", "AIR", "BITE"], pos_labels_specs: &["OFF", "HIGH", "MID"],
        led_color: LedColor::Amber, invert_led: false,
    },
    WidgetSpec::BatToggle {
        param_id: 7, label_feel: "SOFT TOP", label_specs: "LPF",
        cx: 806.0, cy: 332.0, positions: 2,
        pos_labels_feel: &["OPEN", "SOFT"], pos_labels_specs: &["OFF", "IN"],
        led_color: LedColor::Amber, invert_led: false,
    },
    WidgetSpec::BatToggle {
        param_id: 1, label_feel: "POWER", label_specs: "BYPASS",
        cx: 886.0, cy: 332.0, positions: 2,
        pos_labels_feel: &["IN", "BYP"], pos_labels_specs: &["IN", "BYP"],
        led_color: LedColor::Emerald, invert_led: true,
    },
];

pub static UNCULTURED_SPEC: PluginGuiSpec = PluginGuiSpec {
    slug: "uncultured",
    name: "Uncultured",
    code: "UC-2T",
    subtitle_feel: "All-Tube Harmonic Saturator",
    subtitle_specs: "Dual-Channel Triode / Pentode Saturator  |  4x OS",
    footer_tag: "ALL-TUBE HARMONICS  |  BIAS & OVERDRIVE  |  UC-2T",
    width: 980,
    height: 500,
    sections: UC_SECS,
    widgets: UC_WIDGETS,
};

// ---- 4. Red Tape (RT-MB): Magnetic tape bias saturator (980 x 476) ----
const RT_SECS: &[SectionBox] = &[
    SectionBox { x: 34.0, y: 70.0, w: 280.0, h: 362.0, title_feel: "MAGNETIZE", title_specs: "GAIN & BIAS" },
    SectionBox { x: 322.0, y: 70.0, w: 336.0, h: 362.0, title_feel: "HYSTERESIS", title_specs: "B-H LOOP & VU" },
    SectionBox { x: 666.0, y: 70.0, w: 280.0, h: 362.0, title_feel: "PRINT", title_specs: "HF & OUTPUT" },
];

const RT_WIDGETS: &[WidgetSpec] = &[
    WidgetSpec::Knob {
        param_id: 2, label_feel: "THICKNESS", label_specs: "GAIN",
        cx: 108.0, cy: 184.0, radius: 34.0, ticks: &["-20", "0", "+20"], ticks_feel: &["CLEAN", "THICK", "MELT"],
        style: KnobStyle::Bipolar, zero_center: true,
    },
    WidgetSpec::Knob {
        param_id: 3, label_feel: "TAPE FEEL", label_specs: "BIAS",
        cx: 242.0, cy: 184.0, radius: 34.0, ticks: &["-4", "0", "+6"], ticks_feel: &["GRIT", "BAL", "GLOSS"],
        style: KnobStyle::Bipolar, zero_center: true,
    },
    WidgetSpec::StatusBadge {
        label_feel: "AUTO TRIM", label_specs: "COMPENSATION",
        sub_feel: "LEVEL MATCHED", sub_specs: "GAIN-LINKED",
        x: 68.0, y: 318.0, w: 212.0, h: 42.0, param_id: None,
    },
    // Center
    WidgetSpec::FeelSpecsRocker { x: 406.0, y: 94.0, w: 168.0, h: 28.0 },
    WidgetSpec::HeroScope {
        kind: HeroKind::TapeHysteresisVu { gain_param_id: 2, bias_param_id: 3, hf_param_id: 4 },
        x: 334.0, y: 136.0, w: 312.0, h: 176.0,
    },
    WidgetSpec::StatusBadge {
        label_feel: "FLUX MODEL", label_specs: "HYSTERESIS",
        sub_feel: "CORE SAT.", sub_specs: "MAGNETIC LOOP",
        x: 336.0, y: 354.0, w: 118.0, h: 40.0, param_id: None,
    },
    WidgetSpec::Medallion { cx: 490.0, cy: 374.0, r: 24.0 },
    WidgetSpec::StatusBadge {
        label_feel: "AC BIAS", label_specs: "OVERSAMPLING",
        sub_feel: "4X INTERNAL", sub_specs: "4X LINEAR PH.",
        x: 526.0, y: 354.0, w: 118.0, h: 40.0, param_id: None,
    },
    // Right
    WidgetSpec::Knob {
        param_id: 4, label_feel: "SPARKLE", label_specs: "HF EMPH",
        cx: 738.0, cy: 184.0, radius: 34.0, ticks: &["0", "4", "8"], ticks_feel: &["DARK", "OPEN", "AIR"],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 5, label_feel: "LEVEL", label_specs: "OUTPUT",
        cx: 874.0, cy: 184.0, radius: 34.0, ticks: &["0", "8", "16"], ticks_feel: &["QUIET", "UNITY", "HOT"],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 6, label_feel: "BLEND", label_specs: "MIX",
        cx: 748.0, cy: 332.0, radius: 24.0, ticks: &["0%", "100%"], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::BatToggle {
        param_id: 1, label_feel: "POWER", label_specs: "BYPASS",
        cx: 866.0, cy: 332.0, positions: 2,
        pos_labels_feel: &["IN", "BYP"], pos_labels_specs: &["IN", "BYP"],
        led_color: LedColor::Emerald, invert_led: true,
    },
];

pub static RED_TAPE_SPEC: PluginGuiSpec = PluginGuiSpec {
    slug: "red-tape",
    name: "Red Tape",
    code: "RT-MB",
    subtitle_feel: "Tape Bias Machine",
    subtitle_specs: "Magnetic Tape Saturator  |  AC Bias & 4x Hysteresis",
    footer_tag: "MAGNETIC FLUX HYSTERESIS  |  4X OVERSAMPLED  |  RT-MB",
    width: 980,
    height: 476,
    sections: RT_SECS,
    widgets: RT_WIDGETS,
};

// ---- 5. Dead Weight (DW-3L): 3-band passive inductor mastering EQ (980 x 476) ----
const DW_SECS: &[SectionBox] = &[
    SectionBox { x: 34.0, y: 70.0, w: 210.0, h: 362.0, title_feel: "WEIGHT", title_specs: "LOW SHELF" },
    SectionBox { x: 252.0, y: 70.0, w: 476.0, h: 362.0, title_feel: "FOCUS & CONTOUR", title_specs: "MID & RESPONSE" },
    SectionBox { x: 736.0, y: 70.0, w: 210.0, h: 362.0, title_feel: "POLISH", title_specs: "HIGH SHELF" },
];

const DW_WIDGETS: &[WidgetSpec] = &[
    WidgetSpec::Knob {
        param_id: 2, label_feel: "LOW", label_specs: "LOW SHELF",
        cx: 139.0, cy: 238.0, radius: 44.0, ticks: &["-15", "0", "+15"], ticks_feel: &["THIN", "FLAT", "MASSIVE"],
        style: KnobStyle::Bipolar, zero_center: true,
    },
    WidgetSpec::FeelSpecsRocker { x: 406.0, y: 94.0, w: 168.0, h: 28.0 },
    WidgetSpec::HeroScope {
        kind: HeroKind::EqScope { min_db: -15.0, max_db: 15.0 },
        x: 266.0, y: 132.0, w: 448.0, h: 122.0,
    },
    WidgetSpec::Knob {
        param_id: 3, label_feel: "PRESENCE", label_specs: "MID GAIN",
        cx: 326.0, cy: 328.0, radius: 28.0, ticks: &["-8", "0", "+8"], ticks_feel: &[],
        style: KnobStyle::Bipolar, zero_center: true,
    },
    WidgetSpec::BatToggle {
        param_id: 5, label_feel: "SOFT TOP", label_specs: "HIGH CUT",
        cx: 416.0, cy: 300.0, positions: 2,
        pos_labels_feel: &["OPEN", "SOFT"], pos_labels_specs: &["OFF", "LPF"],
        led_color: LedColor::Amber, invert_led: false,
    },
    WidgetSpec::Knob {
        param_id: 8, label_feel: "BLEND", label_specs: "MIX",
        cx: 416.0, cy: 382.0, radius: 18.0, ticks: &[], ticks_feel: &[],
        style: KnobStyle::Mini, zero_center: false,
    },
    WidgetSpec::Medallion { cx: 490.0, cy: 342.0, r: 24.0 },
    WidgetSpec::BatToggle {
        param_id: 6, label_feel: "TIGHT LOW", label_specs: "LOW CUT",
        cx: 564.0, cy: 300.0, positions: 2,
        pos_labels_feel: &["FULL", "TIGHT"], pos_labels_specs: &["OFF", "HPF"],
        led_color: LedColor::Amber, invert_led: false,
    },
    WidgetSpec::BatToggle {
        param_id: 1, label_feel: "POWER", label_specs: "BYPASS",
        cx: 564.0, cy: 382.0, positions: 2,
        pos_labels_feel: &["IN", "BYP"], pos_labels_specs: &["IN", "BYP"],
        led_color: LedColor::Emerald, invert_led: true,
    },
    WidgetSpec::Knob {
        param_id: 4, label_feel: "SPOT", label_specs: "MID FREQ",
        cx: 654.0, cy: 328.0, radius: 28.0, ticks: &[], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 7, label_feel: "HIGH", label_specs: "HIGH SHELF",
        cx: 841.0, cy: 238.0, radius: 44.0, ticks: &["-15", "0", "+15"], ticks_feel: &["DARK", "FLAT", "GLASS"],
        style: KnobStyle::Bipolar, zero_center: true,
    },
];

pub static DEAD_WEIGHT_SPEC: PluginGuiSpec = PluginGuiSpec {
    slug: "dead-weight",
    name: "Dead Weight",
    code: "DW-3L",
    subtitle_feel: "Passive Inductor Mastering Equalizer",
    subtitle_specs: "3-Band Stereo Passive Inductor Mastering EQ  |  Contour Filters",
    footer_tag: "PASSIVE INDUCTOR EQ  |  RECIPROCAL SHELVES  |  DW-3L",
    width: 980,
    height: 476,
    sections: DW_SECS,
    widgets: DW_WIDGETS,
};

// ---- 6. Heavy Cream (HC-2M): Tube mastering EQ + VCA bus compressor (980 x 510) ----
const HC_SECS: &[SectionBox] = &[
    SectionBox { x: 34.0, y: 70.0, w: 284.0, h: 396.0, title_feel: "TONE", title_specs: "PASSIVE TUBE EQ" },
    SectionBox { x: 326.0, y: 70.0, w: 328.0, h: 396.0, title_feel: "CURVE & GR", title_specs: "EQ & VCA METER" },
    SectionBox { x: 662.0, y: 70.0, w: 284.0, h: 396.0, title_feel: "GLUE", title_specs: "VCA COMPRESSOR" },
];

const HC_WIDGETS: &[WidgetSpec] = &[
    WidgetSpec::Knob {
        param_id: 2, label_feel: "WEIGHT", label_specs: "LOW BOOST",
        cx: 106.0, cy: 158.0, radius: 28.0, ticks: &["0", "5"], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 3, label_feel: "LOW Hz", label_specs: "LOW FREQ",
        cx: 242.0, cy: 158.0, radius: 28.0, ticks: &[], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 5, label_feel: "AIR", label_specs: "HIGH BOOST",
        cx: 106.0, cy: 274.0, radius: 28.0, ticks: &["0", "5"], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 4, label_feel: "AIR Hz", label_specs: "HIGH FREQ",
        cx: 242.0, cy: 274.0, radius: 28.0, ticks: &[], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 6, label_feel: "LEVEL", label_specs: "OUTPUT",
        cx: 174.0, cy: 388.0, radius: 26.0, ticks: &["0", "5", "10"], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    // Center
    WidgetSpec::FeelSpecsRocker { x: 406.0, y: 94.0, w: 168.0, h: 28.0 },
    WidgetSpec::HeroScope {
        kind: HeroKind::HeavyCreamBay { min_db: -6.0, max_db: 12.0 },
        x: 336.0, y: 130.0, w: 308.0, h: 158.0,
    },
    WidgetSpec::StepBank {
        param_id: 10, title_feel: "STRENGTH", title_specs: "RATIO",
        x: 344.0, y: 298.0, w: 292.0, h: 62.0,
        steps_feel: &["SOFT", "GLUE", "FIRM", "CLAMP"],
        steps_specs: &["1.5:1", "2:1", "4:1", "10:1"],
        accent_last_crimson: false, vertical: false,
    },
    WidgetSpec::BatToggle {
        param_id: 11, label_feel: "SUB SAFE", label_specs: "SC LOWCUT",
        cx: 382.0, cy: 414.0, positions: 3,
        pos_labels_feel: &["60", "120", "FULL"], pos_labels_specs: &["60 Hz", "120 Hz", "OFF"],
        led_color: LedColor::Amber, invert_led: false,
    },
    WidgetSpec::Medallion { cx: 490.0, cy: 414.0, r: 23.0 },
    WidgetSpec::BatToggle {
        param_id: 12, label_feel: "FLOW", label_specs: "ORDER",
        cx: 598.0, cy: 414.0, positions: 2,
        pos_labels_feel: &["C->EQ", "EQ->C"], pos_labels_specs: &["C->EQ", "EQ->C"],
        led_color: LedColor::Emerald, invert_led: false,
    },
    // Right
    WidgetSpec::Knob {
        param_id: 7, label_feel: "HOLD", label_specs: "THRESHOLD",
        cx: 734.0, cy: 158.0, radius: 28.0, ticks: &["10", "0"], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 8, label_feel: "PUNCH", label_specs: "ATTACK",
        cx: 870.0, cy: 158.0, radius: 28.0, ticks: &[], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 9, label_feel: "BREATHE", label_specs: "RELEASE",
        cx: 734.0, cy: 274.0, radius: 28.0, ticks: &[], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 13, label_feel: "BLEND", label_specs: "MIX",
        cx: 870.0, cy: 274.0, radius: 28.0, ticks: &["0%", "100%"], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::BatToggle {
        param_id: 1, label_feel: "POWER", label_specs: "BYPASS",
        cx: 804.0, cy: 392.0, positions: 2,
        pos_labels_feel: &["IN", "BYP"], pos_labels_specs: &["IN", "BYP"],
        led_color: LedColor::Emerald, invert_led: true,
    },
];

pub static HEAVY_CREAM_SPEC: PluginGuiSpec = PluginGuiSpec {
    slug: "heavy-cream",
    name: "Heavy Cream",
    code: "HC-2M",
    subtitle_feel: "Tube EQ & VCA Bus Compressor",
    subtitle_specs: "Stereo Tube Mastering EQ + VCA Bus Compressor  |  4x OS",
    footer_tag: "PASSIVE SHELVES + VCA BUS COMP  |  HC-2M",
    width: 980,
    height: 510,
    sections: HC_SECS,
    widgets: HC_WIDGETS,
};

// ---- 7. Glue Factory (GF-BV): Stereo VCA bus compressor (980 x 476) ----
const GF_SECS: &[SectionBox] = &[
    SectionBox { x: 34.0, y: 70.0, w: 280.0, h: 362.0, title_feel: "SQUEEZE", title_specs: "THRESHOLD & MAKE-UP" },
    SectionBox { x: 322.0, y: 70.0, w: 336.0, h: 362.0, title_feel: "BUS GLUE", title_specs: "GR METER & RATIO" },
    SectionBox { x: 666.0, y: 70.0, w: 280.0, h: 362.0, title_feel: "GROOVE", title_specs: "TIMING & MIX" },
];

const GF_WIDGETS: &[WidgetSpec] = &[
    WidgetSpec::Knob {
        param_id: 2, label_feel: "GLUE", label_specs: "THRESHOLD",
        cx: 108.0, cy: 184.0, radius: 34.0, ticks: &["-15", "0", "+15"], ticks_feel: &[],
        style: KnobStyle::Bipolar, zero_center: true,
    },
    WidgetSpec::Knob {
        param_id: 6, label_feel: "LIFT", label_specs: "MAKE-UP",
        cx: 242.0, cy: 184.0, radius: 34.0, ticks: &["-5", "+5", "+15"], ticks_feel: &[],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::BatToggle {
        param_id: 7, label_feel: "SUB SAFE", label_specs: "SC HPF",
        cx: 174.0, cy: 332.0, positions: 2,
        pos_labels_feel: &["OFF", "ON"], pos_labels_specs: &["OFF", "HPF"],
        led_color: LedColor::Amber, invert_led: false,
    },
    // Center
    WidgetSpec::FeelSpecsRocker { x: 406.0, y: 94.0, w: 168.0, h: 28.0 },
    WidgetSpec::HeroScope {
        kind: HeroKind::VuMeter {
            show_led_ladder: false, show_thd_leds: false,
            ratio_param_id: None, crimson_ratio_idx: None, meter_label: "GAIN RED.",
        },
        x: 334.0, y: 132.0, w: 312.0, h: 124.0,
    },
    WidgetSpec::StepBank {
        param_id: 3, title_feel: "STRENGTH", title_specs: "RATIO",
        x: 344.0, y: 268.0, w: 292.0, h: 68.0,
        steps_feel: &["GENTLE", "CLASSIC", "STUBBORN"],
        steps_specs: &["2:1", "4:1", "10:1"],
        accent_last_crimson: false, vertical: false,
    },
    WidgetSpec::Medallion { cx: 490.0, cy: 382.0, r: 24.0 },
    // Right
    WidgetSpec::Knob {
        param_id: 4, label_feel: "KNOCK", label_specs: "ATTACK",
        cx: 738.0, cy: 184.0, radius: 32.0, ticks: &[], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 5, label_feel: "POCKET", label_specs: "RELEASE",
        cx: 874.0, cy: 184.0, radius: 32.0, ticks: &[], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 8, label_feel: "BLEND", label_specs: "MIX",
        cx: 748.0, cy: 332.0, radius: 24.0, ticks: &["0%", "100%"], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::BatToggle {
        param_id: 1, label_feel: "POWER", label_specs: "BYPASS",
        cx: 866.0, cy: 332.0, positions: 2,
        pos_labels_feel: &["IN", "BYP"], pos_labels_specs: &["IN", "BYP"],
        led_color: LedColor::Emerald, invert_led: true,
    },
];

pub static GLUE_FACTORY_SPEC: PluginGuiSpec = PluginGuiSpec {
    slug: "glue-factory",
    name: "Glue Factory",
    code: "GF-BV",
    subtitle_feel: "Stereo VCA Bus Compressor",
    subtitle_specs: "Stereo VCA Bus Compressor  |  SC HPF & Auto Release",
    footer_tag: "DUAL-STAGE AUTO RELEASE  |  VCA BUS COMP  |  GF-BV",
    width: 980,
    height: 476,
    sections: GF_SECS,
    widgets: GF_WIDGETS,
};

// ---- 8. Short Fuse (SF-FL): Dual-channel FET limiting amplifier (980 x 476) ----
const SF_SECS: &[SectionBox] = &[
    SectionBox { x: 34.0, y: 70.0, w: 280.0, h: 362.0, title_feel: "DRIVE", title_specs: "INPUT & OUTPUT" },
    SectionBox { x: 322.0, y: 70.0, w: 336.0, h: 362.0, title_feel: "DETONATE", title_specs: "VU METER & RATIO" },
    SectionBox { x: 666.0, y: 70.0, w: 280.0, h: 362.0, title_feel: "SNAP", title_specs: "ATTACK & RELEASE" },
];

const SF_WIDGETS: &[WidgetSpec] = &[
    WidgetSpec::Knob {
        param_id: 2, label_feel: "PUSH", label_specs: "INPUT",
        cx: 108.0, cy: 184.0, radius: 34.0, ticks: &["0", "5", "10"], ticks_feel: &[],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 3, label_feel: "LEVEL", label_specs: "OUTPUT",
        cx: 242.0, cy: 184.0, radius: 34.0, ticks: &["0", "5", "10"], ticks_feel: &[],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::BatToggle {
        param_id: 7, label_feel: "STEREO", label_specs: "LINK",
        cx: 174.0, cy: 332.0, positions: 2,
        pos_labels_feel: &["DUAL", "LINK"], pos_labels_specs: &["DUAL", "LINK"],
        led_color: LedColor::Emerald, invert_led: false,
    },
    // Center
    WidgetSpec::FeelSpecsRocker { x: 406.0, y: 94.0, w: 168.0, h: 28.0 },
    WidgetSpec::HeroScope {
        kind: HeroKind::VuMeter {
            show_led_ladder: false, show_thd_leds: false,
            ratio_param_id: Some(6), crimson_ratio_idx: Some(5), meter_label: "FET GR",
        },
        x: 334.0, y: 132.0, w: 312.0, h: 124.0,
    },
    WidgetSpec::StepBank {
        param_id: 6, title_feel: "INTENSITY", title_specs: "RATIO",
        x: 334.0, y: 268.0, w: 312.0, h: 68.0,
        steps_feel: &["COAST", "FIRM", "BITE", "CRUSH", "BRICK", "SLAM"],
        steps_specs: &["1:1", "4:1", "8:1", "12:1", "20:1", "ALL"],
        accent_last_crimson: true, vertical: false,
    },
    WidgetSpec::Medallion { cx: 490.0, cy: 382.0, r: 24.0 },
    // Right
    WidgetSpec::Knob {
        param_id: 4, label_feel: "SNAP", label_specs: "ATTACK",
        cx: 738.0, cy: 184.0, radius: 32.0, ticks: &["1", "5", "9"], ticks_feel: &["SLOW", "MID", "FAST"],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 5, label_feel: "PUMP", label_specs: "RELEASE",
        cx: 874.0, cy: 184.0, radius: 32.0, ticks: &["1", "5", "9"], ticks_feel: &["HOLD", "BREATHE", "WHIP"],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 8, label_feel: "BLEND", label_specs: "MIX",
        cx: 748.0, cy: 332.0, radius: 24.0, ticks: &["0%", "100%"], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::BatToggle {
        param_id: 1, label_feel: "POWER", label_specs: "BYPASS",
        cx: 866.0, cy: 332.0, positions: 2,
        pos_labels_feel: &["IN", "BYP"], pos_labels_specs: &["IN", "BYP"],
        led_color: LedColor::Emerald, invert_led: true,
    },
];

pub static SHORT_FUSE_SPEC: PluginGuiSpec = PluginGuiSpec {
    slug: "short-fuse",
    name: "Short Fuse",
    code: "SF-FL",
    subtitle_feel: "Fast Feedback FET Limiting Amplifier",
    subtitle_specs: "Dual-Channel FET Limiter  |  All-Buttons Detonate Mode",
    footer_tag: "FEEDBACK FET LIMITER  |  4X OVERSAMPLED  |  SF-FL",
    width: 980,
    height: 476,
    sections: SF_SECS,
    widgets: SF_WIDGETS,
};

// ---- 9. Low Blow (LB-PE): Passive tube program EQ (980 x 496) ----
const LB_SECS: &[SectionBox] = &[
    SectionBox { x: 34.0, y: 70.0, w: 280.0, h: 382.0, title_feel: "SUB & PUNCH", title_specs: "LOW SECTION" },
    SectionBox { x: 322.0, y: 70.0, w: 336.0, h: 382.0, title_feel: "CONTOUR", title_specs: "PASSIVE RESPONSE" },
    SectionBox { x: 666.0, y: 70.0, w: 280.0, h: 382.0, title_feel: "SILK & TOP", title_specs: "HIGH SECTION" },
];

const LB_WIDGETS: &[WidgetSpec] = &[
    WidgetSpec::Knob {
        param_id: 2, label_feel: "BOOST", label_specs: "LOW BOOST",
        cx: 106.0, cy: 162.0, radius: 28.0, ticks: &["0", "5", "10"], ticks_feel: &[],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 3, label_feel: "ATTEN", label_specs: "LOW CUT",
        cx: 242.0, cy: 162.0, radius: 28.0, ticks: &["0", "5", "10"], ticks_feel: &[],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 4, label_feel: "LOW Hz", label_specs: "LOW FREQ",
        cx: 106.0, cy: 312.0, radius: 26.0, ticks: &[], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 5, label_feel: "WIDTH", label_specs: "BANDWIDTH",
        cx: 242.0, cy: 312.0, radius: 26.0, ticks: &["S", "B"], ticks_feel: &["SHARP", "BROAD"],
        style: KnobStyle::Standard, zero_center: false,
    },
    // Center
    WidgetSpec::FeelSpecsRocker { x: 406.0, y: 94.0, w: 168.0, h: 28.0 },
    WidgetSpec::HeroScope {
        kind: HeroKind::EqScope { min_db: -18.0, max_db: 18.0 },
        x: 334.0, y: 132.0, w: 312.0, h: 174.0,
    },
    WidgetSpec::Knob {
        param_id: 10, label_feel: "BLEND", label_specs: "MIX",
        cx: 416.0, cy: 368.0, radius: 22.0, ticks: &["0%", "100%"], ticks_feel: &[],
        style: KnobStyle::Mini, zero_center: false,
    },
    WidgetSpec::Medallion { cx: 490.0, cy: 368.0, r: 24.0 },
    WidgetSpec::BatToggle {
        param_id: 1, label_feel: "POWER", label_specs: "BYPASS",
        cx: 564.0, cy: 368.0, positions: 2,
        pos_labels_feel: &["IN", "BYP"], pos_labels_specs: &["IN", "BYP"],
        led_color: LedColor::Emerald, invert_led: true,
    },
    // Right
    WidgetSpec::Knob {
        param_id: 6, label_feel: "SHEEN", label_specs: "HIGH BOOST",
        cx: 738.0, cy: 162.0, radius: 28.0, ticks: &["0", "5", "10"], ticks_feel: &[],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 8, label_feel: "TAME", label_specs: "HIGH CUT",
        cx: 874.0, cy: 162.0, radius: 28.0, ticks: &["0", "5", "10"], ticks_feel: &[],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 7, label_feel: "AIR Hz", label_specs: "HI BOOST Hz",
        cx: 738.0, cy: 312.0, radius: 26.0, ticks: &[], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    WidgetSpec::Knob {
        param_id: 9, label_feel: "CUT Hz", label_specs: "HI CUT Hz",
        cx: 874.0, cy: 312.0, radius: 26.0, ticks: &[], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
];

pub static LOW_BLOW_SPEC: PluginGuiSpec = PluginGuiSpec {
    slug: "low-blow",
    name: "Low Blow",
    code: "LB-PE",
    subtitle_feel: "Passive Tube Program Equalizer",
    subtitle_specs: "Passive Tube Program EQ  |  Boost + Cut Ladder Interaction",
    footer_tag: "PASSIVE LADDER NETWORK  |  4X OS TUBE STAGE  |  LB-PE",
    width: 980,
    height: 496,
    sections: LB_SECS,
    widgets: LB_WIDGETS,
};

// ---- 10. Blue Collar (BC-OL): Electro-optical vocal leveling amp (980 x 456) ----
const BC_SECS: &[SectionBox] = &[
    SectionBox { x: 34.0, y: 70.0, w: 232.0, h: 342.0, title_feel: "MAKE-UP", title_specs: "GAIN STAGE" },
    SectionBox { x: 274.0, y: 70.0, w: 432.0, h: 342.0, title_feel: "OPTICAL CELL", title_specs: "TUBES & VU METER" },
    SectionBox { x: 714.0, y: 70.0, w: 232.0, h: 342.0, title_feel: "SMOOTH", title_specs: "PEAK REDUCTION" },
];

const BC_WIDGETS: &[WidgetSpec] = &[
    WidgetSpec::Knob {
        param_id: 2, label_feel: "LEVEL", label_specs: "GAIN",
        cx: 150.0, cy: 214.0, radius: 48.0, ticks: &["0", "50", "100"], ticks_feel: &[],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::BatToggle {
        param_id: 4, label_feel: "RESPONSE", label_specs: "MODE",
        cx: 150.0, cy: 346.0, positions: 2,
        pos_labels_feel: &["SMOOTH", "FIRM"], pos_labels_specs: &["COMP", "LIMIT"],
        led_color: LedColor::Amber, invert_led: false,
    },
    // Center
    WidgetSpec::FeelSpecsRocker { x: 406.0, y: 94.0, w: 168.0, h: 28.0 },
    WidgetSpec::HeroScope {
        kind: HeroKind::DualTubesVu { limit_param_id: 4 },
        x: 288.0, y: 136.0, w: 404.0, h: 162.0,
    },
    WidgetSpec::Knob {
        param_id: 5, label_feel: "BLEND", label_specs: "MIX",
        cx: 416.0, cy: 350.0, radius: 22.0, ticks: &["0%", "100%"], ticks_feel: &[],
        style: KnobStyle::Mini, zero_center: false,
    },
    WidgetSpec::Medallion { cx: 490.0, cy: 350.0, r: 24.0 },
    WidgetSpec::BatToggle {
        param_id: 1, label_feel: "POWER", label_specs: "BYPASS",
        cx: 564.0, cy: 350.0, positions: 2,
        pos_labels_feel: &["IN", "BYP"], pos_labels_specs: &["IN", "BYP"],
        led_color: LedColor::Emerald, invert_led: true,
    },
    // Right
    WidgetSpec::Knob {
        param_id: 3, label_feel: "REDUCTION", label_specs: "PEAK RED.",
        cx: 830.0, cy: 214.0, radius: 48.0, ticks: &["0", "50", "100"], ticks_feel: &[],
        style: KnobStyle::Hero, zero_center: false,
    },
    WidgetSpec::StatusBadge {
        label_feel: "DUAL RELEASE", label_specs: "OPTO CELL",
        sub_feel: "PROGRAM DEPEND.", sub_specs: "RMS DETECTOR",
        x: 744.0, y: 326.0, w: 172.0, h: 42.0, param_id: None,
    },
];

pub static BLUE_COLLAR_SPEC: PluginGuiSpec = PluginGuiSpec {
    slug: "blue-collar",
    name: "Blue Collar",
    code: "BC-OL",
    subtitle_feel: "Electro-Optical Vocal Leveler",
    subtitle_specs: "Electro-Optical Leveling Amplifier  |  RMS Cell Detector",
    footer_tag: "DUAL-STAGE OPTICAL CELL  |  TUBE OUTPUT  |  BC-OL",
    width: 980,
    height: 456,
    sections: BC_SECS,
    widgets: BC_WIDGETS,
};

// ---- 11. Channel Nine (CN-3C): Class-A 3-band console EQ (980 x 476) ----
const CN_SECS: &[SectionBox] = &[
    SectionBox { x: 34.0, y: 70.0, w: 268.0, h: 362.0, title_feel: "PRE & LOW", title_specs: "INPUT & LOW SHELF" },
    SectionBox { x: 310.0, y: 70.0, w: 360.0, h: 362.0, title_feel: "CURVE & COIL", title_specs: "RESPONSE & MID" },
    SectionBox { x: 678.0, y: 70.0, w: 268.0, h: 362.0, title_feel: "HIGH & MIX", title_specs: "HIGH SHELF & MIX" },
];

const CN_WIDGETS: &[WidgetSpec] = &[
    WidgetSpec::StepBank {
        param_id: 2, title_feel: "DRIVE", title_specs: "INPUT",
        x: 52.0, y: 102.0, w: 232.0, h: 68.0,
        steps_feel: &["LINE", "WARM", "DRIVE"],
        steps_specs: &["0 dB", "+10 dB", "+20 dB"],
        accent_last_crimson: false, vertical: false,
    },
    WidgetSpec::Knob {
        param_id: 3, label_feel: "WEIGHT", label_specs: "LOW SHELF",
        cx: 168.0, cy: 274.0, radius: 42.0, ticks: &["-16", "0", "+16"], ticks_feel: &[],
        style: KnobStyle::Bipolar, zero_center: true,
    },
    // Center
    WidgetSpec::FeelSpecsRocker { x: 406.0, y: 94.0, w: 168.0, h: 28.0 },
    WidgetSpec::HeroScope {
        kind: HeroKind::EqScope { min_db: -18.0, max_db: 18.0 },
        x: 324.0, y: 132.0, w: 332.0, h: 134.0,
    },
    WidgetSpec::Knob {
        param_id: 4, label_feel: "BARK", label_specs: "MID GAIN",
        cx: 388.0, cy: 334.0, radius: 28.0, ticks: &["-18", "0", "+18"], ticks_feel: &[],
        style: KnobStyle::Bipolar, zero_center: true,
    },
    WidgetSpec::Medallion { cx: 490.0, cy: 338.0, r: 24.0 },
    WidgetSpec::Knob {
        param_id: 5, label_feel: "VOICE", label_specs: "MID FREQ",
        cx: 592.0, cy: 334.0, radius: 28.0, ticks: &[], ticks_feel: &[],
        style: KnobStyle::Standard, zero_center: false,
    },
    // Right
    WidgetSpec::Knob {
        param_id: 6, label_feel: "AIR", label_specs: "HIGH SHELF",
        cx: 812.0, cy: 196.0, radius: 42.0, ticks: &["-16", "0", "+16"], ticks_feel: &[],
        style: KnobStyle::Bipolar, zero_center: true,
    },
    WidgetSpec::Knob {
        param_id: 7, label_feel: "BLEND", label_specs: "MIX",
        cx: 752.0, cy: 344.0, radius: 22.0, ticks: &["0%", "100%"], ticks_feel: &[],
        style: KnobStyle::Mini, zero_center: false,
    },
    WidgetSpec::BatToggle {
        param_id: 1, label_feel: "POWER", label_specs: "BYPASS",
        cx: 868.0, cy: 344.0, positions: 2,
        pos_labels_feel: &["IN", "BYP"], pos_labels_specs: &["IN", "BYP"],
        led_color: LedColor::Emerald, invert_led: true,
    },
];

pub static CHANNEL_NINE_SPEC: PluginGuiSpec = PluginGuiSpec {
    slug: "channel-nine",
    name: "Channel Nine",
    code: "CN-3C",
    subtitle_feel: "Class-A 3-Band Console Equalizer",
    subtitle_specs: "Class-A Console EQ  |  Stepped Preamp & Inductor Mid Coil",
    footer_tag: "CLASS-A TRANSFORMER EQ  |  MID COIL  |  CN-3C",
    width: 980,
    height: 476,
    sections: CN_SECS,
    widgets: CN_WIDGETS,
};
