//! Native Windows OLE Drag-Out (`DoDragDrop` + COM `IDataObject` / `IDropSource` with `CF_HDROP`).
//! Copy-only (`DROPEFFECT_COPY`) so managed library files are never moved or deleted by drop targets.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragOutOutcome {
    Copied,
    Cancelled,
    Failed,
}

#[cfg(target_os = "windows")]
mod imp {
    use super::DragOutOutcome;
    use core::ffi::c_void;
    use core::ptr;
    use core::sync::atomic::{AtomicU32, Ordering};
    use std::path::PathBuf;

    type Hresult = i32;
    type Bool = i32;
    type Hwnd = isize;
    type Hglobal = *mut c_void;

    const S_OK: Hresult = 0;
    const S_FALSE: Hresult = 1;
    const E_NOTIMPL: Hresult = 0x8000_4001_u32 as i32;
    const E_NOINTERFACE: Hresult = 0x8000_4002_u32 as i32;
    const E_POINTER: Hresult = 0x8000_4003_u32 as i32;
    const E_OUTOFMEMORY: Hresult = 0x8007_000E_u32 as i32;
    const DV_E_FORMATETC: Hresult = 0x8004_0064_u32 as i32;
    const OLE_E_ADVISENOTSUPPORTED: Hresult = 0x8004_0003_u32 as i32;
    const DATA_S_SAMEFORMATETC: Hresult = 0x0004_0130;
    const DRAGDROP_S_DROP: Hresult = 0x0004_0100;
    const DRAGDROP_S_CANCEL: Hresult = 0x0004_0101;
    const DRAGDROP_S_USEDEFAULTCURSORS: Hresult = 0x0004_0102;

    const CF_HDROP: u16 = 15;
    const DVASPECT_CONTENT: u32 = 1;
    const TYMED_HGLOBAL: u32 = 1;
    const DATADIR_GET: u32 = 1;
    const DROPEFFECT_COPY: u32 = 1;
    const MK_LBUTTON: u32 = 0x0001;
    const GMEM_MOVEABLE: u32 = 0x0002;
    const GMEM_ZEROINIT: u32 = 0x0040;
    const VK_LBUTTON: i32 = 0x01;
    const WM_CANCELMODE: u32 = 0x001F;
    const WM_LBUTTONUP: u32 = 0x0202;

    #[repr(C)]
    #[derive(Clone, Copy, PartialEq, Eq)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    const IID_IUNKNOWN: Guid = Guid {
        data1: 0x0000_0000,
        data2: 0x0000,
        data3: 0x0000,
        data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };
    const IID_IDROPSOURCE: Guid = Guid {
        data1: 0x0000_0121,
        data2: 0x0000,
        data3: 0x0000,
        data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };
    const IID_IDATAOBJECT: Guid = Guid {
        data1: 0x0000_010E,
        data2: 0x0000,
        data3: 0x0000,
        data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct FormatEtc {
        cf_format: u16,
        ptd: *mut c_void,
        dw_aspect: u32,
        lindex: i32,
        tymed: u32,
    }

    #[repr(C)]
    struct StgMedium {
        tymed: u32,
        h_global: Hglobal,
        p_unk_for_release: *mut c_void,
    }

    #[repr(C)]
    struct DropFiles {
        p_files: u32,
        pt_x: i32,
        pt_y: i32,
        f_nc: i32,
        f_wide: i32,
    }

    #[link(name = "ole32")]
    extern "system" {
        fn OleInitialize(pv_reserved: *mut c_void) -> Hresult;
        fn OleUninitialize();
        fn DoDragDrop(
            p_data_obj: *mut c_void,
            p_drop_source: *mut c_void,
            dw_ok_effects: u32,
            pdw_effect: *mut u32,
        ) -> Hresult;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalAlloc(u_flags: u32, dw_bytes: usize) -> Hglobal;
        fn GlobalLock(h_mem: Hglobal) -> *mut c_void;
        fn GlobalUnlock(h_mem: Hglobal) -> Bool;
        fn GlobalFree(h_mem: Hglobal) -> Hglobal;
    }

    #[link(name = "shell32")]
    extern "system" {
        fn SHCreateStdEnumFmtEtc(
            cfmt: u32,
            afmt: *const FormatEtc,
            ppenum_format_etc: *mut *mut c_void,
        ) -> Hresult;
    }

    #[link(name = "user32")]
    extern "system" {
        fn GetAsyncKeyState(v_key: i32) -> i16;
        fn PostMessageW(hwnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> Bool;
        fn ReleaseCapture() -> Bool;
    }

    pub fn is_left_mouse_down() -> bool {
        unsafe { (GetAsyncKeyState(VK_LBUTTON) as u16 & 0x8000) != 0 }
    }

    pub fn send_mouse_release(hwnd: isize) {
        unsafe {
            let _ = ReleaseCapture();
            let _ = PostMessageW(hwnd, WM_CANCELMODE, 0, 0);
            let _ = PostMessageW(hwnd, WM_LBUTTONUP, 0, 0);
        }
    }

    fn normalize_win_path(p: &PathBuf) -> Option<String> {
        if !p.exists() || !p.is_file() {
            return None;
        }
        let abs = std::fs::canonicalize(p).unwrap_or_else(|_| p.clone());
        let mut s = abs.to_string_lossy().replace('/', "\\");
        if let Some(rest) = s.strip_prefix("\\\\?\\UNC\\") {
            s = format!("\\\\{}", rest);
        } else if let Some(rest) = s.strip_prefix("\\\\?\\") {
            s = rest.to_string();
        }
        Some(s)
    }

    fn build_hdrop_hglobal(paths: &[String]) -> Hglobal {
        let mut wide_buf: Vec<u16> = Vec::new();
        for path in paths {
            wide_buf.extend(path.encode_utf16());
            wide_buf.push(0);
        }
        wide_buf.push(0);

        let header_size = core::mem::size_of::<DropFiles>();
        let data_bytes = wide_buf.len() * core::mem::size_of::<u16>();
        let total = header_size + data_bytes;

        unsafe {
            let h = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, total);
            if h.is_null() {
                return ptr::null_mut();
            }
            let base = GlobalLock(h).cast::<u8>();
            if base.is_null() {
                let _ = GlobalFree(h);
                return ptr::null_mut();
            }
            let df = DropFiles {
                p_files: header_size as u32,
                pt_x: 0,
                pt_y: 0,
                f_nc: 0,
                f_wide: 1,
            };
            ptr::write_unaligned(base.cast::<DropFiles>(), df);
            ptr::copy_nonoverlapping(
                wide_buf.as_ptr().cast::<u8>(),
                base.add(header_size),
                data_bytes,
            );
            let _ = GlobalUnlock(h);
            h
        }
    }

    fn matches_hdrop(fmt: *const FormatEtc) -> bool {
        if fmt.is_null() {
            return false;
        }
        let f = unsafe { &*fmt };
        f.cf_format == CF_HDROP
            && f.dw_aspect == DVASPECT_CONTENT
            && (f.tymed & TYMED_HGLOBAL) != 0
    }

    // ---- COM IDropSource ----

    #[repr(C)]
    struct DropSourceVtbl {
        query_interface: unsafe extern "system" fn(*mut DropSource, *const Guid, *mut *mut c_void) -> Hresult,
        add_ref: unsafe extern "system" fn(*mut DropSource) -> u32,
        release: unsafe extern "system" fn(*mut DropSource) -> u32,
        query_continue_drag: unsafe extern "system" fn(*mut DropSource, Bool, u32) -> Hresult,
        give_feedback: unsafe extern "system" fn(*mut DropSource, u32) -> Hresult,
    }

    #[repr(C)]
    struct DropSource {
        vtbl: *const DropSourceVtbl,
        ref_count: AtomicU32,
    }

    unsafe extern "system" fn ds_qi(
        this: *mut DropSource,
        riid: *const Guid,
        ppv: *mut *mut c_void,
    ) -> Hresult {
        if ppv.is_null() {
            return E_POINTER;
        }
        *ppv = ptr::null_mut();
        if riid.is_null() {
            return E_NOINTERFACE;
        }
        let id = *riid;
        if id == IID_IUNKNOWN || id == IID_IDROPSOURCE {
            (*this).ref_count.fetch_add(1, Ordering::Relaxed);
            *ppv = this.cast::<c_void>();
            S_OK
        } else {
            E_NOINTERFACE
        }
    }

    unsafe extern "system" fn ds_add_ref(this: *mut DropSource) -> u32 {
        (*this).ref_count.fetch_add(1, Ordering::Relaxed) + 1
    }

    unsafe extern "system" fn ds_release(this: *mut DropSource) -> u32 {
        let prev = (*this).ref_count.fetch_sub(1, Ordering::AcqRel);
        if prev == 1 {
            drop(Box::from_raw(this));
            0
        } else {
            prev - 1
        }
    }

    unsafe extern "system" fn ds_query_continue(
        _this: *mut DropSource,
        f_escape_pressed: Bool,
        grf_key_state: u32,
    ) -> Hresult {
        if f_escape_pressed != 0 {
            DRAGDROP_S_CANCEL
        } else if (grf_key_state & MK_LBUTTON) == 0 {
            DRAGDROP_S_DROP
        } else {
            S_OK
        }
    }

    unsafe extern "system" fn ds_give_feedback(_this: *mut DropSource, _dw_effect: u32) -> Hresult {
        DRAGDROP_S_USEDEFAULTCURSORS
    }

    static DROP_SOURCE_VTBL: DropSourceVtbl = DropSourceVtbl {
        query_interface: ds_qi,
        add_ref: ds_add_ref,
        release: ds_release,
        query_continue_drag: ds_query_continue,
        give_feedback: ds_give_feedback,
    };

    // ---- COM IDataObject ----

    #[repr(C)]
    struct DataObjectVtbl {
        query_interface: unsafe extern "system" fn(*mut DataObject, *const Guid, *mut *mut c_void) -> Hresult,
        add_ref: unsafe extern "system" fn(*mut DataObject) -> u32,
        release: unsafe extern "system" fn(*mut DataObject) -> u32,
        get_data: unsafe extern "system" fn(*mut DataObject, *const FormatEtc, *mut StgMedium) -> Hresult,
        get_data_here: unsafe extern "system" fn(*mut DataObject, *const FormatEtc, *mut StgMedium) -> Hresult,
        query_get_data: unsafe extern "system" fn(*mut DataObject, *const FormatEtc) -> Hresult,
        get_canonical_format_etc: unsafe extern "system" fn(*mut DataObject, *const FormatEtc, *mut FormatEtc) -> Hresult,
        set_data: unsafe extern "system" fn(*mut DataObject, *const FormatEtc, *const StgMedium, Bool) -> Hresult,
        enum_format_etc: unsafe extern "system" fn(*mut DataObject, u32, *mut *mut c_void) -> Hresult,
        d_advise: unsafe extern "system" fn(*mut DataObject, *const FormatEtc, u32, *mut c_void, *mut u32) -> Hresult,
        d_unadvise: unsafe extern "system" fn(*mut DataObject, u32) -> Hresult,
        enum_d_advise: unsafe extern "system" fn(*mut DataObject, *mut *mut c_void) -> Hresult,
    }

    #[repr(C)]
    struct DataObject {
        vtbl: *const DataObjectVtbl,
        ref_count: AtomicU32,
        paths: Vec<String>,
    }

    unsafe extern "system" fn do_qi(
        this: *mut DataObject,
        riid: *const Guid,
        ppv: *mut *mut c_void,
    ) -> Hresult {
        if ppv.is_null() {
            return E_POINTER;
        }
        *ppv = ptr::null_mut();
        if riid.is_null() {
            return E_NOINTERFACE;
        }
        let id = *riid;
        if id == IID_IUNKNOWN || id == IID_IDATAOBJECT {
            (*this).ref_count.fetch_add(1, Ordering::Relaxed);
            *ppv = this.cast::<c_void>();
            S_OK
        } else {
            E_NOINTERFACE
        }
    }

    unsafe extern "system" fn do_add_ref(this: *mut DataObject) -> u32 {
        (*this).ref_count.fetch_add(1, Ordering::Relaxed) + 1
    }

    unsafe extern "system" fn do_release(this: *mut DataObject) -> u32 {
        let prev = (*this).ref_count.fetch_sub(1, Ordering::AcqRel);
        if prev == 1 {
            drop(Box::from_raw(this));
            0
        } else {
            prev - 1
        }
    }

    unsafe extern "system" fn do_get_data(
        this: *mut DataObject,
        pformatetc_in: *const FormatEtc,
        pmedium: *mut StgMedium,
    ) -> Hresult {
        if pmedium.is_null() {
            return E_POINTER;
        }
        *pmedium = StgMedium {
            tymed: 0,
            h_global: ptr::null_mut(),
            p_unk_for_release: ptr::null_mut(),
        };
        if !matches_hdrop(pformatetc_in) {
            return DV_E_FORMATETC;
        }
        let h = build_hdrop_hglobal(&(*this).paths);
        if h.is_null() {
            return E_OUTOFMEMORY;
        }
        *pmedium = StgMedium {
            tymed: TYMED_HGLOBAL,
            h_global: h,
            p_unk_for_release: ptr::null_mut(),
        };
        S_OK
    }

    unsafe extern "system" fn do_get_data_here(
        _this: *mut DataObject,
        _pformatetc: *const FormatEtc,
        _pmedium: *mut StgMedium,
    ) -> Hresult {
        E_NOTIMPL
    }

    unsafe extern "system" fn do_query_get_data(
        _this: *mut DataObject,
        pformatetc: *const FormatEtc,
    ) -> Hresult {
        if matches_hdrop(pformatetc) {
            S_OK
        } else {
            DV_E_FORMATETC
        }
    }

    unsafe extern "system" fn do_get_canonical(
        _this: *mut DataObject,
        pformatetc_in: *const FormatEtc,
        pformatetc_out: *mut FormatEtc,
    ) -> Hresult {
        if pformatetc_out.is_null() {
            return E_POINTER;
        }
        if !pformatetc_in.is_null() {
            *pformatetc_out = *pformatetc_in;
        }
        (*pformatetc_out).ptd = ptr::null_mut();
        DATA_S_SAMEFORMATETC
    }

    unsafe extern "system" fn do_set_data(
        _this: *mut DataObject,
        _pformatetc: *const FormatEtc,
        _pmedium: *const StgMedium,
        _f_release: Bool,
    ) -> Hresult {
        E_NOTIMPL
    }

    unsafe extern "system" fn do_enum_format_etc(
        _this: *mut DataObject,
        dw_direction: u32,
        ppenum: *mut *mut c_void,
    ) -> Hresult {
        if ppenum.is_null() {
            return E_POINTER;
        }
        *ppenum = ptr::null_mut();
        if dw_direction != DATADIR_GET {
            return E_NOTIMPL;
        }
        let fmt = FormatEtc {
            cf_format: CF_HDROP,
            ptd: ptr::null_mut(),
            dw_aspect: DVASPECT_CONTENT,
            lindex: -1,
            tymed: TYMED_HGLOBAL,
        };
        SHCreateStdEnumFmtEtc(1, &fmt, ppenum)
    }

    unsafe extern "system" fn do_d_advise(
        _this: *mut DataObject,
        _pformatetc: *const FormatEtc,
        _advf: u32,
        _padv_sink: *mut c_void,
        _pdw_conn: *mut u32,
    ) -> Hresult {
        OLE_E_ADVISENOTSUPPORTED
    }

    unsafe extern "system" fn do_d_unadvise(_this: *mut DataObject, _dw_conn: u32) -> Hresult {
        OLE_E_ADVISENOTSUPPORTED
    }

    unsafe extern "system" fn do_enum_d_advise(
        _this: *mut DataObject,
        ppenum: *mut *mut c_void,
    ) -> Hresult {
        if !ppenum.is_null() {
            *ppenum = ptr::null_mut();
        }
        OLE_E_ADVISENOTSUPPORTED
    }

    static DATA_OBJECT_VTBL: DataObjectVtbl = DataObjectVtbl {
        query_interface: do_qi,
        add_ref: do_add_ref,
        release: do_release,
        get_data: do_get_data,
        get_data_here: do_get_data_here,
        query_get_data: do_query_get_data,
        get_canonical_format_etc: do_get_canonical,
        set_data: do_set_data,
        enum_format_etc: do_enum_format_etc,
        d_advise: do_d_advise,
        d_unadvise: do_d_unadvise,
        enum_d_advise: do_enum_d_advise,
    };

    pub fn start_file_drag(hwnd: Option<isize>, paths: &[PathBuf]) -> DragOutOutcome {
        if !is_left_mouse_down() {
            return DragOutOutcome::Cancelled;
        }
        let normalized: Vec<String> = paths.iter().filter_map(normalize_win_path).collect();
        if normalized.is_empty() {
            return DragOutOutcome::Failed;
        }

        unsafe {
            let ole_hr = OleInitialize(ptr::null_mut());
            let should_uninit = ole_hr == S_OK || ole_hr == S_FALSE;

            let data_obj = Box::into_raw(Box::new(DataObject {
                vtbl: &DATA_OBJECT_VTBL,
                ref_count: AtomicU32::new(1),
                paths: normalized,
            }));
            let drop_src = Box::into_raw(Box::new(DropSource {
                vtbl: &DROP_SOURCE_VTBL,
                ref_count: AtomicU32::new(1),
            }));

            let mut effect: u32 = 0;
            let hr = DoDragDrop(
                data_obj.cast::<c_void>(),
                drop_src.cast::<c_void>(),
                DROPEFFECT_COPY,
                &mut effect,
            );

            do_release(data_obj);
            ds_release(drop_src);

            if should_uninit {
                OleUninitialize();
            }

            // Ensure winit/egui cleanly clears mouse capture and left-button state after OLE drag.
            if let Some(h) = hwnd {
                if !is_left_mouse_down() {
                    send_mouse_release(h);
                }
            }

            if hr == DRAGDROP_S_DROP && (effect & DROPEFFECT_COPY) != 0 {
                DragOutOutcome::Copied
            } else if hr == DRAGDROP_S_CANCEL || hr == DRAGDROP_S_DROP {
                DragOutOutcome::Cancelled
            } else {
                DragOutOutcome::Failed
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    use super::DragOutOutcome;
    use std::path::PathBuf;

    pub fn start_file_drag(_hwnd: Option<isize>, _paths: &[PathBuf]) -> DragOutOutcome {
        DragOutOutcome::Failed
    }

    pub fn is_left_mouse_down() -> bool {
        true
    }

    pub fn send_mouse_release(_hwnd: isize) {}
}

pub use imp::{is_left_mouse_down, send_mouse_release, start_file_drag};
