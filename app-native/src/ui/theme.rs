use egui::{
    Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke,
    TextStyle, Vec2,
};
use std::sync::Arc;

#[derive(Debug, Clone, Copy)]
pub struct GlassPalette {
    pub is_dark: bool,

    pub bg_base: Color32,
    pub sidebar_bg: Color32,
    pub main_bg: Color32,
    pub soft_surface: Color32,
    pub hover_bg: Color32,
    pub selected_bg: Color32,
    pub selected_border: Color32,

    pub glass_strong_bg: Color32,
    pub glass_border: Color32,
    pub divider: Color32,
    pub shadow_color: Color32,
    pub modal_backdrop: Color32,

    pub input_bg: Color32,
    pub seg_track: Color32,
    pub pill_bg: Color32,

    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_soft: Color32,
    pub success: Color32,
    pub success_soft: Color32,
    pub danger: Color32,
    pub danger_soft: Color32,
    pub star_gold: Color32,

    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_tertiary: Color32,
}

pub fn palette_for_theme(theme: &str) -> GlassPalette {
    match theme {
        "neon-sunset" => GlassPalette {
            is_dark: true,
            bg_base: Color32::from_rgb(22, 16, 44),
            sidebar_bg: Color32::from_rgba_unmultiplied(28, 21, 52, 232),
            main_bg: Color32::from_rgba_unmultiplied(32, 24, 58, 228),
            soft_surface: Color32::from_rgba_unmultiplied(44, 34, 74, 220),
            hover_bg: Color32::from_rgba_unmultiplied(58, 45, 96, 232),
            selected_bg: Color32::from_rgba_unmultiplied(235, 118, 68, 48),
            selected_border: Color32::from_rgba_unmultiplied(255, 168, 118, 185),

            glass_strong_bg: Color32::from_rgba_unmultiplied(38, 29, 68, 250),
            glass_border: Color32::from_rgba_unmultiplied(255, 255, 255, 42),
            divider: Color32::from_rgba_unmultiplied(255, 255, 255, 26),
            shadow_color: Color32::from_rgba_unmultiplied(8, 4, 22, 110),
            modal_backdrop: Color32::from_rgba_unmultiplied(10, 6, 24, 138),

            input_bg: Color32::from_rgba_unmultiplied(18, 13, 36, 215),
            seg_track: Color32::from_rgba_unmultiplied(18, 13, 36, 200),
            pill_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 30),

            accent: Color32::from_rgb(235, 118, 68),
            accent_hover: Color32::from_rgb(250, 142, 92),
            accent_soft: Color32::from_rgba_unmultiplied(245, 130, 78, 52),
            success: Color32::from_rgb(74, 222, 128),
            success_soft: Color32::from_rgba_unmultiplied(34, 197, 94, 46),
            danger: Color32::from_rgb(255, 108, 108),
            danger_soft: Color32::from_rgba_unmultiplied(239, 68, 68, 48),
            star_gold: Color32::from_rgb(255, 198, 92),

            text_primary: Color32::WHITE,
            text_secondary: Color32::from_rgba_unmultiplied(236, 228, 252, 222),
            text_tertiary: Color32::from_rgba_unmultiplied(204, 192, 232, 178),
        },
        "aurora-night" => GlassPalette {
            is_dark: true,
            bg_base: Color32::from_rgb(28, 28, 30),         // #1C1C1E
            sidebar_bg: Color32::from_rgb(28, 28, 30),      // #1C1C1E
            main_bg: Color32::from_rgb(34, 34, 36),         // #222224
            soft_surface: Color32::from_rgb(44, 44, 46),    // #2C2C2E
            hover_bg: Color32::from_rgb(54, 54, 58),
            selected_bg: Color32::from_rgba_unmultiplied(10, 132, 255, 52),
            selected_border: Color32::from_rgba_unmultiplied(10, 132, 255, 165),

            glass_strong_bg: Color32::from_rgb(38, 38, 42),
            glass_border: Color32::from_rgba_unmultiplied(255, 255, 255, 30),
            divider: Color32::from_rgba_unmultiplied(255, 255, 255, 20),
            shadow_color: Color32::from_rgba_unmultiplied(0, 0, 0, 72),
            modal_backdrop: Color32::from_rgba_unmultiplied(0, 0, 0, 86),

            input_bg: Color32::from_rgb(44, 44, 46),        // #2C2C2E
            seg_track: Color32::from_rgb(36, 36, 38),
            pill_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 28),

            accent: Color32::from_rgb(10, 132, 255),        // #0A84FF
            accent_hover: Color32::from_rgb(56, 155, 255),  // #389BFF
            accent_soft: Color32::from_rgba_unmultiplied(10, 132, 255, 48),
            success: Color32::from_rgb(52, 199, 89),        // #34C759
            success_soft: Color32::from_rgba_unmultiplied(52, 199, 89, 40),
            danger: Color32::from_rgb(255, 69, 58),         // #FF453A
            danger_soft: Color32::from_rgba_unmultiplied(255, 69, 58, 40),
            star_gold: Color32::from_rgb(255, 159, 10),     // #FF9F0A

            text_primary: Color32::from_rgb(245, 245, 247),
            text_secondary: Color32::from_rgb(174, 174, 178),
            text_tertiary: Color32::from_rgb(134, 134, 139),
        },
        "warm-mist" => GlassPalette {
            is_dark: false,
            bg_base: Color32::from_rgb(244, 239, 232),
            sidebar_bg: Color32::from_rgb(249, 246, 241),
            main_bg: Color32::from_rgb(255, 254, 251),
            soft_surface: Color32::from_rgb(246, 242, 236),
            hover_bg: Color32::from_rgb(249, 246, 242),
            selected_bg: Color32::from_rgb(238, 242, 250),
            selected_border: Color32::from_rgb(154, 186, 242),

            glass_strong_bg: Color32::from_rgb(255, 254, 252),
            glass_border: Color32::from_rgba_unmultiplied(88, 68, 48, 28),
            divider: Color32::from_rgb(234, 228, 220),
            shadow_color: Color32::from_rgba_unmultiplied(72, 54, 34, 20),
            modal_backdrop: Color32::from_rgba_unmultiplied(28, 22, 16, 72),

            input_bg: Color32::from_rgb(246, 243, 238),
            seg_track: Color32::from_rgb(241, 237, 231),
            pill_bg: Color32::from_rgb(238, 234, 228),

            accent: Color32::from_rgb(52, 120, 246),
            accent_hover: Color32::from_rgb(37, 102, 226),
            accent_soft: Color32::from_rgb(232, 237, 247),
            success: Color32::from_rgb(52, 199, 89),
            success_soft: Color32::from_rgba_unmultiplied(52, 199, 89, 32),
            danger: Color32::from_rgb(239, 68, 68),
            danger_soft: Color32::from_rgba_unmultiplied(239, 68, 68, 26),
            star_gold: Color32::from_rgb(245, 166, 35),

            text_primary: Color32::from_rgb(29, 29, 31),
            text_secondary: Color32::from_rgb(104, 96, 88),
            text_tertiary: Color32::from_rgb(142, 134, 126),
        },
        "ice-sky" => GlassPalette {
            is_dark: false,
            bg_base: Color32::from_rgb(228, 238, 252),
            sidebar_bg: Color32::from_rgb(244, 248, 254),
            main_bg: Color32::WHITE,
            soft_surface: Color32::from_rgb(242, 246, 252),
            hover_bg: Color32::from_rgb(244, 247, 253),
            selected_bg: Color32::from_rgb(232, 239, 252),
            selected_border: Color32::from_rgb(142, 178, 244),

            glass_strong_bg: Color32::WHITE,
            glass_border: Color32::from_rgba_unmultiplied(24, 52, 102, 28),
            divider: Color32::from_rgb(228, 234, 244),
            shadow_color: Color32::from_rgba_unmultiplied(28, 58, 118, 24),
            modal_backdrop: Color32::from_rgba_unmultiplied(15, 23, 42, 68),

            input_bg: Color32::from_rgb(242, 245, 250),
            seg_track: Color32::from_rgb(238, 242, 249),
            pill_bg: Color32::from_rgb(232, 237, 247),

            accent: Color32::from_rgb(52, 120, 246),
            accent_hover: Color32::from_rgb(37, 102, 226),
            accent_soft: Color32::from_rgb(232, 237, 247),
            success: Color32::from_rgb(52, 199, 89),
            success_soft: Color32::from_rgba_unmultiplied(52, 199, 89, 32),
            danger: Color32::from_rgb(239, 68, 68),
            danger_soft: Color32::from_rgba_unmultiplied(239, 68, 68, 26),
            star_gold: Color32::from_rgb(245, 166, 35),

            text_primary: Color32::from_rgb(29, 29, 31),
            text_secondary: Color32::from_rgb(98, 106, 120),
            text_tertiary: Color32::from_rgb(138, 146, 160),
        },
        _ => GlassPalette {
            // DEFAULT: apple-light (Exact Literature Hub macOS spec)
            // 苹果蓝 #007AFF | 柔和白 #F5F5F7 | 浅蓝灰 #E8EDF7 | 状态绿 #34C759 | 文字黑 #1D1D1F
            is_dark: false,
            bg_base: Color32::from_rgb(245, 245, 247),
            sidebar_bg: Color32::from_rgb(245, 245, 247),   // #F5F5F7
            main_bg: Color32::WHITE,                        // #FFFFFF
            soft_surface: Color32::from_rgb(245, 245, 247), // #F5F5F7
            hover_bg: Color32::from_rgb(242, 246, 253),
            selected_bg: Color32::from_rgb(232, 237, 247),  // #E8EDF7
            selected_border: Color32::from_rgb(154, 194, 255),

            glass_strong_bg: Color32::WHITE,
            glass_border: Color32::from_rgb(228, 231, 237),
            divider: Color32::from_rgb(234, 236, 242),
            shadow_color: Color32::from_rgba_unmultiplied(15, 23, 42, 18),
            modal_backdrop: Color32::from_rgba_unmultiplied(15, 23, 42, 42),

            input_bg: Color32::from_rgb(245, 245, 247),     // #F5F5F7
            seg_track: Color32::from_rgb(241, 243, 247),
            pill_bg: Color32::from_rgb(232, 237, 247),      // #E8EDF7

            accent: Color32::from_rgb(0, 122, 255),         // #007AFF
            accent_hover: Color32::from_rgb(0, 102, 214),   // #0066D6
            accent_soft: Color32::from_rgb(232, 241, 255),
            success: Color32::from_rgb(52, 199, 89),        // #34C759
            success_soft: Color32::from_rgba_unmultiplied(52, 199, 89, 28),
            danger: Color32::from_rgb(255, 69, 58),         // #FF453A
            danger_soft: Color32::from_rgba_unmultiplied(255, 69, 58, 26),
            star_gold: Color32::from_rgb(255, 159, 10),     // #FF9F0A

            text_primary: Color32::from_rgb(29, 29, 31),    // #1D1D1F
            text_secondary: Color32::from_rgb(134, 134, 139), // #86868B
            text_tertiary: Color32::from_rgb(156, 160, 168),
        },
    }
}

/// Applies user-adjustable window background opacity (`0.55..=1.00`) using gamma-space
/// premultiplication matching `egui_glow`'s blend function. Modals/dropdowns stay crisp.
pub fn palette_with_opacity(theme: &str, bg_opacity: f32) -> GlassPalette {
    let mut p = palette_for_theme(theme);
    let op = bg_opacity.clamp(0.55, 1.0);
    if op >= 0.999 {
        return p;
    }
    let wa = |c: Color32, f: f32| -> Color32 {
        crate::ui::widgets::with_alpha(c, (255.0 * f.clamp(0.42, 1.0)).round() as u8)
    };
    p.bg_base = wa(p.bg_base, op);
    p.sidebar_bg = wa(p.sidebar_bg, (op * 0.93).clamp(0.48, 1.0));
    p.main_bg = wa(p.main_bg, op);
    p.soft_surface = wa(p.soft_surface, (op * 0.92).clamp(0.52, 1.0));
    p.input_bg = wa(p.input_bg, (op * 0.92).clamp(0.52, 1.0));
    p.hover_bg = wa(p.hover_bg, (op * 0.95).clamp(0.55, 1.0));
    p.glass_strong_bg = wa(p.glass_strong_bg, op.max(0.95));
    p
}

/// Low-saturation Apple macaron pastel tag colors matching the user's mockup!
pub fn pastel_tag_colors(label: &str, is_dark: bool) -> (Color32, Color32) {
    let mut hash: usize = 0;
    for b in label.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(b as usize);
    }
    if is_dark {
        match hash % 5 {
            0 => (Color32::from_rgb(147, 197, 253), Color32::from_rgba_unmultiplied(59, 130, 246, 56)),
            1 => (Color32::from_rgb(216, 180, 254), Color32::from_rgba_unmultiplied(139, 92, 246, 56)),
            2 => (Color32::from_rgb(134, 239, 172), Color32::from_rgba_unmultiplied(34, 197, 94, 52)),
            3 => (Color32::from_rgb(253, 186, 116), Color32::from_rgba_unmultiplied(249, 115, 22, 56)),
            _ => (Color32::from_rgb(196, 181, 253), Color32::from_rgba_unmultiplied(99, 102, 241, 56)),
        }
    } else {
        match hash % 5 {
            0 => (Color32::from_rgb(38, 99, 208), Color32::from_rgb(228, 238, 254)),  // Soft Blue
            1 => (Color32::from_rgb(112, 66, 196), Color32::from_rgb(240, 232, 254)), // Soft Purple
            2 => (Color32::from_rgb(24, 132, 76), Color32::from_rgb(224, 245, 232)),  // Soft Mint Green
            3 => (Color32::from_rgb(194, 102, 24), Color32::from_rgb(254, 240, 222)), // Soft Peach/Orange
            _ => (Color32::from_rgb(76, 86, 176), Color32::from_rgb(234, 236, 252)),  // Soft Indigo
        }
    }
}

pub fn attachment_kind_meta(kind: &str, is_dark: bool) -> (&'static str, &'static str, Color32, Color32) {
    if is_dark {
        match kind {
            "translation" => ("中文翻译", "译", Color32::from_rgb(122, 198, 255), Color32::from_rgba_unmultiplied(56, 152, 255, 56)),
            "slides" => ("汇报 PPT", "PPT", Color32::from_rgb(255, 196, 118), Color32::from_rgba_unmultiplied(245, 138, 64, 58)),
            "notes" => ("阅读笔记", "笔记", Color32::from_rgb(134, 239, 172), Color32::from_rgba_unmultiplied(34, 197, 94, 52)),
            "code" => ("代码数据", "代码", Color32::from_rgb(216, 180, 254), Color32::from_rgba_unmultiplied(139, 92, 246, 56)),
            _ => ("其他附件", "附件", Color32::from_rgb(226, 232, 240), Color32::from_rgba_unmultiplied(255, 255, 255, 34)),
        }
    } else {
        match kind {
            "translation" => ("中文翻译", "译", Color32::from_rgb(38, 99, 208), Color32::from_rgb(228, 238, 254)),
            "slides" => ("汇报 PPT", "PPT", Color32::from_rgb(194, 102, 24), Color32::from_rgb(254, 240, 222)),
            "notes" => ("阅读笔记", "笔记", Color32::from_rgb(24, 132, 76), Color32::from_rgb(224, 245, 232)),
            "code" => ("代码数据", "代码", Color32::from_rgb(112, 66, 196), Color32::from_rgb(240, 232, 254)),
            _ => ("其他附件", "附件", Color32::from_rgb(90, 96, 110), Color32::from_rgb(236, 239, 245)),
        }
    }
}

#[cfg(target_os = "windows")]
fn mmap_font_static(path: &str) -> Option<&'static [u8]> {
    use core::ffi::c_void;
    use std::ffi::CString;

    type Handle = isize;
    type Bool = i32;
    const GENERIC_READ: u32 = 0x8000_0000;
    const FILE_SHARE_READ: u32 = 0x0000_0001;
    const OPEN_EXISTING: u32 = 3;
    const FILE_ATTRIBUTE_NORMAL: u32 = 0x0000_0080;
    const PAGE_READONLY: u32 = 0x02;
    const FILE_MAP_READ: u32 = 0x0004;
    const INVALID_HANDLE_VALUE: Handle = -1;

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateFileA(
            lp_file_name: *const u8,
            dw_desired_access: u32,
            dw_share_mode: u32,
            lp_security_attributes: *const c_void,
            dw_creation_disposition: u32,
            dw_flags_and_attributes: u32,
            h_template_file: Handle,
        ) -> Handle;
        fn GetFileSizeEx(h_file: Handle, lp_file_size: *mut i64) -> Bool;
        fn CreateFileMappingA(
            h_file: Handle,
            lp_file_mapping_attributes: *const c_void,
            fl_protect: u32,
            dw_maximum_size_high: u32,
            dw_maximum_size_low: u32,
            lp_name: *const u8,
        ) -> Handle;
        fn MapViewOfFile(
            h_file_mapping_object: Handle,
            dw_desired_access: u32,
            dw_file_offset_high: u32,
            dw_file_offset_low: u32,
            dw_number_of_bytes_to_map: usize,
        ) -> *mut c_void;
        fn CloseHandle(h_object: Handle) -> Bool;
    }

    let c_path = CString::new(path).ok()?;
    unsafe {
        let h_file = CreateFileA(
            c_path.as_ptr().cast::<u8>(),
            GENERIC_READ,
            FILE_SHARE_READ,
            core::ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            0,
        );
        if h_file == INVALID_HANDLE_VALUE || h_file == 0 {
            return None;
        }
        let mut size: i64 = 0;
        if GetFileSizeEx(h_file, &mut size) == 0 || size <= 0 {
            let _ = CloseHandle(h_file);
            return None;
        }
        let h_map = CreateFileMappingA(
            h_file,
            core::ptr::null(),
            PAGE_READONLY,
            0,
            0,
            core::ptr::null(),
        );
        let _ = CloseHandle(h_file);
        if h_map == 0 {
            return None;
        }
        let ptr = MapViewOfFile(h_map, FILE_MAP_READ, 0, 0, 0);
        // Windows retains the mapped view until process exit after closing the mapping handle.
        let _ = CloseHandle(h_map);
        if ptr.is_null() {
            return None;
        }
        Some(core::slice::from_raw_parts(ptr.cast::<u8>(), size as usize))
    }
}

#[cfg(not(target_os = "windows"))]
fn mmap_font_static(_path: &str) -> Option<&'static [u8]> {
    None
}

fn load_system_font(candidates: &[&str]) -> Option<FontData> {
    for path in candidates {
        if let Some(bytes) = mmap_font_static(path) {
            return Some(FontData::from_static(bytes));
        }
        if let Ok(bytes) = std::fs::read(path) {
            return Some(FontData::from_owned(bytes));
        }
    }
    None
}

pub fn setup_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::empty();

    // Zero-copy OS-shared memory-mapped system fonts (avoids ~42 MB of duplicate heap copies).
    let cjk_candidates = [
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\msyhl.ttc",
        r"C:\Windows\Fonts\simhei.ttf",
        r"C:\Windows\Fonts\simsun.ttc",
    ];
    let mono_candidates = [
        r"C:\Windows\Fonts\consola.ttf",
        r"C:\Windows\Fonts\lucon.ttf",
    ];

    if let Some(data) = load_system_font(&cjk_candidates) {
        fonts.font_data.insert("cjk".to_owned(), Arc::new(data));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .push("cjk".to_owned());
    }

    if let Some(data) = load_system_font(&mono_candidates) {
        fonts.font_data.insert("mono".to_owned(), Arc::new(data));
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .push("mono".to_owned());
    }

    if fonts.font_data.contains_key("cjk") {
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .push("cjk".to_owned());
    }

    if fonts.font_data.is_empty() {
        fonts = FontDefinitions::default();
    }
    ctx.set_fonts(fonts);
}

pub fn apply_egui_style(ctx: &Context, p: &GlassPalette) {
    ctx.set_theme(if p.is_dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    ctx.options_mut(|o| {
        o.zoom_with_keyboard = false;
    });

    let mut v = if p.is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.window_fill = p.glass_strong_bg;
    v.panel_fill = Color32::TRANSPARENT;
    v.extreme_bg_color = p.input_bg;
    v.faint_bg_color = p.seg_track;
    v.override_text_color = Some(p.text_primary);
    v.selection.bg_fill = p.accent_soft;
    v.selection.stroke = Stroke::new(1.0_f32, p.accent);

    v.widgets.noninteractive.bg_fill = p.soft_surface;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.glass_border);
    v.widgets.noninteractive.corner_radius = CornerRadius::same(10);
    v.widgets.noninteractive.expansion = 0.0;

    v.widgets.inactive.bg_fill = p.input_bg;
    v.widgets.inactive.weak_bg_fill = p.input_bg;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.glass_border);
    v.widgets.inactive.corner_radius = CornerRadius::same(10);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    v.widgets.inactive.expansion = 0.0;

    v.widgets.hovered.bg_fill = p.hover_bg;
    v.widgets.hovered.weak_bg_fill = p.hover_bg;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent);
    v.widgets.hovered.corner_radius = CornerRadius::same(10);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    v.widgets.hovered.expansion = 0.0;

    v.widgets.active.bg_fill = p.accent_soft;
    v.widgets.active.weak_bg_fill = p.accent_soft;
    v.widgets.active.bg_stroke = Stroke::new(1.2_f32, p.accent);
    v.widgets.active.corner_radius = CornerRadius::same(10);
    v.widgets.active.expansion = 0.0;

    // Apply identical typography, spacing, and widget metrics to BOTH Light and Dark slots
    // so switching themes never changes UI proportions or layout scale.
    ctx.all_styles_mut(|style| {
        style.text_styles.insert(TextStyle::Heading, FontId::proportional(17.5));
        style.text_styles.insert(TextStyle::Body, FontId::proportional(13.5));
        style.text_styles.insert(TextStyle::Button, FontId::proportional(13.0));
        style.text_styles.insert(TextStyle::Small, FontId::proportional(11.5));
        style.text_styles.insert(TextStyle::Monospace, FontId::monospace(12.5));

        let mut spacing = egui::Spacing::default();
        spacing.item_spacing = Vec2::new(8.0, 6.0);
        spacing.button_padding = Vec2::new(10.0, 6.0);
        spacing.scroll.bar_width = 5.0;
        style.spacing = spacing;

        style.visuals = v.clone();
    });
}

#[allow(dead_code)]
pub fn apply_window_glass(_cc: &eframe::CreationContext<'_>, _is_dark: bool) {
    // Frameless rounded window uses native transparent viewport corners without rectangular Mica frame.
}
