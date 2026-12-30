pub mod detail;
pub mod modals;
pub mod paper_list;
pub mod sidebar;
pub mod theme;
pub mod widgets;
pub mod win_blur;
pub mod win_drag;

use crate::api::AppState;
use crate::db::{self, Category, NewAttachment, NewPaper, Paper, PaperQuery, Settings, Stats, UpdateSettings};
use crate::lan;
use crate::pdf_meta::extract_pdf_metadata;
use crate::storage;
use detail::{show_detail_panel, PaperDraft};
use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, Pos2, Rect, Sense,
    Shadow, Stroke, StrokeKind, TextureHandle, TextureOptions, Vec2,
};
use modals::{show_batch_delete_modal, show_delete_modal, show_lan_modal, show_settings_modal};
use paper_list::show_paper_list_column;
use sidebar::show_sidebar;
use std::collections::HashSet;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use theme::{apply_egui_style, palette_for_theme, palette_with_opacity, setup_fonts};
use widgets::{
    animate_button, centered_row, icon_button, lerp_color, paint_apple_hover_sheen,
    paint_click_fx, paint_icon, primary_button, scale_rect_center, with_alpha, AppleIcon,
};
use uuid::Uuid;

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

pub struct LitManagerApp {
    state: AppState,
    dirty: Arc<AtomicBool>,

    papers: Vec<Paper>,
    categories: Vec<Category>,
    stats: Stats,
    settings: Settings,

    view: String,
    selected_cat: Option<String>,
    selected_tag: Option<String>,
    date_filter: String,
    last_date_filter: String,
    all_tags: Vec<(String, i64)>,
    available_years: Vec<i32>,
    query: String,
    last_query: String,
    sort: String,
    last_sort: String,
    selected_paper_id: Option<String>,
    detail_tab: usize,

    draft: PaperDraft,
    att_box_rect: Option<Rect>,

    adding_cat: bool,
    new_cat_name: String,
    new_cat_color: String,
    renaming_cat_id: Option<String>,
    rename_draft: String,

    show_lan_modal: bool,
    show_settings_modal: bool,
    modal_open_time: f64,
    sidebar_collapsed: bool,
    search_focused: bool,
    multi_select_mode: bool,
    selected_ids: HashSet<String>,
    confirm_delete: Option<Paper>,
    confirm_batch_delete: Option<Vec<Paper>>,
    pin_draft: String,
    lan_info_cache: Option<(String, lan::LanInfo)>,
    qr_texture: Option<TextureHandle>,

    toast: Option<(String, Instant, Instant)>,
    last_applied_theme: String,
    hwnd: Option<isize>,
    last_blur_state: Option<(bool, bool, bool)>,
    started_at: Instant,
    startup_trimmed: bool,
    was_minimized: bool,
    ignore_drops_until: Option<Instant>,
    drag_arm_ready: bool,
    drag_cooldown_until: Option<Instant>,
    last_heal_post: Option<Instant>,
}

impl LitManagerApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        state: AppState,
        dirty: Arc<AtomicBool>,
    ) -> Self {
        setup_fonts(&cc.egui_ctx);
        cc.egui_ctx.set_zoom_factor(1.0);

        let settings = {
            let conn = state.db.lock().unwrap();
            db::get_settings(&conn).unwrap_or(Settings {
                storage_mode: "managed".to_string(),
                lan_enabled: true,
                lan_port: state.port,
                lan_pin_enabled: false,
                lan_pin: String::new(),
                theme: "apple-light".to_string(),
                preferred_ip: String::new(),
                bg_opacity: 1.0,
                bg_blur: false,
            })
        };

        let init_theme = settings.theme.clone();
        let pin_draft = settings.lan_pin.clone();
        let palette = palette_for_theme(&init_theme);
        apply_egui_style(&cc.egui_ctx, &palette);

        let mut app = Self {
            state,
            dirty,
            papers: Vec::new(),
            categories: Vec::new(),
            stats: Stats {
                total: 0,
                unread: 0,
                read: 0,
                starred: 0,
                with_attachments: 0,
                with_translation: 0,
            },
            pin_draft,
            last_applied_theme: init_theme,
            settings,
            view: "all".to_string(),
            selected_cat: None,
            selected_tag: None,
            date_filter: "all".to_string(),
            last_date_filter: "all".to_string(),
            all_tags: Vec::new(),
            available_years: Vec::new(),
            query: String::new(),
            last_query: String::new(),
            sort: "created_desc".to_string(),
            last_sort: "created_desc".to_string(),
            selected_paper_id: None,
            detail_tab: 0,
            draft: PaperDraft::default(),
            att_box_rect: None,
            adding_cat: false,
            new_cat_name: String::new(),
            new_cat_color: "#3478f6".to_string(),
            renaming_cat_id: None,
            rename_draft: String::new(),
            show_lan_modal: false,
            show_settings_modal: false,
            modal_open_time: -10.0,
            sidebar_collapsed: false,
            search_focused: false,
            multi_select_mode: false,
            selected_ids: HashSet::new(),
            confirm_delete: None,
            confirm_batch_delete: None,
            lan_info_cache: None,
            qr_texture: None,
            toast: None,
            hwnd: None,
            last_blur_state: None,
            started_at: Instant::now(),
            startup_trimmed: false,
            was_minimized: false,
            ignore_drops_until: None,
            drag_arm_ready: true,
            drag_cooldown_until: None,
            last_heal_post: None,
        };
        app.reload_from_db();
        if let Some(first) = app.papers.first() {
            app.selected_paper_id = Some(first.id.clone());
            app.draft.load_from(first);
        }
        app
    }

    fn show_toast(&mut self, msg: impl Into<String>) {
        let now = Instant::now();
        self.toast = Some((msg.into(), now, now + Duration::from_millis(2800)));
    }

    fn reload_from_db(&mut self) {
        let q = PaperQuery {
            view: Some(self.view.clone()),
            category_id: self.selected_cat.clone(),
            q: if self.query.trim().is_empty() {
                None
            } else {
                Some(self.query.trim().to_string())
            },
            sort: Some(self.sort.clone()),
            tag: self.selected_tag.clone(),
            date_filter: if self.date_filter == "all" {
                None
            } else {
                Some(self.date_filter.clone())
            },
        };

        let conn = self.state.db.lock().unwrap();
        if let Ok(papers) = db::list_papers(&conn, &q) {
            self.papers = papers;
        }
        if let Ok(cats) = db::list_categories(&conn) {
            self.categories = cats;
        }
        if let Ok(tags) = db::list_all_tags(&conn) {
            self.all_tags = tags;
        }
        if let Ok(years) = db::list_all_years(&conn) {
            self.available_years = years;
        }
        if let Ok(stats) = db::get_stats(&conn) {
            self.stats = stats;
        }
        if let Ok(settings) = db::get_settings(&conn) {
            self.settings = settings;
        }
        drop(conn);

        if let Some(ref sid) = self.selected_paper_id {
            if let Some(found) = self.papers.iter().find(|p| &p.id == sid) {
                if self.draft.paper_id.as_deref() != Some(sid.as_str()) {
                    self.draft.load_from(found);
                } else {
                    self.draft.tags = found.tags.clone();
                }
            }
        }
        self.selected_ids.retain(|id| self.papers.iter().any(|p| &p.id == id));
    }

    fn refresh_lan_qr(&mut self, ctx: &egui::Context) {
        let key = format!(
            "{}:{}:{}:{}:{}",
            self.settings.lan_enabled,
            self.state.port,
            self.settings.preferred_ip,
            self.settings.lan_pin_enabled,
            self.settings.lan_pin
        );
        if self.lan_info_cache.as_ref().map(|(k, _)| k.as_str()) == Some(key.as_str()) {
            return;
        }
        let info = lan::build_lan_info(
            self.settings.lan_enabled,
            self.state.port,
            &self.settings.preferred_ip,
            self.settings.lan_pin_enabled,
            &self.settings.lan_pin,
        );
        if let Some((w, h, rgba)) = lan::generate_qr_rgba(&info.url, 6) {
            let img = egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba);
            self.qr_texture = Some(ctx.load_texture("lan_qr", img, TextureOptions::NEAREST));
        }
        self.lan_info_cache = Some((key, info));
    }

    fn import_paper_paths(&mut self, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        let mode = self.settings.storage_mode.clone();
        let cat_id = self.selected_cat.clone();
        let mut count = 0usize;
        let mut last_id = None;

        for src in paths {
            if !src.exists() || !src.is_file() {
                continue;
            }
            let orig_name = src.file_name().and_then(|s| s.to_str()).unwrap_or("paper.pdf").to_string();
            let id = Uuid::new_v4().to_string();
            let meta = extract_pdf_metadata(&src);
            let (fallback_title, fallback_year) = storage::clean_filename_to_title_and_year(&orig_name);
            let title = meta.title.unwrap_or(fallback_title);
            let authors = meta.author.unwrap_or_default();
            let year = meta.year.or(fallback_year);

            let (stored_path, stored_name, file_size, final_mode) = if mode == "managed" {
                match storage::copy_managed_paper(&self.state.data_dir, &id, &src) {
                    Ok((rel, sname, sz)) => (rel, sname, sz, "managed".to_string()),
                    Err(e) => {
                        self.show_toast(format!("导入失败: {}", e));
                        continue;
                    }
                }
            } else {
                let sz = std::fs::metadata(&src).map(|m| m.len()).unwrap_or(0);
                (src.to_string_lossy().to_string(), orig_name.clone(), sz, "linked".to_string())
            };

            let np = NewPaper {
                id: id.clone(),
                title,
                authors,
                year,
                venue: String::new(),
                file_path: stored_path,
                storage_mode: final_mode,
                file_name: stored_name,
                file_size: file_size as i64,
                page_count: meta.page_count,
                category_id: cat_id.clone(),
            };
            let ok = {
                let conn = self.state.db.lock().unwrap();
                db::insert_paper(&conn, &np).is_ok()
            };
            if ok {
                count += 1;
                last_id = Some(id);
            }
        }

        if count > 0 {
            self.state.emit("papers_changed");
            self.reload_from_db();
            if let Some(lid) = last_id {
                if let Some(p) = self.papers.iter().find(|x| x.id == lid) {
                    self.selected_paper_id = Some(lid);
                    self.draft.load_from(p);
                }
            }
            self.show_toast(format!("已导入 {} 篇文献", count));
        }
    }

    fn import_attachment_paths(&mut self, paper_id: &str, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        let mode = self.settings.storage_mode.clone();
        let mut count = 0usize;

        for src in paths {
            if !src.exists() || !src.is_file() {
                continue;
            }
            let orig_name = src.file_name().and_then(|s| s.to_str()).unwrap_or("attachment").to_string();
            let id = Uuid::new_v4().to_string();
            let (stored_path, display_name, file_size, final_mode) = if mode == "managed" {
                match storage::copy_managed_attachment(&self.state.data_dir, paper_id, &src) {
                    Ok((rel, dname, sz)) => (rel, dname, sz, "managed".to_string()),
                    Err(e) => {
                        self.show_toast(format!("添加附件失败: {}", e));
                        continue;
                    }
                }
            } else {
                let sz = std::fs::metadata(&src).map(|m| m.len()).unwrap_or(0);
                (src.to_string_lossy().to_string(), orig_name.clone(), sz, "linked".to_string())
            };

            let kind = storage::guess_attachment_kind(&display_name).to_string();
            let na = NewAttachment {
                id,
                paper_id: paper_id.to_string(),
                name: display_name,
                kind,
                file_path: stored_path,
                storage_mode: final_mode,
                file_size: file_size as i64,
            };
            let ok = {
                let conn = self.state.db.lock().unwrap();
                db::insert_attachment(&conn, &na).is_ok()
            };
            if ok {
                count += 1;
            }
        }

        if count > 0 {
            self.state.emit("papers_changed");
            self.reload_from_db();
            self.show_toast(format!("已挂载 {} 个附件", count));
        }
    }

    fn open_paper(&mut self, id: &str) {
        let p_opt = {
            let conn = self.state.db.lock().unwrap();
            db::get_paper(&conn, id).ok().flatten()
        };
        if let Some(p) = p_opt {
            let abs = storage::resolve_abs_path(&self.state.data_dir, &p.file_path, &p.storage_mode);
            if !abs.exists() {
                self.show_toast("文件不存在或已被移动");
            } else if let Err(e) = open::that(&abs) {
                self.show_toast(format!("打开失败: {}", e));
            }
        }
    }

    fn reveal_paper(&mut self, id: &str) {
        let p_opt = {
            let conn = self.state.db.lock().unwrap();
            db::get_paper(&conn, id).ok().flatten()
        };
        if let Some(p) = p_opt {
            let abs = storage::resolve_abs_path(&self.state.data_dir, &p.file_path, &p.storage_mode);
            reveal_in_explorer(&abs);
        }
    }

    fn open_attachment(&mut self, id: &str) {
        let a_opt = {
            let conn = self.state.db.lock().unwrap();
            db::get_attachment(&conn, id).ok().flatten()
        };
        if let Some(a) = a_opt {
            let abs = storage::resolve_abs_path(&self.state.data_dir, &a.file_path, &a.storage_mode);
            if !abs.exists() {
                self.show_toast("附件不存在或已被移动");
            } else if let Err(e) = open::that(&abs) {
                self.show_toast(format!("打开附件失败: {}", e));
            }
        }
    }

    fn reveal_attachment(&mut self, id: &str) {
        let a_opt = {
            let conn = self.state.db.lock().unwrap();
            db::get_attachment(&conn, id).ok().flatten()
        };
        if let Some(a) = a_opt {
            let abs = storage::resolve_abs_path(&self.state.data_dir, &a.file_path, &a.storage_mode);
            reveal_in_explorer(&abs);
        }
    }

    fn drag_out_paths(&mut self, ctx: &egui::Context, paths: Vec<PathBuf>) {
        let existing: Vec<PathBuf> = paths.into_iter().filter(|p| p.exists() && p.is_file()).collect();
        if existing.is_empty() {
            self.show_toast("文件不存在或已被移动，无法拖出");
            return;
        }
        let count = existing.len();
        self.drag_arm_ready = false;
        self.ignore_drops_until = Some(Instant::now() + Duration::from_secs(60));
        let outcome = win_drag::start_file_drag(self.hwnd, &existing);
        ctx.stop_dragging();
        self.ignore_drops_until = Some(Instant::now() + Duration::from_millis(600));
        self.drag_cooldown_until = Some(Instant::now() + Duration::from_millis(350));
        ctx.request_repaint();
        if outcome == win_drag::DragOutOutcome::Copied {
            self.show_toast(format!("已拖出 {} 个文件", count));
        }
    }

    fn update_settings_db(&mut self, ctx: &egui::Context, upd: UpdateSettings) {
        let updated = {
            let conn = self.state.db.lock().unwrap();
            db::update_settings(&conn, &upd).ok()
        };
        if let Some(s) = updated {
            self.settings = s;
            self.state.emit("settings_changed");
            if self.settings.theme != self.last_applied_theme {
                self.last_applied_theme = self.settings.theme.clone();
                let palette = palette_for_theme(&self.settings.theme);
                apply_egui_style(ctx, &palette);
            }
        }
    }
}

impl eframe::App for LitManagerApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if self.hwnd.is_none() {
            self.hwnd = win_blur::extract_hwnd(frame);
        }

        if !self.startup_trimmed {
            if self.started_at.elapsed() >= Duration::from_millis(1800) {
                self.startup_trimmed = true;
                win_blur::trim_working_set();
            } else {
                ctx.request_repaint_after(Duration::from_millis(250));
            }
        }
        let is_min = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        if is_min && !self.was_minimized {
            win_blur::trim_working_set();
        }
        self.was_minimized = is_min;

        if self.dirty.swap(false, Ordering::SeqCst) {
            self.reload_from_db();
            if self.settings.theme != self.last_applied_theme {
                self.last_applied_theme = self.settings.theme.clone();
                let pal = palette_for_theme(&self.settings.theme);
                apply_egui_style(ctx, &pal);
            }
        }

        if self.query != self.last_query
            || self.sort != self.last_sort
            || self.date_filter != self.last_date_filter
        {
            self.last_query = self.query.clone();
            self.last_sort = self.sort.clone();
            self.last_date_filter = self.date_filter.clone();
            self.reload_from_db();
        }

        let p = palette_with_opacity(&self.settings.theme, self.settings.bg_opacity);
        if ctx.style().visuals.dark_mode != p.is_dark {
            apply_egui_style(ctx, &p);
        }

        let screen = ctx.screen_rect();
        let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let blur_active = self.settings.bg_blur && self.settings.bg_opacity < 0.995;
        let desired_blur = (blur_active, p.is_dark, is_max);
        if self.last_blur_state != Some(desired_blur) {
            if let Some(hwnd) = self.hwnd {
                win_blur::apply_bg_blur(hwnd, blur_active, p.is_dark, is_max);
                self.last_blur_state = Some(desired_blur);
            }
        }
        let corner_r: u8 = if is_max { 0 } else if blur_active { 8 } else { 14 };
        let shell_rect = if is_max { screen } else { screen.shrink(0.5) };
        let shell_cr = CornerRadius::same(corner_r);

        // Frameless window edge/corner resize handles when not maximized
        if !is_max
            && !self.show_lan_modal
            && !self.show_settings_modal
            && self.confirm_delete.is_none()
            && self.confirm_batch_delete.is_none()
        {
            if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) {
                let edge = 5.0;
                let corner = 11.0;
                let left = pos.x <= screen.left() + edge;
                let right = pos.x >= screen.right() - edge;
                let top = pos.y <= screen.top() + edge;
                let bot = pos.y >= screen.bottom() - edge;
                let c_left = pos.x <= screen.left() + corner;
                let c_right = pos.x >= screen.right() - corner;
                let c_top = pos.y <= screen.top() + corner;
                let c_bot = pos.y >= screen.bottom() - corner;

                let dir = if (c_left && c_top) || (left && c_top) || (c_left && top) {
                    Some((egui::ResizeDirection::NorthWest, egui::CursorIcon::ResizeNorthWest))
                } else if (c_right && c_top) || (right && c_top) || (c_right && top) {
                    Some((egui::ResizeDirection::NorthEast, egui::CursorIcon::ResizeNorthEast))
                } else if (c_left && c_bot) || (left && c_bot) || (c_left && bot) {
                    Some((egui::ResizeDirection::SouthWest, egui::CursorIcon::ResizeSouthWest))
                } else if (c_right && c_bot) || (right && c_bot) || (c_right && bot) {
                    Some((egui::ResizeDirection::SouthEast, egui::CursorIcon::ResizeSouthEast))
                } else if left {
                    Some((egui::ResizeDirection::West, egui::CursorIcon::ResizeWest))
                } else if right {
                    Some((egui::ResizeDirection::East, egui::CursorIcon::ResizeEast))
                } else if top {
                    Some((egui::ResizeDirection::North, egui::CursorIcon::ResizeNorth))
                } else if bot {
                    Some((egui::ResizeDirection::South, egui::CursorIcon::ResizeSouth))
                } else {
                    None
                };
                if let Some((rd, cur)) = dir {
                    ctx.set_cursor_icon(cur);
                    if ctx.input(|i| i.pointer.primary_pressed()) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(rd));
                    }
                }
            }
        }

        // Ctrl+B shortcut toggles collapsible sidebar
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::B)) {
            self.sidebar_collapsed = !self.sidebar_collapsed;
        }
        // Escape exits multi-select mode when no modal or floating popover is open
        let any_popover_open = ctx.data(|d| {
            d.get_temp::<bool>(egui::Id::new("batch_cat_menu_open")).unwrap_or(false)
                || d.get_temp::<bool>(egui::Id::new("batch_tag_menu_open")).unwrap_or(false)
                || d.get_temp::<bool>(egui::Id::new("date_filter_menu_open")).unwrap_or(false)
                || d.get_temp::<String>(egui::Id::new("detail_tag_pop_paper")).is_some()
        });
        if self.multi_select_mode
            && !any_popover_open
            && !self.show_lan_modal
            && !self.show_settings_modal
            && self.confirm_delete.is_none()
            && self.confirm_batch_delete.is_none()
            && ctx.input(|i| i.key_pressed(egui::Key::Escape))
        {
            self.multi_select_mode = false;
            self.selected_ids.clear();
        }
        let sb_t = ctx.animate_bool_with_time(
            egui::Id::new("sidebar_open_anim"),
            !self.sidebar_collapsed,
            0.22,
        );

        // Self-healing guard against stale egui/winit drag state after OLE DoDragDrop returns.
        let phys_down = win_drag::is_left_mouse_down();
        let egui_down = ctx.input(|i| i.pointer.primary_down());
        if !phys_down && (egui_down || ctx.dragged_id().is_some()) {
            ctx.stop_dragging();
            if let Some(h) = self.hwnd {
                if self
                    .last_heal_post
                    .map(|t| t.elapsed() > Duration::from_millis(80))
                    .unwrap_or(true)
                {
                    win_drag::send_mouse_release(h);
                    self.last_heal_post = Some(Instant::now());
                }
            }
            ctx.request_repaint();
        }
        let cooldown_done = self
            .drag_cooldown_until
            .map(|t| Instant::now() >= t)
            .unwrap_or(true);
        if !self.drag_arm_ready && !phys_down && !egui_down && cooldown_done {
            self.drag_arm_ready = true;
        }
        let can_drag_out = self.drag_arm_ready && phys_down && cooldown_done;

        // Drag & drop handling (suppressed while dragging files out of LitManager)
        let suppress_drop = self
            .ignore_drops_until
            .map(|t| Instant::now() < t)
            .unwrap_or(false);
        let hovering_files = !suppress_drop && ctx.input(|i| !i.raw.hovered_files.is_empty());
        let pointer_pos = ctx.input(|i| i.pointer.hover_pos().or(i.pointer.latest_pos()));
        let att_hover = hovering_files
            && self.selected_paper_id.is_some()
            && self
                .att_box_rect
                .zip(pointer_pos)
                .map(|(r, pos)| r.contains(pos))
                .unwrap_or(false);

        let dropped: Vec<PathBuf> = if suppress_drop {
            Vec::new()
        } else {
            ctx.input(|i| {
                i.raw
                    .dropped_files
                    .iter()
                    .filter_map(|f| f.path.clone())
                    .collect()
            })
        };
        if !dropped.is_empty() {
            let drop_on_att = self.selected_paper_id.is_some()
                && self
                    .att_box_rect
                    .zip(pointer_pos)
                    .map(|(r, pos)| r.contains(pos))
                    .unwrap_or(false);
            if drop_on_att {
                if let Some(pid) = self.selected_paper_id.clone() {
                    self.import_attachment_paths(&pid, dropped);
                }
            } else {
                self.import_paper_paths(dropped);
            }
        }

        // Disjoint panels paint their own translucent surfaces directly so opacity never double-stacks.
        let full_sidebar_w = 224.0;
        let visible_sidebar_w = full_sidebar_w * sb_t;
        let topbar_h = 58.0;
        let right_w = (shell_rect.width() * 0.30).clamp(320.0, 396.0);
        let main_left = shell_rect.left() + visible_sidebar_w;
        let main_w = (shell_rect.right() - main_left).max(400.0);
        let list_w = (main_w - right_w).max(280.0);

        let sidebar_slide_x = shell_rect.left() - (1.0 - sb_t) * full_sidebar_w;
        let sidebar_rect = Rect::from_min_size(
            Pos2::new(sidebar_slide_x, shell_rect.top()),
            Vec2::new(full_sidebar_w, shell_rect.height()),
        );
        let sidebar_clip = Rect::from_min_size(
            shell_rect.min,
            Vec2::new(visible_sidebar_w, shell_rect.height()),
        );

        let topbar_rect = Rect::from_min_size(Pos2::new(main_left, shell_rect.top()), Vec2::new(main_w, topbar_h));
        let list_rect = Rect::from_min_size(
            Pos2::new(main_left, shell_rect.top() + topbar_h),
            Vec2::new(list_w, shell_rect.height() - topbar_h),
        );
        let detail_rect = Rect::from_min_size(
            Pos2::new(list_rect.right(), shell_rect.top() + topbar_h),
            Vec2::new(right_w, shell_rect.height() - topbar_h),
        );

        egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ctx, |ui| {
                // 1. Left Collapsible Sidebar (#F5F5F7)
                if sb_t > 0.02 {
                    let s_act = show_sidebar(
                        ui,
                        sidebar_rect,
                        sidebar_clip,
                        corner_r,
                        &p,
                        &self.stats,
                        &self.categories,
                        &self.all_tags,
                        &self.view,
                        self.selected_cat.as_deref(),
                        self.selected_tag.as_deref(),
                        &mut self.adding_cat,
                        &mut self.new_cat_name,
                        &mut self.new_cat_color,
                        &mut self.renaming_cat_id,
                        &mut self.rename_draft,
                    );
                    if let Some(c) = s_act.select_category {
                        self.selected_cat = c;
                        self.reload_from_db();
                    }
                    if let Some(t) = s_act.select_tag {
                        self.selected_tag = t;
                        self.reload_from_db();
                    }
                    if let Some(v) = s_act.select_view {
                        self.view = v;
                        self.reload_from_db();
                    }
                    if let Some((name, color)) = s_act.create_category {
                        let ok = {
                            let conn = self.state.db.lock().unwrap();
                            db::create_category(&conn, &name, Some(&color)).is_ok()
                        };
                        if ok {
                            self.state.emit("categories_changed");
                            self.reload_from_db();
                            self.show_toast(format!("已创建分类“{}”", name));
                        }
                    }
                    if let Some((id, name)) = s_act.rename_category {
                        {
                            let conn = self.state.db.lock().unwrap();
                            let _ = db::update_category(&conn, &id, Some(&name), None);
                        }
                        self.state.emit("categories_changed");
                        self.reload_from_db();
                    }
                    if let Some(id) = s_act.delete_category {
                        {
                            let conn = self.state.db.lock().unwrap();
                            let _ = db::delete_category(&conn, &id);
                        }
                        if self.selected_cat.as_deref() == Some(id.as_str()) {
                            self.selected_cat = None;
                        }
                        self.state.emit("categories_changed");
                        self.state.emit("papers_changed");
                        self.reload_from_db();
                    }
                    if s_act.open_lan_modal {
                        self.show_lan_modal = true;
                        self.modal_open_time = ctx.input(|i| i.time);
                        self.pin_draft = self.settings.lan_pin.clone();
                    }
                    if s_act.open_settings {
                        self.show_settings_modal = true;
                        self.modal_open_time = ctx.input(|i| i.time);
                    }
                }

                // 2. Unified Top Toolbar spanning List + Detail (Mockup 1 Match!)
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(topbar_rect), |ui| {
                    let tp = ui.painter();
                    tp.rect_filled(
                        topbar_rect,
                        CornerRadius { nw: if sb_t < 0.02 { corner_r } else { 0 }, sw: 0, ne: corner_r, se: 0 },
                        p.main_bg,
                    );
                    tp.line_segment(
                        [Pos2::new(topbar_rect.left(), topbar_rect.bottom()), Pos2::new(topbar_rect.right(), topbar_rect.bottom())],
                        Stroke::new(1.0_f32, p.divider),
                    );

                    // Topbar empty area drag & double-click maximize (placed before buttons/inputs)
                    let drag_resp = ui.interact(
                        topbar_rect,
                        egui::Id::new("topbar_drag_zone"),
                        Sense::click_and_drag(),
                    );
                    if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    if drag_resp.double_clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
                    }

                    // Window controls live on the right capsule, so left padding stays constant
                    let left_pad = 16.0;
                    let t_inner = Rect::from_min_max(
                        Pos2::new(topbar_rect.left() + left_pad, topbar_rect.top()),
                        Pos2::new(topbar_rect.right() - 14.0, topbar_rect.bottom()),
                    );
                    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(t_inner), |ui| {
                        centered_row(ui, topbar_h, |ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;

                            if icon_button(
                                ui,
                                AppleIcon::Sidebar,
                                34.0,
                                17.0,
                                if !self.sidebar_collapsed { p.accent } else { p.text_secondary },
                                p.accent_soft,
                                if self.sidebar_collapsed { "展开侧栏 (Ctrl+B)" } else { "折叠侧栏 (Ctrl+B)" },
                            )
                            .clicked()
                            {
                                self.sidebar_collapsed = !self.sidebar_collapsed;
                            }

                            // Spotlight Search Capsule: subtle width expand, white bg, 1px #007AFF border & 3px soft halo
                            let foc_t = ctx.animate_bool_with_time(
                                egui::Id::new("search_focus_anim"),
                                self.search_focused,
                                0.16,
                            );
                            let right_reserve = 352.0;
                            let max_search_w = (ui.available_width() - right_reserve).max(160.0);
                            let base_search_w = max_search_w.clamp(160.0, 502.0);
                            let search_w = (base_search_w + 18.0 * foc_t).min(max_search_w);
                            let (s_rect, _) = ui.allocate_exact_size(Vec2::new(search_w, 34.0), Sense::hover());
                            let s_cr = CornerRadius::same(17);
                            let s_bg_foc = if p.is_dark { p.hover_bg } else { Color32::WHITE };
                            let s_bg = lerp_color(p.input_bg, s_bg_foc, foc_t);
                            let s_bdr = lerp_color(p.glass_border, p.accent, foc_t);
                            if foc_t > 0.01 {
                                let halo_a = (36.0 * foc_t).round() as u8;
                                ui.painter().rect_stroke(
                                    s_rect.expand(1.5),
                                    s_cr,
                                    Stroke::new(3.0_f32, with_alpha(p.accent, halo_a)),
                                    StrokeKind::Outside,
                                );
                            }
                            ui.painter().rect_filled(s_rect, s_cr, s_bg);
                            ui.painter().rect_stroke(
                                s_rect,
                                s_cr,
                                Stroke::new(1.0_f32, s_bdr),
                                StrokeKind::Inside,
                            );

                            // Fixed left search icon (tints to Apple Blue on focus)
                            paint_icon(
                                ui.painter(),
                                Pos2::new(s_rect.left() + 17.0, s_rect.center().y),
                                13.5,
                                AppleIcon::Search,
                                lerp_color(p.text_tertiary, p.accent, foc_t),
                            );

                            // Strictly bounded center TextEdit
                            let te_rect = Rect::from_min_max(
                                Pos2::new(s_rect.left() + 32.0, s_rect.top()),
                                Pos2::new(s_rect.right() - 30.0, s_rect.bottom()),
                            );
                            let mut now_focused = false;
                            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(te_rect), |ui| {
                                centered_row(ui, 34.0, |ui| {
                                    let te_resp = ui.add(
                                        egui::TextEdit::singleline(&mut self.query)
                                            .frame(false)
                                            .background_color(Color32::TRANSPARENT)
                                            .text_color(p.text_primary)
                                            .vertical_align(Align::Center)
                                            .hint_text("搜索文献名称、作者、标签或附件…")
                                            .desired_width(te_rect.width()),
                                    );
                                    now_focused = te_resp.has_focus();
                                });
                            });
                            self.search_focused = now_focused;

                            // Exact centered clear × button pinned to right center of search capsule
                            if !self.query.is_empty() {
                                let clear_rect = Rect::from_center_size(
                                    Pos2::new(s_rect.right() - 16.0, s_rect.center().y),
                                    Vec2::splat(20.0),
                                );
                                let c_resp = ui.interact(
                                    clear_rect,
                                    egui::Id::new("search_clear_btn"),
                                    Sense::click(),
                                );
                                let (chov, cprs) = animate_button(ui, &c_resp);
                                let c_dr = scale_rect_center(clear_rect, 1.0 - cprs * 0.06);
                                let c_cr = CornerRadius::same(10);
                                if chov > 0.01 {
                                    let bg = lerp_color(
                                        Color32::TRANSPARENT,
                                        if p.is_dark { p.hover_bg } else { Color32::from_rgb(226, 230, 236) },
                                        chov,
                                    );
                                    ui.painter().circle_filled(c_dr.center(), 9.5, bg);
                                }
                                let _ = paint_click_fx(ui, ui.painter(), c_dr, c_cr, &c_resp, p.accent);
                                paint_icon(
                                    ui.painter(),
                                    c_dr.center(),
                                    9.5,
                                    AppleIcon::Close,
                                    lerp_color(p.text_tertiary, p.text_primary, chov),
                                );
                                if c_resp.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                if c_resp.on_hover_text("清空搜索").clicked() {
                                    self.query.clear();
                                }
                            }

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 7.0;

                                // 1. Frosted Right-Side Window Control Capsule ([ − | □ | × ])
                                let (cap_rect, _) = ui.allocate_exact_size(Vec2::new(96.0, 34.0), Sense::hover());
                                let cap_cr = CornerRadius::same(17);
                                ui.painter().rect_filled(cap_rect, cap_cr, p.soft_surface);
                                ui.painter().rect_stroke(
                                    cap_rect,
                                    cap_cr,
                                    Stroke::new(1.0_f32, p.glass_border),
                                    StrokeKind::Inside,
                                );

                                let btn_defs = [
                                    (
                                        "win_min",
                                        cap_rect.left() + 17.0,
                                        AppleIcon::Minimize,
                                        Color32::from_rgb(254, 188, 46),
                                        Color32::from_rgba_unmultiplied(254, 188, 46, 52),
                                        Color32::from_rgb(214, 142, 12),
                                        "最小化",
                                    ),
                                    (
                                        "win_max",
                                        cap_rect.center().x,
                                        if is_max { AppleIcon::Restore } else { AppleIcon::Maximize },
                                        Color32::from_rgb(40, 200, 64),
                                        Color32::from_rgba_unmultiplied(40, 200, 64, 46),
                                        Color32::from_rgb(28, 168, 52),
                                        if is_max { "还原窗口" } else { "最大化" },
                                    ),
                                    (
                                        "win_close",
                                        cap_rect.right() - 17.0,
                                        AppleIcon::Close,
                                        Color32::from_rgb(255, 69, 58),
                                        Color32::from_rgb(255, 69, 58),
                                        Color32::WHITE,
                                        "关闭",
                                    ),
                                ];

                                for (id_s, cx, icon, fx_col, hov_fill, hov_fg, tip) in btn_defs {
                                    let b_rect = Rect::from_center_size(
                                        Pos2::new(cx, cap_rect.center().y),
                                        Vec2::splat(28.0),
                                    );
                                    let resp = ui.interact(b_rect, egui::Id::new(id_s), Sense::click());
                                    let (hov, prs) = animate_button(ui, &resp);
                                    let dr = scale_rect_center(b_rect, 1.0 - prs * 0.04);
                                    let b_cr = CornerRadius::same(14);
                                    let painter = ui.painter();

                                    if hov > 0.01 {
                                        painter.rect_filled(
                                            dr,
                                            b_cr,
                                            lerp_color(Color32::TRANSPARENT, hov_fill, hov),
                                        );
                                    }
                                    paint_apple_hover_sheen(painter, dr, b_cr, hov, id_s == "win_close" || p.is_dark);
                                    let _ = paint_click_fx(ui, painter, dr, b_cr, &resp, fx_col);
                                    let fg = lerp_color(p.text_secondary, hov_fg, hov);
                                    let icon_sz = if matches!(icon, AppleIcon::Close) { 10.5 } else { 11.5 };
                                    paint_icon(
                                        painter,
                                        dr.center(),
                                        icon_sz * (1.0 + hov * 0.05 - prs * 0.04),
                                        icon,
                                        fg,
                                    );
                                    if resp.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    if resp.on_hover_text(tip).clicked() {
                                        match id_s {
                                            "win_close" => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                                            "win_min" => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
                                            _ => ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max)),
                                        }
                                    }
                                }

                                // 2. Vertical hairline divider
                                let (div_r, _) = ui.allocate_exact_size(Vec2::new(5.0, 18.0), Sense::hover());
                                ui.painter().line_segment(
                                    [Pos2::new(div_r.center().x, div_r.top()), Pos2::new(div_r.center().x, div_r.bottom())],
                                    Stroke::new(1.0_f32, p.divider),
                                );

                                // 3. Action buttons
                                if icon_button(ui, AppleIcon::Settings, 34.0, 16.5, p.text_secondary, p.soft_surface, "偏好设置与主题").clicked() {
                                    self.show_settings_modal = true;
                                    self.modal_open_time = ctx.input(|i| i.time);
                                }
                                if icon_button(ui, AppleIcon::Phone, 34.0, 16.5, p.text_secondary, p.soft_surface, "安卓手机扫码连接").clicked() {
                                    self.show_lan_modal = true;
                                    self.modal_open_time = ctx.input(|i| i.time);
                                    self.pin_draft = self.settings.lan_pin.clone();
                                }
                                if primary_button(ui, "导入文献", Some(AppleIcon::Plus), &p, 106.0).clicked() {
                                    if let Some(files) = rfd::FileDialog::new()
                                        .set_title("选择要导入的文献文件")
                                        .add_filter("文献与文档", &["pdf", "docx", "doc", "pptx", "ppt", "md", "txt", "caj", "epub"])
                                        .add_filter("所有文件", &["*"])
                                        .pick_files()
                                    {
                                        self.import_paper_paths(files);
                                    }
                                }
                            });
                        });
                    });
                });

                // Sidebar top header drag zone (entire non-interactive brand area)
                if sb_t > 0.25 {
                    let sb_drag = Rect::from_min_max(
                        Pos2::new(shell_rect.left(), shell_rect.top()),
                        Pos2::new(main_left, shell_rect.top() + 58.0),
                    );
                    let sd_resp = ui.interact(
                        sb_drag,
                        egui::Id::new("sidebar_top_drag_zone"),
                        Sense::click_and_drag(),
                    );
                    if sd_resp.drag_started_by(egui::PointerButton::Primary) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    if sd_resp.double_clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
                    }
                }

                // 3. Middle Apple Native Paper List Column
                let bottom_left_r = if sb_t < 0.02 { corner_r } else { 0 };
                let l_act = show_paper_list_column(
                    ui,
                    list_rect,
                    bottom_left_r,
                    &p,
                    &self.papers,
                    &self.categories,
                    &self.all_tags,
                    &self.available_years,
                    &self.view,
                    &mut self.date_filter,
                    self.selected_tag.as_deref(),
                    &mut self.sort,
                    self.selected_paper_id.as_deref(),
                    &mut self.multi_select_mode,
                    &mut self.selected_ids,
                    can_drag_out,
                );
                if let Some(t) = l_act.select_tag {
                    self.selected_tag = t;
                    self.reload_from_db();
                }
                if l_act.import_papers {
                    if let Some(files) = rfd::FileDialog::new()
                        .set_title("选择要导入的文献文件")
                        .add_filter("文献与文档", &["pdf", "docx", "doc", "pptx", "ppt", "md", "txt", "caj", "epub"])
                        .add_filter("所有文件", &["*"])
                        .pick_files()
                    {
                        self.import_paper_paths(files);
                    }
                }
                if let Some(v) = l_act.change_view {
                    self.view = v;
                    self.reload_from_db();
                }
                if let Some(id) = l_act.select_paper {
                    self.selected_paper_id = Some(id.clone());
                    if let Some(paper) = self.papers.iter().find(|x| x.id == id) {
                        self.draft.load_from(paper);
                    }
                }
                if let Some(id) = l_act.open_paper {
                    self.open_paper(&id);
                }
                if let Some(id) = l_act.reveal_paper {
                    self.reveal_paper(&id);
                }
                if let Some((id, next)) = l_act.toggle_read {
                    {
                        let conn = self.state.db.lock().unwrap();
                        let _ = db::update_paper(&conn, &id, &db::UpdatePaper { is_read: Some(next), ..Default::default() });
                    }
                    self.state.emit("papers_changed");
                    self.reload_from_db();
                    self.show_toast(if next { "阅读状态已更新 · 已标为已读" } else { "阅读状态已更新 · 已标为未读" });
                }
                if let Some((id, next)) = l_act.toggle_star {
                    {
                        let conn = self.state.db.lock().unwrap();
                        let _ = db::update_paper(&conn, &id, &db::UpdatePaper { is_starred: Some(next), ..Default::default() });
                    }
                    self.state.emit("papers_changed");
                    self.reload_from_db();
                    self.show_toast(if next { "已加入星标收藏" } else { "已取消星标" });
                }
                if let Some(pid) = l_act.add_attachment {
                    if let Some(files) = rfd::FileDialog::new()
                        .set_title("选择附加文件（中文翻译 / 汇报 PPT / 笔记等）")
                        .pick_files()
                    {
                        self.import_attachment_paths(&pid, files);
                    }
                }
                if let Some(paper) = l_act.delete_paper {
                    self.confirm_delete = Some(paper);
                    self.modal_open_time = ctx.input(|i| i.time);
                }
                if let Some((ids, next)) = l_act.batch_set_read {
                    let count = ids.len();
                    {
                        let conn = self.state.db.lock().unwrap();
                        for id in &ids {
                            let _ = db::update_paper(
                                &conn,
                                id,
                                &db::UpdatePaper {
                                    is_read: Some(next),
                                    ..Default::default()
                                },
                            );
                        }
                    }
                    self.state.emit("papers_changed");
                    self.reload_from_db();
                    self.show_toast(format!(
                        "已将 {} 篇文献标为{}",
                        count,
                        if next { "已读" } else { "未读" }
                    ));
                }
                if let Some((ids, cat_opt)) = l_act.batch_set_category {
                    let count = ids.len();
                    let cat_name = cat_opt
                        .as_deref()
                        .and_then(|cid| self.categories.iter().find(|c| c.id == cid))
                        .map(|c| c.name.clone())
                        .unwrap_or_else(|| "未分类".to_string());
                    {
                        let conn = self.state.db.lock().unwrap();
                        for id in &ids {
                            let _ = db::update_paper(
                                &conn,
                                id,
                                &db::UpdatePaper {
                                    category_id: Some(cat_opt.clone()),
                                    ..Default::default()
                                },
                            );
                        }
                    }
                    self.state.emit("papers_changed");
                    self.reload_from_db();
                    self.show_toast(format!("已将 {} 篇文献移至「{}」", count, cat_name));
                }
                if let Some((ids, raw_tag)) = l_act.batch_add_tag {
                    let added = db::parse_tags(&raw_tag);
                    if !added.is_empty() {
                        let count = ids.len();
                        let label = db::join_tags(&added);
                        {
                            let conn = self.state.db.lock().unwrap();
                            for id in &ids {
                                if let Ok(Some(paper)) = db::get_paper(&conn, id) {
                                    let mut merged = db::parse_tags(&paper.tags);
                                    for t in &added {
                                        if !merged.iter().any(|x| x.eq_ignore_ascii_case(t)) {
                                            merged.push(t.clone());
                                        }
                                    }
                                    let _ = db::update_paper(
                                        &conn,
                                        id,
                                        &db::UpdatePaper {
                                            tags: Some(db::join_tags(&merged)),
                                            ..Default::default()
                                        },
                                    );
                                }
                            }
                        }
                        self.state.emit("papers_changed");
                        self.reload_from_db();
                        self.show_toast(format!("已为 {} 篇文献添加标签「{}」", count, label));
                    }
                }
                if let Some(papers) = l_act.batch_delete {
                    if !papers.is_empty() {
                        self.confirm_batch_delete = Some(papers);
                        self.modal_open_time = ctx.input(|i| i.time);
                    }
                }
                if let Some(ids) = l_act.drag_out_papers {
                    let paths: Vec<PathBuf> = ids
                        .iter()
                        .filter_map(|id| self.papers.iter().find(|x| &x.id == id))
                        .map(|paper| {
                            storage::resolve_abs_path(
                                &self.state.data_dir,
                                &paper.file_path,
                                &paper.storage_mode,
                            )
                        })
                        .collect();
                    self.drag_out_paths(ctx, paths);
                }

                // 4. Right Inspector Panel
                let selected_paper = self
                    .selected_paper_id
                    .as_deref()
                    .and_then(|sid| self.papers.iter().find(|x| x.id == sid))
                    .cloned();
                let d_act = show_detail_panel(
                    ui,
                    detail_rect,
                    corner_r,
                    &p,
                    selected_paper.as_ref(),
                    &self.categories,
                    &self.all_tags,
                    &mut self.draft,
                    &mut self.detail_tab,
                    att_hover,
                    can_drag_out,
                );
                if d_act.att_box_rect.is_some() {
                    self.att_box_rect = d_act.att_box_rect;
                }
                if let Some(tag) = d_act.select_tag {
                    self.selected_tag = Some(tag);
                    self.reload_from_db();
                }
                if let Some((id, upd)) = d_act.update_paper {
                    let read_changed = upd.is_read;
                    let star_changed = upd.is_starred;
                    let tags_changed = upd.tags.is_some();
                    {
                        let conn = self.state.db.lock().unwrap();
                        let _ = db::update_paper(&conn, &id, &upd);
                    }
                    self.state.emit("papers_changed");
                    self.reload_from_db();
                    if let Some(nr) = read_changed {
                        self.show_toast(if nr { "阅读状态已更新 · 已标为已读" } else { "阅读状态已更新 · 已标为未读" });
                    } else if let Some(ns) = star_changed {
                        self.show_toast(if ns { "已加入星标收藏" } else { "已取消星标" });
                    } else if tags_changed {
                        self.show_toast("已更新文献标签");
                    }
                }
                if let Some(id) = d_act.open_paper {
                    self.open_paper(&id);
                }
                if let Some(id) = d_act.drag_out_paper {
                    if let Some(paper) = self.papers.iter().find(|x| x.id == id) {
                        let abs = storage::resolve_abs_path(
                            &self.state.data_dir,
                            &paper.file_path,
                            &paper.storage_mode,
                        );
                        self.drag_out_paths(ctx, vec![abs]);
                    }
                }
                if let Some(aid) = d_act.drag_out_attachment {
                    let att_opt = {
                        let conn = self.state.db.lock().unwrap();
                        db::get_attachment(&conn, &aid).ok().flatten()
                    };
                    if let Some(att) = att_opt {
                        let abs = storage::resolve_abs_path(
                            &self.state.data_dir,
                            &att.file_path,
                            &att.storage_mode,
                        );
                        self.drag_out_paths(ctx, vec![abs]);
                    }
                }
                if let Some(id) = d_act.reveal_paper {
                    self.reveal_paper(&id);
                }
                if let Some(paper) = d_act.delete_paper {
                    self.confirm_delete = Some(paper);
                    self.modal_open_time = ctx.input(|i| i.time);
                }
                if let Some(pid) = d_act.add_attachment {
                    if let Some(files) = rfd::FileDialog::new()
                        .set_title("选择附加文件（中文翻译 / 汇报 PPT / 笔记等）")
                        .pick_files()
                    {
                        self.import_attachment_paths(&pid, files);
                    }
                }
                if let Some(aid) = d_act.open_attachment {
                    self.open_attachment(&aid);
                }
                if let Some(aid) = d_act.reveal_attachment {
                    self.reveal_attachment(&aid);
                }
                if let Some((aid, kind)) = d_act.change_att_kind {
                    {
                        let conn = self.state.db.lock().unwrap();
                        let _ = db::update_attachment(&conn, &aid, &db::UpdateAttachment { name: None, kind: Some(kind) });
                    }
                    self.state.emit("papers_changed");
                    self.reload_from_db();
                }
                if let Some(att) = d_act.delete_attachment {
                    let removed = {
                        let conn = self.state.db.lock().unwrap();
                        db::delete_attachment(&conn, &att.id).ok().flatten()
                    };
                    if let Some(r) = removed {
                        storage::remove_managed_file(&self.state.data_dir, &r.file_path, &r.storage_mode);
                        self.state.emit("papers_changed");
                        self.reload_from_db();
                        self.show_toast("已移除附件");
                    }
                }

                // Thin rounded outer shell border drawn on top when not maximized
                if !is_max {
                    ui.painter().rect_stroke(
                        shell_rect,
                        shell_cr,
                        Stroke::new(1.0_f32, p.glass_border),
                        StrokeKind::Inside,
                    );
                }
            });

        // Drag-over translucent overlay
        if hovering_files && !att_hover {
            let fg = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("drag_ov")));
            let ov = shell_rect.shrink(6.0);
            fg.rect_filled(ov, CornerRadius::same(corner_r), Color32::from_rgba_unmultiplied(52, 120, 246, 26));
            fg.rect_stroke(ov, CornerRadius::same(corner_r), Stroke::new(2.0_f32, p.accent), StrokeKind::Inside);
            let card = Rect::from_center_size(screen.center(), Vec2::new(340.0, 108.0));
            fg.rect_filled(card, CornerRadius::same(20), p.glass_strong_bg);
            fg.rect_stroke(card, CornerRadius::same(20), Stroke::new(1.0_f32, p.glass_border), StrokeKind::Inside);
            fg.text(card.center() - Vec2::new(0.0, 12.0), Align2::CENTER_CENTER, "松开即可导入文献", FontId::proportional(17.5), p.text_primary);
            fg.text(card.center() + Vec2::new(0.0, 18.0), Align2::CENTER_CENTER, "拖入右侧「附加文件」区域可直接挂载中文翻译或 PPT", FontId::proportional(12.2), p.text_secondary);
        }

        // Modals
        if self.show_lan_modal {
            self.refresh_lan_qr(ctx);
            if let Some((_, ref info)) = self.lan_info_cache.clone() {
                let mr = show_lan_modal(
                    ctx,
                    &p,
                    shell_rect,
                    shell_cr,
                    self.modal_open_time,
                    &self.settings,
                    info,
                    self.qr_texture.as_ref(),
                    &mut self.pin_draft,
                );
                if mr.close {
                    self.show_lan_modal = false;
                    self.qr_texture = None;
                    self.lan_info_cache = None;
                }
                if let Some(en) = mr.toggle_lan {
                    self.update_settings_db(ctx, UpdateSettings { lan_enabled: Some(en), ..Default::default() });
                }
                if let Some(ip) = mr.change_preferred_ip {
                    self.update_settings_db(ctx, UpdateSettings { preferred_ip: Some(ip), ..Default::default() });
                }
                if let Some(pin_on) = mr.toggle_pin {
                    let pin_val = if pin_on && self.pin_draft.is_empty() {
                        let gen = format!("{}", (chrono::Utc::now().timestamp_subsec_millis() % 9000) + 1000);
                        self.pin_draft = gen.clone();
                        Some(gen)
                    } else {
                        None
                    };
                    self.update_settings_db(ctx, UpdateSettings { lan_pin_enabled: Some(pin_on), lan_pin: pin_val, ..Default::default() });
                }
                if let Some(pin) = mr.save_pin {
                    self.update_settings_db(ctx, UpdateSettings { lan_pin: Some(pin), ..Default::default() });
                    self.show_toast("访问密码已保存");
                }
                if let Some(url) = mr.copy_url {
                    ctx.copy_text(url);
                    self.show_toast("已复制手机扫码地址");
                }
            }
        }

        if self.show_settings_modal {
            let data_dir_s = self.state.data_dir.to_string_lossy().to_string();
            let mr = show_settings_modal(
                ctx,
                &p,
                shell_rect,
                shell_cr,
                self.modal_open_time,
                &self.settings,
                &data_dir_s,
            );
            if mr.close {
                self.show_settings_modal = false;
            }
            if let Some(t) = mr.change_theme {
                self.update_settings_db(ctx, UpdateSettings { theme: Some(t), ..Default::default() });
            }
            if let Some(mode) = mr.change_storage_mode {
                self.update_settings_db(ctx, UpdateSettings { storage_mode: Some(mode), ..Default::default() });
                self.show_toast("存储模式已更新");
            }
            if let Some(op) = mr.preview_bg_opacity {
                self.settings.bg_opacity = op;
            }
            if let Some(op) = mr.commit_bg_opacity {
                self.update_settings_db(ctx, UpdateSettings { bg_opacity: Some(op), ..Default::default() });
            }
            if let Some(enable) = mr.toggle_bg_blur {
                let auto_op = if enable && self.settings.bg_opacity >= 0.98 {
                    Some(0.84)
                } else {
                    None
                };
                self.update_settings_db(
                    ctx,
                    UpdateSettings {
                        bg_blur: Some(enable),
                        bg_opacity: auto_op,
                        ..Default::default()
                    },
                );
            }
            if mr.open_data_dir {
                let _ = open::that(&self.state.data_dir);
            }
        }

        if let Some(target) = self.confirm_delete.clone() {
            let (confirm, close) = show_delete_modal(
                ctx,
                &p,
                shell_rect,
                shell_cr,
                self.modal_open_time,
                &target.title,
                target.storage_mode == "managed",
            );
            if confirm {
                let removed = {
                    let conn = self.state.db.lock().unwrap();
                    db::delete_paper(&conn, &target.id).ok().flatten()
                };
                if let Some(r) = removed {
                    storage::remove_paper_dir(&self.state.data_dir, &r.id);
                    if self.selected_paper_id.as_deref() == Some(r.id.as_str()) {
                        self.selected_paper_id = None;
                        self.draft = PaperDraft::default();
                    }
                    self.state.emit("papers_changed");
                    self.reload_from_db();
                    self.show_toast("已删除文献");
                }
                self.confirm_delete = None;
            } else if close {
                self.confirm_delete = None;
            }
        }

        if let Some(targets) = self.confirm_batch_delete.clone() {
            let managed_count = targets.iter().filter(|t| t.storage_mode == "managed").count();
            let (confirm, close) = show_batch_delete_modal(
                ctx,
                &p,
                shell_rect,
                shell_cr,
                self.modal_open_time,
                targets.len(),
                managed_count,
            );
            if confirm {
                let mut deleted = 0usize;
                let mut removed_ids = Vec::with_capacity(targets.len());
                {
                    let conn = self.state.db.lock().unwrap();
                    for t in &targets {
                        if let Ok(Some(r)) = db::delete_paper(&conn, &t.id) {
                            removed_ids.push(r.id);
                            deleted += 1;
                        }
                    }
                }
                for rid in &removed_ids {
                    storage::remove_paper_dir(&self.state.data_dir, rid);
                    if self.selected_paper_id.as_deref() == Some(rid.as_str()) {
                        self.selected_paper_id = None;
                        self.draft = PaperDraft::default();
                    }
                    self.selected_ids.remove(rid);
                }
                self.state.emit("papers_changed");
                self.reload_from_db();
                if self.papers.is_empty() {
                    self.multi_select_mode = false;
                }
                self.show_toast(format!("已删除 {} 篇文献", deleted));
                self.confirm_batch_delete = None;
            } else if close {
                self.confirm_batch_delete = None;
            }
        }

        if let Some((msg, start, deadline)) = self.toast.clone() {
            let now = Instant::now();
            if now < deadline {
                let in_t = (now.duration_since(start).as_secs_f32() / 0.22).clamp(0.0, 1.0);
                let out_t = (deadline.duration_since(now).as_secs_f32() / 0.22).clamp(0.0, 1.0);
                let vis = (1.0 - (1.0 - in_t).powi(3)).min(out_t);
                let dy = -(1.0 - vis) * 6.0;
                if in_t < 1.0 || out_t < 1.0 {
                    ctx.request_repaint();
                } else {
                    ctx.request_repaint_after(Duration::from_millis(80));
                }
                let bg = with_alpha(p.glass_strong_bg, (p.glass_strong_bg.a() as f32 * vis).round() as u8);
                let bdr = with_alpha(p.glass_border, (p.glass_border.a() as f32 * vis).round() as u8);
                let sh = with_alpha(p.shadow_color, (p.shadow_color.a() as f32 * vis).round() as u8);
                let fg = with_alpha(p.text_primary, (255.0 * vis).round() as u8);
                let sc = with_alpha(p.success, (255.0 * vis).round() as u8);
                egui::Area::new(egui::Id::new("toast_area"))
                    .order(egui::Order::Tooltip)
                    .anchor(Align2::RIGHT_TOP, Vec2::new(-18.0, 68.0 + dy))
                    .show(ctx, |ui| {
                        Frame::NONE
                            .fill(bg)
                            .corner_radius(CornerRadius::same(12))
                            .stroke(Stroke::new(1.0_f32, bdr))
                            .shadow(Shadow { offset: [0, 6], blur: 18, spread: 0, color: sh })
                            .inner_margin(Margin::symmetric(14, 9))
                            .show(ui, |ui| {
                                centered_row(ui, 20.0, |ui| {
                                    ui.spacing_mut().item_spacing.x = 7.0;
                                    let (ir, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                                    paint_icon(ui.painter(), ir.center(), 13.0, AppleIcon::CheckCircle, sc);
                                    ui.label(egui::RichText::new(msg).size(12.5).color(fg));
                                });
                            });
                    });
            } else {
                self.toast = None;
            }
        }
    }
}

fn reveal_in_explorer(path: &PathBuf) {
    if !path.exists() {
        return;
    }
    #[cfg(windows)]
    {
        let _ = Command::new("explorer")
            .arg(format!("/select,{}", path.display()))
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(not(windows))]
    {
        if let Some(parent) = path.parent() {
            let _ = open::that(parent);
        }
    }
}
