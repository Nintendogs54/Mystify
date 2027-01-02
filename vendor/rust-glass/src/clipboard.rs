use winit::event_loop::ActiveEventLoop;

pub(crate) enum Clipboard {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    System(arboard::Clipboard),
    #[cfg(any(target_os = "android", target_os = "ios"))]
    Disabled,
    #[cfg(target_os = "linux")]
    Wayland(smithay_clipboard::Clipboard),
}

impl Clipboard {
    pub fn new(el: &ActiveEventLoop) -> Option<Self> {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = el;
            // Mobile clipboard integration is provided by the native platform layer.
            Some(Self::Disabled)
        }

        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            #[cfg(target_os = "linux")]
            {
                use winit::raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
                if let Ok(RawDisplayHandle::Wayland(h)) = el.display_handle().map(|h| h.as_raw()) {
                    return Some(Self::Wayland(unsafe {
                        smithay_clipboard::Clipboard::new(h.display.as_ptr())
                    }));
                }
            }
            let _ = el;
            arboard::Clipboard::new().ok().map(Self::System)
        }
    }

    pub fn set_text(&mut self, text: String) {
        match self {
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            Self::System(c) => {
                let _ = c.set_text(text);
            }
            #[cfg(any(target_os = "android", target_os = "ios"))]
            Self::Disabled => {}
            #[cfg(target_os = "linux")]
            Self::Wayland(c) => c.store(text),
        }
    }

    pub fn text(&mut self) -> Option<String> {
        match self {
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            Self::System(c) => c.get_text().ok(),
            #[cfg(any(target_os = "android", target_os = "ios"))]
            Self::Disabled => None,
            #[cfg(target_os = "linux")]
            Self::Wayland(c) => c.load().ok(),
        }
    }
}
