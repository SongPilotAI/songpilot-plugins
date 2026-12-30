//! Reusable CLAP `PluginGuiImpl` adapter backed by baseview 0.4.2.

use std::num::NonZeroIsize;
use std::ptr::NonNull;
use std::sync::Arc;

use baseview::dpi::NativeSize;
use baseview::{Window, WindowSettings};
use clack_extensions::gui::{GuiApiType, GuiConfiguration, GuiSize};
use clack_plugin::host::HostSharedHandle;
use clack_plugin::plugin::PluginError;
use raw_window_handle::{
    AppKitWindowHandle, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle,
    XlibWindowHandle,
};

use crate::bridge::PluginModel;
use crate::window::{MonumentWindowHandler, WindowLifecycle};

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
    lifecycle: Arc<WindowLifecycle>,
    scale: f64,
    created: bool,
    shown: bool,
}

impl ClapGuiState {
    pub fn new(model: Arc<dyn PluginModel>) -> Self {
        Self {
            model,
            window: None,
            lifecycle: Arc::new(WindowLifecycle::new()),
            scale: 1.0,
            created: false,
            shown: false,
        }
    }

    pub fn with_host(model: Arc<dyn PluginModel>, host: HostSharedHandle<'_>) -> Self {
        model.bridge().attach_host(host);
        Self::new(model)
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
        self.shown = false;
        self.lifecycle.set_visible(false);
        if let Some(win) = self.window.take() {
            let _ = win.hide();
            self.lifecycle.request_close();
            #[cfg(all(unix, not(target_os = "macos")))]
            {
                let _ = win.request_poll();
                let deadline = std::time::Instant::now() + std::time::Duration::from_millis(250);
                while win.is_open() && std::time::Instant::now() < deadline {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
            }
            drop(win);
        }
        self.created = false;
    }

    pub fn set_scale(&mut self, scale: f64) -> Result<(), PluginError> {
        if scale.is_finite() && scale > 0.25 {
            self.scale = scale;
            #[cfg(not(target_os = "macos"))]
            if let (Some(win), Some(sz)) = (self.window.as_ref(), self.get_size()) {
                let _ = win.resize(NativeSize::new(sz.width, sz.height));
            }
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
            let _ = win.resize(NativeSize::new(size.width, size.height));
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
            if let Some(sz) = self.get_size() {
                let _ = win.resize(NativeSize::new(sz.width, sz.height));
            }
            return Ok(());
        }

        let lifecycle = Arc::new(WindowLifecycle::new());
        lifecycle.set_visible(self.shown);
        self.lifecycle = Arc::clone(&lifecycle);

        let GuiSize { width, height } = self.get_size().unwrap_or(GuiSize {
            width: spec.width,
            height: spec.height,
        });

        let settings = WindowSettings::new()
            .with_title(spec.name)
            .with_size(NativeSize::new(width, height))
            .with_parent(&RawParent(raw))
            .with_resizable(false)
            .with_fallback_scale_factor(self.scale);

        let win = Window::create(settings, move |ctx| {
            Ok(MonumentWindowHandler::new(model, ctx, lifecycle))
        })
        .map_err(|_| PluginError::Message("Failed creating native plugin GUI window"))?;
        if self.shown {
            let _ = win.show();
            let _ = win.request_poll();
        }
        self.window = Some(win);
        Ok(())
    }

    pub fn show(&mut self) -> Result<(), PluginError> {
        self.shown = true;
        self.lifecycle.set_visible(true);
        if let Some(win) = self.window.as_ref() {
            let _ = win.show();
            let _ = win.request_poll();
        }
        Ok(())
    }

    pub fn hide(&mut self) -> Result<(), PluginError> {
        self.shown = false;
        self.lifecycle.set_visible(false);
        if let Some(win) = self.window.as_ref() {
            let _ = win.hide();
        }
        Ok(())
    }
}

impl Drop for ClapGuiState {
    fn drop(&mut self) {
        self.destroy();
        self.model.bridge().detach_host();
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
