//! Shared Monument Champagne native embedded DAW GUI framework for SongPilot plugins.

pub mod bridge;
pub mod clap_gui;
pub mod layout;
pub mod plugins_ui;
pub mod render;
pub mod text;
pub mod window;

pub use bridge::{GuiBridge, GuiParamEvent, GuiParamMeta, LiveMeters, PluginModel, SatTelemetry};
pub use clap_gui::ClapGuiState;
pub use layout::{HeroKind, KnobStyle, LedColor, PluginGuiSpec, SectionBox, WidgetSpec};
pub use render::{render_plugin, render_to_png};
pub use tiny_skia;
