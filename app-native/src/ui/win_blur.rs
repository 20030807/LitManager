//! Native Windows 11 DWM Gaussian / Acrylic frosted blur behind the frameless translucent window.
//! Uses zero extra crates beyond `raw-window-handle` (already in `Cargo.lock`).

#[cfg(target_os = "windows")]
mod imp {
    use core::ffi::c_void;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    type Hwnd = isize;
    type Hmodule = *mut c_void;
    type FarProc = *mut c_void;
    type Bool = i32;
    type Hresult = i32;

    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWCP_DONOTROUND: u32 = 1;
    const DWMWCP_ROUND: u32 = 2;

    const WCA_ACCENT_POLICY: u32 = 19;
    const ACCENT_DISABLED: u32 = 0;
    const ACCENT_ENABLE_ACRYLICBLURBEHIND: u32 = 4;

    #[repr(C)]
    struct AccentPolicy {
        accent_state: u32,
        accent_flags: u32,
        gradient_color: u32,
        animation_id: u32,
    }

    #[repr(C)]
    struct WindowCompositionAttribData {
        attrib: u32,
        pv_data: *mut c_void,
        cb_data: usize,
    }

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: Hwnd,
            dw_attribute: u32,
            pv_attribute: *const c_void,
            cb_attribute: u32,
        ) -> Hresult;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryA(lp_lib_file_name: *const u8) -> Hmodule;
        fn GetProcAddress(h_module: Hmodule, lp_proc_name: *const u8) -> FarProc;
        fn GetCurrentProcess() -> Hwnd;
        fn SetProcessWorkingSetSize(
            h_process: Hwnd,
            dw_minimum_working_set_size: usize,
            dw_maximum_working_set_size: usize,
        ) -> Bool;
    }

    pub fn trim_working_set() {
        unsafe {
            let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
        }
    }

    pub fn extract_hwnd(frame: &eframe::Frame) -> Option<isize> {
        let wh = frame.window_handle().ok()?;
        match wh.as_raw() {
            RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
            _ => None,
        }
    }

    fn set_accent(hwnd: Hwnd, state: u32, flags: u32, gradient_color: u32) {
        type SwcaFn = unsafe extern "system" fn(Hwnd, *mut WindowCompositionAttribData) -> Bool;
        unsafe {
            let user32 = LoadLibraryA(b"user32.dll\0".as_ptr());
            if user32.is_null() {
                return;
            }
            let proc_addr = GetProcAddress(user32, b"SetWindowCompositionAttribute\0".as_ptr());
            if proc_addr.is_null() {
                return;
            }
            let swca: SwcaFn = core::mem::transmute(proc_addr);
            let mut policy = AccentPolicy {
                accent_state: state,
                accent_flags: flags,
                gradient_color,
                animation_id: 0,
            };
            let mut data = WindowCompositionAttribData {
                attrib: WCA_ACCENT_POLICY,
                pv_data: (&mut policy as *mut AccentPolicy).cast::<c_void>(),
                cb_data: core::mem::size_of::<AccentPolicy>(),
            };
            let _ = swca(hwnd, &mut data);
        }
    }

    pub fn apply_bg_blur(hwnd: isize, enabled: bool, is_dark: bool, is_maximized: bool) {
        unsafe {
            let dark_val: i32 = if is_dark { 1 } else { 0 };
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                (&dark_val as *const i32).cast::<c_void>(),
                core::mem::size_of::<i32>() as u32,
            );

            if enabled {
                let corner_pref: u32 = if is_maximized {
                    DWMWCP_DONOTROUND
                } else {
                    DWMWCP_ROUND
                };
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_WINDOW_CORNER_PREFERENCE,
                    (&corner_pref as *const u32).cast::<c_void>(),
                    core::mem::size_of::<u32>() as u32,
                );
                // DWM acrylic requires non-zero alpha; egui paints the actual theme tint at bg_opacity.
                let tint: u32 = if is_dark { 0x01_1C_18_18 } else { 0x01_FF_FF_FF };
                set_accent(hwnd, ACCENT_ENABLE_ACRYLICBLURBEHIND, 0, tint);
            } else {
                set_accent(hwnd, ACCENT_DISABLED, 0, 0);
                let corner_pref: u32 = DWMWCP_DONOTROUND;
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_WINDOW_CORNER_PREFERENCE,
                    (&corner_pref as *const u32).cast::<c_void>(),
                    core::mem::size_of::<u32>() as u32,
                );
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    pub fn extract_hwnd(_frame: &eframe::Frame) -> Option<isize> {
        None
    }

    pub fn apply_bg_blur(_hwnd: isize, _enabled: bool, _is_dark: bool, _is_maximized: bool) {}

    pub fn trim_working_set() {}
}

pub use imp::{apply_bg_blur, extract_hwnd, trim_working_set};
