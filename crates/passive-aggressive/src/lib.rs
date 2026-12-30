//! Passive Aggressive: four-band parallel passive tube mastering equalizer.
//!
//! Pure MIT Rust plugin targeting CLAP, VST3, and AUv2 (macOS).
//! Zero hardware vendor or model trademarks appear in this crate.

pub mod params;

use std::cell::{Cell, RefCell};
use std::ffi::CStr;
use std::io::{Read, Write};
use std::sync::Arc;

use clack_extensions::audio_ports::{
    AudioPortFlags, AudioPortInfo, AudioPortInfoWriter, AudioPortType, PluginAudioPorts,
    PluginAudioPortsImpl,
};
use clack_extensions::gui::{GuiConfiguration, GuiSize, PluginGui, PluginGuiImpl, Window as ClapWindow};
use clack_extensions::latency::{PluginLatency, PluginLatencyImpl};
use clack_extensions::params::{
    HostParams, ParamDisplayWriter, ParamInfo, ParamInfoFlags, ParamInfoWriter, ParamRescanFlags,
    PluginAudioProcessorParams, PluginMainThreadParams, PluginParams,
};
use clack_extensions::state::{PluginState, PluginStateImpl};
use clack_extensions::tail::{PluginTail, PluginTailImpl, TailLength};
use clack_plugin::events::spaces::CoreEventSpace;
use clack_plugin::prelude::*;
use clack_plugin::stream::{InputStream, OutputStream};
use clack_plugin::utils::Cookie;
use passive_aggressive_dsp::feel::DisplayMode;
use passive_aggressive_dsp::PassiveAggressiveDsp;
use sp_gui::{ClapGuiState, GuiBridge, GuiParamMeta, LiveMeters, PluginGuiSpec, PluginModel};

use crate::params::{ParamStore, ID_DISPLAY_MODE, PARAMS, PARAM_COUNT};

pub struct PassiveAggressiveGuiModel {
    pub params: Arc<ParamStore>,
    pub bridge: Arc<GuiBridge>,
}

impl PluginModel for PassiveAggressiveGuiModel {
    fn spec(&self) -> &'static PluginGuiSpec {
        &sp_gui::plugins_ui::PASSIVE_AGGRESSIVE_SPEC
    }
    fn get_param(&self, id: u32) -> f64 {
        self.params.get(id).unwrap_or(0.0)
    }
    fn set_param(&self, id: u32, val: f64) -> f64 {
        self.params.set(id, val).unwrap_or(val)
    }
    fn format_param(&self, id: u32, val: f64) -> String {
        self.params.format_value(id, val)
    }
    fn param_meta(&self, id: u32) -> Option<GuiParamMeta> {
        PARAMS.iter().find(|m| m.id == id).map(|m| GuiParamMeta {
            id: m.id,
            min: m.min,
            max: m.max,
            default: m.default,
            stepped: m.stepped,
        })
    }
    fn display_mode_feel(&self) -> bool {
        self.params.display_mode() == DisplayMode::Feel
    }
    fn set_display_mode_feel(&self, feel: bool) {
        self.params.set(ID_DISPLAY_MODE, if feel { 0.0 } else { 1.0 });
    }
    fn meters(&self) -> LiveMeters {
        self.bridge.meters()
    }
    fn eq_curve_db(&self, freqs_hz: &[f32]) -> Vec<f32> {
        passive_aggressive_dsp::eq_curve_db(self.params.to_eq_params(), freqs_hz, 48_000.0)
    }
    fn bridge(&self) -> &GuiBridge {
        &self.bridge
    }
}

pub struct PassiveAggressivePlugin;

impl Plugin for PassiveAggressivePlugin {
    type AudioProcessor<'a> = PassiveAggressiveAudioProcessor<'a>;
    type Shared<'a> = PassiveAggressiveShared;
    type MainThread<'a> = PassiveAggressiveMainThread<'a>;

    fn declare_extensions(builder: &mut PluginExtensions<Self>, _shared: Option<&Self::Shared<'_>>) {
        builder
            .register::<PluginAudioPorts>()
            .register::<PluginParams>()
            .register::<PluginState>()
            .register::<PluginLatency>()
            .register::<PluginTail>()
            .register::<PluginGui>();
    }
}

impl DefaultPluginFactory for PassiveAggressivePlugin {
    fn get_descriptor() -> PluginDescriptor {
        use clack_plugin::plugin::features::*;
        PluginDescriptor::new("ai.songpilot.passive-aggressive", "Passive Aggressive")
            .with_vendor("SongPilot")
            .with_url("https://songpilot.ai")
            .with_description("Four-band parallel passive tube mastering equalizer")
            .with_version(env!("CARGO_PKG_VERSION"))
            .with_features([AUDIO_EFFECT, EQUALIZER, MASTERING, STEREO])
    }

    fn new_shared(_host: HostSharedHandle<'_>) -> Result<Self::Shared<'_>, PluginError> {
        Ok(PassiveAggressiveShared {
            params: Arc::new(ParamStore::default()),
            bridge: Arc::new(GuiBridge::new()),
        })
    }

    fn new_main_thread<'a>(
        host: HostMainThreadHandle<'a>,
        shared: &'a Self::Shared<'a>,
    ) -> Result<Self::MainThread<'a>, PluginError> {
        let model = Arc::new(PassiveAggressiveGuiModel {
            params: Arc::clone(&shared.params),
            bridge: Arc::clone(&shared.bridge),
        });
        Ok(PassiveAggressiveMainThread {
            host,
            shared,
            gui: RefCell::new(ClapGuiState::with_host(model, host.shared())),
            last_feel: Cell::new(shared.params.display_mode() == DisplayMode::Feel),
        })
    }
}

pub struct PassiveAggressiveShared {
    params: Arc<ParamStore>,
    bridge: Arc<GuiBridge>,
}

impl<'a> PluginShared<'a> for PassiveAggressiveShared {}

pub struct PassiveAggressiveMainThread<'a> {
    host: HostMainThreadHandle<'a>,
    shared: &'a PassiveAggressiveShared,
    gui: RefCell<ClapGuiState>,
    last_feel: Cell<bool>,
}

impl<'a> PluginMainThread<'a, PassiveAggressiveShared> for PassiveAggressiveMainThread<'a> {}

impl PluginAudioPortsImpl for PassiveAggressiveMainThread<'_> {
    fn count(&self, _is_input: bool) -> u32 { 1 }
    fn get(&self, index: u32, is_input: bool, writer: &mut AudioPortInfoWriter) {
        if index != 0 { return; }
        writer.set(&AudioPortInfo {
            id: ClapId::new(if is_input { 0 } else { 1 }),
            name: if is_input { b"Main In" } else { b"Main Out" },
            channel_count: 2,
            flags: AudioPortFlags::IS_MAIN,
            port_type: Some(AudioPortType::STEREO),
            in_place_pair: Some(ClapId::new(if is_input { 1 } else { 0 })),
        });
    }
}

impl PluginLatencyImpl for PassiveAggressiveMainThread<'_> {
    fn get(&self) -> u32 { 0 }
}

impl PluginGuiImpl for PassiveAggressiveMainThread<'_> {
    fn is_api_supported(&self, cfg: GuiConfiguration) -> bool {
        self.gui.borrow().is_api_supported(cfg)
    }
    fn get_preferred_api(&self) -> Option<GuiConfiguration<'_>> {
        self.gui.borrow().get_preferred_api()
    }
    fn create(&self, cfg: GuiConfiguration) -> Result<(), PluginError> {
        self.gui.borrow_mut().create(cfg)
    }
    fn destroy(&self) {
        self.gui.borrow_mut().destroy();
    }
    fn set_scale(&self, scale: f64) -> Result<(), PluginError> {
        self.gui.borrow_mut().set_scale(scale)
    }
    fn get_size(&self) -> Option<GuiSize> {
        self.gui.borrow().get_size()
    }
    fn set_size(&self, size: GuiSize) -> Result<(), PluginError> {
        self.gui.borrow_mut().set_size(size)
    }
    fn set_parent(&self, window: ClapWindow) -> Result<(), PluginError> {
        self.gui.borrow_mut().set_parent(window)
    }
    fn set_transient(&self, _window: ClapWindow) -> Result<(), PluginError> {
        Ok(())
    }
    fn show(&self) -> Result<(), PluginError> {
        self.gui.borrow_mut().show()
    }
    fn hide(&self) -> Result<(), PluginError> {
        self.gui.borrow_mut().hide()
    }
}

impl PluginMainThreadParams for PassiveAggressiveMainThread<'_> {
    fn count(&self) -> u32 { PARAM_COUNT as u32 }
    fn get_info(&self, param_index: u32, info: &mut ParamInfoWriter) {
        let Some(meta) = PARAMS.get(param_index as usize) else { return; };
        let (name, module) = self.shared.params.param_name_and_module(meta.id);
        let mut flags = ParamInfoFlags::IS_AUTOMATABLE;
        if meta.stepped { flags |= ParamInfoFlags::IS_STEPPED; }
        if meta.is_bypass { flags |= ParamInfoFlags::IS_BYPASS; }
        if meta.is_enum { flags |= ParamInfoFlags::IS_ENUM; }
        info.set(&ParamInfo {
            id: ClapId::new(meta.id),
            flags,
            cookie: Cookie::empty(),
            name: name.as_bytes(),
            module: module.as_bytes(),
            min_value: meta.min,
            max_value: meta.max,
            default_value: meta.default,
        });
    }
    fn get_value(&self, param_id: ClapId) -> Option<f64> {
        self.shared.params.get(param_id.get())
    }
    fn value_to_text(&self, param_id: ClapId, value: f64, writer: &mut ParamDisplayWriter) -> core::fmt::Result {
        use core::fmt::Write;
        write!(writer, "{}", self.shared.params.format_value(param_id.get(), value))
    }
    fn text_to_value(&self, param_id: ClapId, text: &CStr) -> Option<f64> {
        if self.shared.params.display_mode() == DisplayMode::Feel {
            return None;
        }
        self.shared.params.parse_text(param_id.get(), text)
    }
    fn flush(&self, input_parameter_changes: &InputEvents, output_parameter_changes: &mut OutputEvents) {
        let mut changed = false;
        for event in input_parameter_changes {
            if let Some(CoreEventSpace::ParamValue(ev)) = event.as_core_event() {
                if let Some(id) = ev.param_id() {
                    self.shared.params.set(id.get(), ev.value());
                    changed = true;
                }
            }
        }
        if changed {
            self.shared.bridge.mark_dirty();
        }
        self.shared.bridge.drain_to_clap_output(output_parameter_changes);
        let is_feel = self.shared.params.display_mode() == DisplayMode::Feel;
        if is_feel != self.last_feel.get() {
            self.last_feel.set(is_feel);
            if let Some(params_ext) = self.host.get_extension::<HostParams>() {
                params_ext.rescan(&self.host, ParamRescanFlags::TEXT);
            }
        }
    }
}

impl PluginStateImpl for PassiveAggressiveMainThread<'_> {
    fn save(&self, output: &mut OutputStream) -> Result<(), PluginError> {
        output
            .write_all(&self.shared.params.serialize_state())
            .map_err(|_| PluginError::Message("failed to save state"))
    }
    fn load(&self, input: &mut InputStream) -> Result<(), PluginError> {
        let mut buf = Vec::new();
        input
            .read_to_end(&mut buf)
            .map_err(|_| PluginError::Message("failed to read state"))?;
        if !self.shared.params.deserialize_state(&buf) {
            return Err(PluginError::Message("invalid state payload"));
        }
        self.shared.bridge.mark_dirty();
        if let Some(params_ext) = self.host.get_extension::<HostParams>() {
            params_ext.rescan(&self.host, ParamRescanFlags::VALUES | ParamRescanFlags::TEXT);
        }
        Ok(())
    }
}

pub struct PassiveAggressiveAudioProcessor<'a> {
    shared: &'a PassiveAggressiveShared,
    dsp: PassiveAggressiveDsp,
    in_l: Vec<f32>,
    in_r: Vec<f32>,
    scratch_l: Vec<f32>,
    scratch_r: Vec<f32>,
}

impl<'a> PluginAudioProcessor<'a, PassiveAggressiveShared, PassiveAggressiveMainThread<'a>>
    for PassiveAggressiveAudioProcessor<'a>
{
    fn activate(
        _host: HostAudioProcessorHandle<'a>,
        _main_thread: &PassiveAggressiveMainThread<'a>,
        shared: &'a PassiveAggressiveShared,
        audio_config: PluginAudioConfiguration,
    ) -> Result<Self, PluginError> {
        let mut dsp = PassiveAggressiveDsp::new(audio_config.sample_rate);
        dsp.set_params(shared.params.to_eq_params());
        dsp.update_coeffs();
        dsp.reset();
        let max_frames = audio_config.max_frames_count as usize;
        Ok(Self {
            shared,
            dsp,
            in_l: vec![0.0_f32; max_frames],
            in_r: vec![0.0_f32; max_frames],
            scratch_l: vec![0.0_f32; max_frames],
            scratch_r: vec![0.0_f32; max_frames],
        })
    }

    fn reset(&mut self) {
        self.dsp.reset();
    }

    fn process(
        &mut self,
        _process: Process,
        mut audio: Audio,
        events: Events,
    ) -> Result<ProcessStatus, PluginError> {
        let mut changed = false;
        for event in events.input {
            if let Some(CoreEventSpace::ParamValue(ev)) = event.as_core_event() {
                if let Some(id) = ev.param_id() {
                    self.shared.params.set(id.get(), ev.value());
                    changed = true;
                }
            }
        }
        if changed {
            self.shared.bridge.mark_dirty();
        }
        self.shared.bridge.drain_to_clap_output(events.output);
        self.dsp.set_params(self.shared.params.to_eq_params());

        let Some(mut port_pair) = audio.port_pair(0) else {
            return Ok(ProcessStatus::Continue);
        };
        let Some(mut channels) = port_pair.channels().ok().and_then(|c| c.into_f32()) else {
            return Ok(ProcessStatus::Continue);
        };
        let mut iter = channels.iter_mut();
        let (Some(mut ch0), Some(mut ch1)) = (iter.next(), iter.next()) else {
            return Ok(ProcessStatus::Continue);
        };
        let n0 = match &ch0 {
            ChannelPair::InputOnly(inp) => inp.len(),
            ChannelPair::OutputOnly(out) => out.len(),
            ChannelPair::InPlace(buf) => buf.len(),
            ChannelPair::InputOutput(inp, out) => inp.len().min(out.len()),
        };
        let n1 = match &ch1 {
            ChannelPair::InputOnly(inp) => inp.len(),
            ChannelPair::OutputOnly(out) => out.len(),
            ChannelPair::InPlace(buf) => buf.len(),
            ChannelPair::InputOutput(inp, out) => inp.len().min(out.len()),
        };
        let n = n0.min(n1).min(self.scratch_l.len());
        if n == 0 {
            return Ok(ProcessStatus::Continue);
        }
        match &ch0 {
            ChannelPair::InputOnly(inp) => self.scratch_l[..n].copy_from_slice(&inp[..n]),
            ChannelPair::OutputOnly(_) => self.scratch_l[..n].fill(0.0),
            ChannelPair::InPlace(buf) => self.scratch_l[..n].copy_from_slice(&buf[..n]),
            ChannelPair::InputOutput(inp, _) => self.scratch_l[..n].copy_from_slice(&inp[..n]),
        }
        match &ch1 {
            ChannelPair::InputOnly(inp) => self.scratch_r[..n].copy_from_slice(&inp[..n]),
            ChannelPair::OutputOnly(_) => self.scratch_r[..n].fill(0.0),
            ChannelPair::InPlace(buf) => self.scratch_r[..n].copy_from_slice(&buf[..n]),
            ChannelPair::InputOutput(inp, _) => self.scratch_r[..n].copy_from_slice(&inp[..n]),
        }
        self.in_l[..n].copy_from_slice(&self.scratch_l[..n]);
        self.in_r[..n].copy_from_slice(&self.scratch_r[..n]);
        self.dsp.process_stereo(&mut self.scratch_l[..n], &mut self.scratch_r[..n]);
        self.shared.bridge.record_audio(
            &self.in_l[..n],
            &self.in_r[..n],
            &self.scratch_l[..n],
            &self.scratch_r[..n],
            None,
        );
        match &mut ch0 {
            ChannelPair::InPlace(buf) => buf[..n].copy_from_slice(&self.scratch_l[..n]),
            ChannelPair::OutputOnly(out) | ChannelPair::InputOutput(_, out) => {
                out[..n].copy_from_slice(&self.scratch_l[..n])
            }
            ChannelPair::InputOnly(_) => {}
        }
        match &mut ch1 {
            ChannelPair::InPlace(buf) => buf[..n].copy_from_slice(&self.scratch_r[..n]),
            ChannelPair::OutputOnly(out) | ChannelPair::InputOutput(_, out) => {
                out[..n].copy_from_slice(&self.scratch_r[..n])
            }
            ChannelPair::InputOnly(_) => {}
        }
        Ok(ProcessStatus::ContinueIfNotQuiet)
    }
}

impl PluginAudioProcessorParams for PassiveAggressiveAudioProcessor<'_> {
    fn flush(&mut self, input_parameter_changes: &InputEvents, output_parameter_changes: &mut OutputEvents) {
        let mut changed = false;
        for event in input_parameter_changes {
            if let Some(CoreEventSpace::ParamValue(ev)) = event.as_core_event() {
                if let Some(id) = ev.param_id() {
                    self.shared.params.set(id.get(), ev.value());
                    changed = true;
                }
            }
        }
        if changed {
            self.shared.bridge.mark_dirty();
        }
        self.shared.bridge.drain_to_clap_output(output_parameter_changes);
        self.dsp.set_params(self.shared.params.to_eq_params());
    }
}

impl PluginTailImpl for PassiveAggressiveAudioProcessor<'_> {
    fn get(&self) -> TailLength { TailLength::Finite(0) }
}

clack_export_entry!(SinglePluginEntry<PassiveAggressivePlugin>);
clap_wrapper::export_vst3!();
#[cfg(target_os = "macos")]
clap_wrapper::export_auv2!();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_gui_preview_smoke() {
        let model = PassiveAggressiveGuiModel {
            params: Arc::new(ParamStore::default()),
            bridge: Arc::new(GuiBridge::new()),
        };

        model.set_param(100, 1.0); model.set_param(101, 0.0); model.set_param(102, 3.0); model.set_param(103, 0.65); model.set_param(104, 0.70);
        model.set_param(110, 2.0); model.set_param(111, 1.0); model.set_param(112, 2.0); model.set_param(113, 0.45);
        model.set_param(130, 1.0); model.set_param(131, 0.0); model.set_param(132, 8.0); model.set_param(133, 0.55);
        model.set_param(3, 0.35); model.set_param(5, 1.0);
        
        let spec = model.spec();
        let mut pm = sp_gui::tiny_skia::Pixmap::new(spec.width * 2, spec.height * 2).unwrap();
        model.set_display_mode_feel(true);
        sp_gui::render_plugin(&model, &mut pm, 2.0);
        assert!(pm.pixels().iter().any(|px| px.red() > 150 && px.green() > 120));
        if std::env::var_os("SP_GUI_DUMP").is_some() {
            let dir = std::path::Path::new("/tmp/sp_gui_previews");
            sp_gui::render_to_png(&model, 2.0, &dir.join("passive-aggressive_feel_2x.png")).unwrap();
            model.set_display_mode_feel(false);
            sp_gui::render_to_png(&model, 2.0, &dir.join("passive-aggressive_specs_2x.png")).unwrap();
        }
    }
}
