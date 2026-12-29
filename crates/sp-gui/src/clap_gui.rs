//! Reusable CLAP `PluginGuiImpl` adapter backed by baseview 0.4.2.

use std::num::NonZeroIsize;
use std::ptr::NonNull;
use std::sync::Arc;

use baseview::dpi::LogicalSize;
use baseview::{Window, WindowSettings};
use clack_extensions::gui::{GuiApiType, GuiConfiguration, GuiSize};
use clack_plugin::plugin::PluginError;
use raw_window_handle::{
    AppKitWindowHandle, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle,
    XlibWindowHandle,
};

use crate::bridge::PluginModel;
use crate::window::MonumentWindowHandler;

struct RawParent(RawWindowHandle);

impl HasWindowHandle for RawParent {
    fn window_handle(&self) -> Result<WindowHandle<'_>, raw_window_handle::HandleError> {
        // SAFETY: The host guarantees the parent handle outlives the child GUI window until destroy().
        Ok(unsafe { WindowHandle::borrow_raw(self.0) })
    }
}

pub struct ClapGuiState {
    model: Arc<dyn PluginModel>,
    window: Option<Window>,
    scale: f64,
    created: bool,
}

impl ClapGuiState {
    pub fn new(model: Arc<dyn PluginModel>) -> Self {
        Self {
            model,
            window: None,
            scale: 1.0,
            created: false,
        }
    }

    pub fn is_api_supported(&self, cfg: GuiConfiguration) -> bool {
        if cfg.is_floating {
            return false;
        }
        #[cfg(target_os = "macos")]
        return cfg.api_type == GuiApiType::COCOA;
        #[cfg(target_os = "windows")]
        return cfg.api_type == GuiApiType::WIN32;
        #[cfg(all(unix, not(target_os = "macos")))]
        return cfg.api_type == GuiApiType::X11;
    }

    pub fn get_preferred_api(&self) -> Option<GuiConfiguration<'static>> {
        #[cfg(target_os = "macos")]
        return Some(GuiConfiguration { api_type: GuiApiType::COCOA, is_floating: false });
        #[cfg(target_os = "windows")]
        return Some(GuiConfiguration { api_type: GuiApiType::WIN32, is_floating: false });
        #[cfg(all(unix, not(target_os = "macos")))]
        return Some(GuiConfiguration { api_type: GuiApiType::X11, is_floating: false });
    }

    pub fn create(&mut self, cfg: GuiConfiguration) -> Result<(), PluginError> {
        if !self.is_api_supported(cfg) {
            return Err(PluginError::Message("Unsupported GUI API"));
        }
        self.created = true;
        Ok(())
    }

    pub fn destroy(&mut self) {
        self.window.take();
        self.created = false;
    }

    pub fn set_scale(&mut self, scale: f64) -> Result<(), PluginError> {
        if scale.is_finite() && scale > 0.25 {
            self.scale = scale;
        }
        Ok(())
    }

    pub fn get_size(&self) -> Option<GuiSize> {
        let spec = self.model.spec();
        #[cfg(target_os = "macos")]
        {
            Some(GuiSize { width: spec.width, height: spec.height })
        }
        #[cfg(not(target_os = "macos"))]
        {
            Some(GuiSize {
                width: ((spec.width as f64) * self.scale).round().max(1.0) as u32,
                height: ((spec.height as f64) * self.scale).round().max(1.0) as u32,
            })
        }
    }

    pub fn set_size(&mut self, size: GuiSize) -> Result<(), PluginError> {
        if let Some(win) = self.window.as_ref() {
            let _ = win.resize(LogicalSize::new(
                (size.width as f64) / self.scale.max(0.25),
                (size.height as f64) / self.scale.max(0.25),
            ));
        }
        Ok(())
    }

    pub fn set_parent(&mut self, parent: clack_extensions::gui::Window) -> Result<(), PluginError> {
        if !self.created {
            return Err(PluginError::Message("GUI not created"));
        }
        let raw = extract_raw_parent(parent)?;
        let spec = self.model.spec();
        let model = Arc::clone(&self.model);

        if let Some(win) = self.window.as_ref() {
            let _ = win.set_parent(&RawParent(raw));
            return Ok(());
        }

        let settings = WindowSettings::new()
            .with_title(spec.name)
            .with_size(LogicalSize::new(spec.width as f64, spec.height as f64))
            .with_parent(&RawParent(raw))
            .with_resizable(false)
            .with_fallback_scale_factor(self.scale);

        let win = Window::create(settings, move |ctx| Ok(MonumentWindowHandler::new(model, ctx)))
            .map_err(|_| PluginError::Message("Failed creating native plugin GUI window"))?;
        self.window = Some(win);
        Ok(())
    }

    pub fn show(&mut self) -> Result<(), PluginError> {
        if let Some(win) = self.window.as_ref() {
            let _ = win.show();
        }
        Ok(())
    }

    pub fn hide(&mut self) -> Result<(), PluginError> {
        if let Some(win) = self.window.as_ref() {
            let _ = win.hide();
        }
        Ok(())
    }
}

fn extract_raw_parent(parent: clack_extensions::gui::Window) -> Result<RawWindowHandle, PluginError> {
    #[cfg(target_os = "macos")]
    if let Some(ptr) = parent.as_cocoa_nsview() {
        let nn = NonNull::new(ptr.cast()).ok_or(PluginError::Message("Null NSView"))?;
        return Ok(RawWindowHandle::AppKit(AppKitWindowHandle::new(nn)));
    }
    #[cfg(target_os = "windows")]
    if let Some(ptr) = parent.as_win32_hwnd() {
        let hwnd = NonZeroIsize::new(ptr as isize).ok_or(PluginError::Message("Null HWND"))?;
        return Ok(RawWindowHandle::Win32(Win32WindowHandle::new(hwnd)));
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    if let Some(xid) = parent.as_x11_handle() {
        return Ok(RawWindowHandle::Xlib(XlibWindowHandle::new(xid)));
    }
    let _ = (
        NonZeroIsize::new(1),
        NonNull::<std::ffi::c_void>::dangling(),
        AppKitWindowHandle::new(NonNull::dangling()),
        Win32WindowHandle::new(NonZeroIsize::new(1).unwrap()),
        XlibWindowHandle::new(0),
    );
    Err(PluginError::Message("Unsupported parent window handle"))
}
