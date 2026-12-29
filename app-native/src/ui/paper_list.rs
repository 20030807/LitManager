use crate::db::{Category, Paper};
use crate::ui::theme::{attachment_kind_meta, pastel_tag_colors, GlassPalette};
use crate::ui::widgets::{
    animate_button, apple_dropdown_pill, centered_row, draw_badge, filter_pill, format_bytes,
    format_short_date, icon_button, lerp_color, paint_icon, paint_paper_thumbnail,
    read_status_pill, star_button, with_alpha, AppleIcon,
};
use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Layout, Pos2, Rect, Sense, Shadow, Stroke,
    StrokeKind, Ui, Vec2,
};
use std::collections::HashMap;

pub struct ListAction {
    pub import_papers: bool,
    pub change_view: Option<String>,
    pub select_paper: Option<String>,
    pub open_paper: Option<String>,
    pub reveal_paper: Option<String>,
    pub toggle_read: Option<(String, bool)>,
    pub toggle_star: Option<(String, bool)>,
    pub add_attachment: Option<String>,
    pub delete_paper: Option<Paper>,
}

impl ListAction {
    fn none() -> Self {
        Self {
            import_papers: false,
            change_view: None,
            select_paper: None,
            open_paper: None,
            reveal_paper: None,
            toggle_read: None,
            toggle_star: None,
            add_attachment: None,
            delete_paper: None,
        }
    }
}

/// Pure white Apple native list column (minimalist dividers, miniature paper cover thumbnails,
/// soft blue #E8EDF7 selection with #3478F6 left accent bar, green #34C759 read status pill!).
#[allow(clippy::too_many_arguments)]
pub fn show_paper_list_column(
    ui: &mut Ui,
    rect: Rect,
    bottom_left_r: u8,
    p: &GlassPalette,
    papers: &[Paper],
    categories: &[Category],
    view: &str,
    sort: &mut String,
    selected_paper_id: Option<&str>,
) -> ListAction {
    let mut action = ListAction::none();
    let cat_map: HashMap<&str, &Category> = categories.iter().map(|c| (c.id.as_str(), c)).collect();

    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect), |ui| {
        let painter = ui.painter();
        painter.rect_filled(
            rect,
            CornerRadius { nw: 0, ne: 0, sw: bottom_left_r, se: 0 },
            p.main_bg,
        );
        // Right subtle vertical divider separating list from detail inspector
        painter.line_segment(
            [Pos2::new(rect.right(), rect.top()), Pos2::new(rect.right(), rect.bottom())],
            Stroke::new(1.0_f32, p.divider),
        );

        let inner = Rect::from_min_max(
            Pos2::new(rect.left() + 18.0, rect.top() + 12.0),
            Pos2::new(rect.right() - 18.0, rect.bottom() - 8.0),
        );
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.set_min_size(inner.size());
            ui.set_max_size(inner.size());

            // Filter Pills Bar matching mockup ("All", "Unread", "Read", "译文" | "Sort by: Recent")
            centered_row(ui, 34.0, |ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                for (id, label) in [
                    ("all", "全部"),
                    ("unread", "未读"),
                    ("read", "已读"),
                    ("translation", "含翻译"),
                ] {
                    let active = view == id;
                    if filter_pill(ui, label, active, p).clicked() {
                        action.change_view = Some(id.to_string());
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let sort_options = [
                        ("created_desc", "最新导入"),
                        ("unread_first", "未读优先"),
                        ("year_desc", "年份降序"),
                        ("year_asc", "年份升序"),
                        ("title", "标题 A-Z"),
                        ("updated", "最近更新"),
                    ];
                    let sort_name = sort_options
                        .iter()
                        .find(|(id, _)| *id == sort.as_str())
                        .map(|(_, lbl)| *lbl)
                        .unwrap_or("最新导入");
                    if let Some(new_sort) = apple_dropdown_pill(
                        ui,
                        "sort_dropdown",
                        "排序:",
                        sort_name,
                        &sort_options,
                        sort.as_str(),
                        p,
                    ) {
                        *sort = new_sort;
                    }
                });
            });

            ui.add_space(6.0);

            if papers.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space((inner.height() - 220.0).max(40.0) * 0.42);
                    let (br, _) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                    ui.painter().rect_filled(br, CornerRadius::same(18), p.accent_soft);
                    paint_icon(ui.painter(), br.center(), 28.0, AppleIcon::Book, p.accent);
                    ui.add_space(14.0);
                    ui.label(egui::RichText::new("当前列表还没有文献").size(16.0).strong().color(p.text_primary));
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("将 PDF / Word / PPT 拖入窗口，或点击右上角「+ 导入文献」。\n双击任意文献即可调用 Windows 默认软件打开。")
                            .size(12.5)
                            .color(p.text_secondary),
                    );
                    ui.add_space(16.0);
                    if crate::ui::widgets::primary_button(ui, "导入文献", Some(AppleIcon::Plus), p, 128.0).clicked() {
                        action.import_papers = true;
                    }
                });
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("paper_list_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        let row_w = (ui.available_width() - 4.0).max(240.0);
                        for paper in papers {
                            let is_selected = selected_paper_id == Some(paper.id.as_str());
                            let row_h = 94.0;
                            let (rr_raw, rresp) = ui.allocate_exact_size(Vec2::new(row_w, row_h), Sense::click());
                            let (hov, prs) = animate_button(ui, &rresp);
                            // Gentle macOS hover lift (2px up) on non-selected cards
                            let lift_y = if is_selected { 0.0 } else { -2.0 * hov };
                            let rr = rr_raw.translate(Vec2::new(0.0, lift_y));
                            let rp = ui.painter().clone();

                            // Apple Native List Row: selected has #E8EDF7 fill + 3.5px #007AFF left accent bar!
                            if is_selected {
                                let cr = CornerRadius::same(12);
                                rp.rect_filled(rr, cr, p.selected_bg);
                                rp.rect_stroke(rr, cr, Stroke::new(1.0_f32, p.selected_border), StrokeKind::Inside);
                                // Signature Apple Blue left accent bar
                                let bar = Rect::from_min_size(
                                    Pos2::new(rr.left() + 1.5, rr.top() + 10.0),
                                    Vec2::new(3.5, rr.height() - 20.0),
                                );
                                rp.rect_filled(bar, CornerRadius::same(2), p.accent);
                            } else {
                                if hov > 0.01 {
                                    let cr = CornerRadius::same(12);
                                    let hr = rr.shrink(prs * 0.6);
                                    let sh_a = ((if p.is_dark { 58.0 } else { 20.0 }) * hov).round() as u8;
                                    let sh = Shadow {
                                        offset: [0, 4],
                                        blur: 12,
                                        spread: 0,
                                        color: Color32::from_rgba_unmultiplied(15, 23, 42, sh_a),
                                    };
                                    rp.add(sh.as_shape(hr, cr));
                                    rp.rect_filled(hr, cr, lerp_color(Color32::TRANSPARENT, p.hover_bg, hov));
                                }
                                rp.line_segment(
                                    [Pos2::new(rr_raw.left() + 10.0, rr_raw.bottom()), Pos2::new(rr_raw.right() - 10.0, rr_raw.bottom())],
                                    Stroke::new(1.0_f32, with_alpha(p.divider, ((1.0 - hov) * p.divider.a() as f32).round() as u8)),
                                );
                            }

                            // Miniature Academic Paper Cover Thumbnail (46x60)
                            let thumb_rect = Rect::from_min_size(
                                Pos2::new(rr.left() + 16.0, rr.center().y - 30.0),
                                Vec2::new(46.0, 60.0),
                            );
                            paint_paper_thumbnail(&rp, thumb_rect, &paper.venue, &paper.title, &paper.file_name, p);

                            // Title + metadata + pastel tag pills
                            let text_left = thumb_rect.right() + 16.0;
                            let right_col_w = 136.0;
                            let title_max_w = (rr.right() - right_col_w - text_left - 8.0).max(120.0);

                            let title_col = if is_selected {
                                p.text_primary
                            } else {
                                lerp_color(p.text_primary, p.accent, hov)
                            };
                            let title_str = truncate_to_width(&rp, &paper.title, 14.2, title_max_w, title_col);
                            rp.text(
                                Pos2::new(text_left, rr.top() + 26.0),
                                Align2::LEFT_CENTER,
                                title_str,
                                FontId::proportional(14.2),
                                title_col,
                            );

                            let mut meta_parts: Vec<String> = Vec::new();
                            if !paper.authors.is_empty() {
                                meta_parts.push(paper.authors.clone());
                            }
                            if let Some(yr) = paper.year {
                                meta_parts.push(yr.to_string());
                            }
                            if !paper.venue.is_empty() {
                                meta_parts.push(paper.venue.clone());
                            } else if let Some(pc) = paper.page_count {
                                meta_parts.push(format!("{} 页", pc));
                            }
                            if meta_parts.is_empty() {
                                meta_parts.push(format_bytes(paper.file_size));
                            }
                            let meta_str = truncate_to_width(&rp, &meta_parts.join("  ·  "), 12.0, title_max_w, p.text_secondary);
                            rp.text(
                                Pos2::new(text_left, rr.top() + 47.0),
                                Align2::LEFT_CENTER,
                                meta_str,
                                FontId::proportional(12.0),
                                p.text_secondary,
                            );

                            // Pastel macaron tag pills row
                            let pill_rect = Rect::from_min_size(
                                Pos2::new(text_left, rr.top() + 62.0),
                                Vec2::new(title_max_w, 22.0),
                            );
                            let mut pill_ui = ui.new_child(
                                egui::UiBuilder::new()
                                    .max_rect(pill_rect)
                                    .id_salt(("list_pills", &paper.id)),
                            );
                            centered_row(&mut pill_ui, 20.0, |ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                if let Some(cid) = paper.category_id.as_deref() {
                                    if let Some(cat) = cat_map.get(cid) {
                                        let (fg, bg) = pastel_tag_colors(&cat.name, p.is_dark);
                                        draw_badge(ui, &cat.name, fg, bg);
                                    }
                                }
                                for tag in paper.tags.split(',').map(str::trim).filter(|t| !t.is_empty()).take(2) {
                                    let (fg, bg) = pastel_tag_colors(tag, p.is_dark);
                                    draw_badge(ui, tag, fg, bg);
                                }
                                if paper.attachments.iter().any(|a| a.kind == "translation") {
                                    let (_, _, fg, bg) = attachment_kind_meta("translation", p.is_dark);
                                    draw_badge(ui, "中文翻译", fg, bg);
                                }
                                if !paper.attachments.is_empty() {
                                    draw_badge(
                                        ui,
                                        &format!("{}个附件", paper.attachments.len()),
                                        p.text_secondary,
                                        p.soft_surface,
                                    );
                                }
                                if paper.storage_mode == "linked" && paper.tags.trim().is_empty() && paper.category_id.is_none() {
                                    draw_badge(ui, "外部链接", p.text_secondary, p.soft_surface);
                                }
                            });

                            // Right Status Column: green "✓ 已读" / grey "○ 未读" pill + date + quick star + "•••"
                            let status_rect = Rect::from_min_size(
                                Pos2::new(rr.right() - 118.0, rr.top() + 22.0),
                                Vec2::new(68.0, 24.0),
                            );
                            let mut status_clicked = false;
                            {
                                let mut status_ui = ui.new_child(
                                    egui::UiBuilder::new()
                                        .max_rect(status_rect)
                                        .id_salt(("list_status", &paper.id)),
                                );
                                if read_status_pill(&mut status_ui, paper.is_read, p)
                                    .on_hover_text(if paper.is_read { "点击改为未读" } else { "点击标为已读" })
                                    .clicked()
                                {
                                    status_clicked = true;
                                }
                            }
                            if status_clicked {
                                action.toggle_read = Some((paper.id.clone(), !paper.is_read));
                            }

                            let show_quick = is_selected || paper.is_starred || hov > 0.05;
                            let mut star_clicked = false;
                            if show_quick {
                                let star_rect = Rect::from_center_size(
                                    Pos2::new(rr.right() - 38.0, rr.top() + 34.0),
                                    Vec2::splat(24.0),
                                );
                                {
                                    let mut star_ui = ui.new_child(
                                        egui::UiBuilder::new()
                                            .max_rect(star_rect)
                                            .id_salt(("list_star_ui", &paper.id)),
                                    );
                                    if star_button(&mut star_ui, ("list_star", &paper.id), paper.is_starred, 24.0, p).clicked() {
                                        star_clicked = true;
                                    }
                                }
                                if star_clicked {
                                    action.toggle_star = Some((paper.id.clone(), !paper.is_starred));
                                }
                            }

                            let date_txt = if paper.is_read {
                                paper.read_at.as_deref().map(format_short_date).unwrap_or_else(|| "—".to_string())
                            } else {
                                format_short_date(&paper.created_at)
                            };
                            rp.text(
                                Pos2::new(rr.right() - 48.0, rr.top() + 60.0),
                                Align2::RIGHT_CENTER,
                                date_txt,
                                FontId::proportional(11.4),
                                p.text_tertiary,
                            );

                            let more_rect = Rect::from_center_size(
                                Pos2::new(rr.right() - 16.0, rr.top() + 34.0),
                                Vec2::splat(24.0),
                            );
                            let mut more_clicked = false;
                            {
                                let mut more_ui = ui.new_child(
                                    egui::UiBuilder::new()
                                        .max_rect(more_rect)
                                        .id_salt(("list_more", &paper.id)),
                                );
                                let m_alpha = if is_selected || hov > 0.05 { 255 } else { 150 };
                                let mc = with_alpha(p.text_tertiary, m_alpha);
                                if icon_button(
                                    &mut more_ui,
                                    AppleIcon::MoreDots,
                                    24.0,
                                    13.5,
                                    mc,
                                    p.selected_bg,
                                    "更多操作",
                                )
                                .clicked()
                                {
                                    more_clicked = true;
                                }
                            }

                            // Shared floating Apple menu state: Option<(paper_id, anchor_pos, right_aligned)>
                            let ctx = ui.ctx().clone();
                            let menu_id = egui::Id::new("paper_more_menu_state");
                            let mut menu_state = ctx.data(|d| d.get_temp::<(String, Pos2, bool)>(menu_id));
                            let mut opened_this_frame = false;

                            if more_clicked {
                                opened_this_frame = true;
                                if menu_state.as_ref().map(|(id, _, _)| id.as_str()) == Some(paper.id.as_str()) {
                                    menu_state = None;
                                } else {
                                    menu_state = Some((
                                        paper.id.clone(),
                                        Pos2::new(more_rect.right(), more_rect.bottom() + 6.0),
                                        true,
                                    ));
                                }
                            } else if rresp.secondary_clicked() {
                                opened_this_frame = true;
                                if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
                                    menu_state = Some((paper.id.clone(), pos, false));
                                }
                            }

                            if let Some((ref mid, anchor, right_aligned)) = menu_state.clone() {
                                if mid == &paper.id {
                                    let menu_w = 184.0_f32;
                                    let menu_h = 6.0 * 28.0 + 2.0 * 9.0 + 12.0;
                                    let screen = ctx.screen_rect();
                                    let mut mx = if right_aligned { anchor.x - menu_w } else { anchor.x };
                                    if mx + menu_w > screen.right() - 8.0 {
                                        mx = screen.right() - menu_w - 8.0;
                                    }
                                    if mx < screen.left() + 8.0 {
                                        mx = screen.left() + 8.0;
                                    }
                                    let mut my = anchor.y;
                                    if my + menu_h > screen.bottom() - 8.0 {
                                        my = (anchor.y - menu_h - 30.0).max(screen.top() + 8.0);
                                    }
                                    let popup_pos = Pos2::new(mx, my);
                                    let mut close_menu = false;

                                    let area_resp = egui::Area::new(egui::Id::new("paper_more_menu_area"))
                                        .order(egui::Order::Foreground)
                                        .fixed_pos(popup_pos)
                                        .show(&ctx, |ui| {
                                            egui::Frame::NONE
                                                .fill(p.glass_strong_bg)
                                                .corner_radius(CornerRadius::same(12))
                                                .stroke(Stroke::new(1.0_f32, p.glass_border))
                                                .shadow(Shadow {
                                                    offset: [0, 8],
                                                    blur: 22,
                                                    spread: 0,
                                                    color: p.shadow_color,
                                                })
                                                .inner_margin(egui::Margin::same(6))
                                                .show(ui, |ui| {
                                                    ui.set_min_width(menu_w - 12.0);
                                                    ui.set_max_width(menu_w - 12.0);
                                                    ui.spacing_mut().item_spacing.y = 0.0;

                                                    if menu_item_row(ui, p, AppleIcon::ExternalLink, "打开原文献", false).clicked() {
                                                        action.open_paper = Some(paper.id.clone());
                                                        close_menu = true;
                                                    }
                                                    if menu_item_row(ui, p, AppleIcon::Paperclip, "添加附件（翻译/PPT…）", false).clicked() {
                                                        action.add_attachment = Some(paper.id.clone());
                                                        close_menu = true;
                                                    }
                                                    if menu_item_row(ui, p, AppleIcon::Folder, "在文件夹中显示", false).clicked() {
                                                        action.reveal_paper = Some(paper.id.clone());
                                                        close_menu = true;
                                                    }
                                                    menu_sep(ui, p);
                                                    if menu_item_row(
                                                        ui,
                                                        p,
                                                        if paper.is_read { AppleIcon::Circle } else { AppleIcon::CheckCircle },
                                                        if paper.is_read { "标记为未读" } else { "标记为已读" },
                                                        false,
                                                    )
                                                    .clicked()
                                                    {
                                                        action.toggle_read = Some((paper.id.clone(), !paper.is_read));
                                                        close_menu = true;
                                                    }
                                                    if menu_item_row(
                                                        ui,
                                                        p,
                                                        if paper.is_starred { AppleIcon::StarFilled } else { AppleIcon::Star },
                                                        if paper.is_starred { "取消星标" } else { "设为星标" },
                                                        false,
                                                    )
                                                    .clicked()
                                                    {
                                                        action.toggle_star = Some((paper.id.clone(), !paper.is_starred));
                                                        close_menu = true;
                                                    }
                                                    menu_sep(ui, p);
                                                    if menu_item_row(ui, p, AppleIcon::Trash, "删除文献", true).clicked() {
                                                        action.delete_paper = Some(paper.clone());
                                                        close_menu = true;
                                                    }
                                                });
                                        });

                                    let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
                                    let clicked_outside = !opened_this_frame
                                        && ctx.input(|i| {
                                            (i.pointer.primary_clicked() || i.pointer.secondary_clicked())
                                                && i.pointer
                                                    .interact_pos()
                                                    .map(|pos| {
                                                        !area_resp.response.rect.contains(pos)
                                                            && !more_rect.contains(pos)
                                                    })
                                                    .unwrap_or(false)
                                        });
                                    if close_menu || esc || clicked_outside {
                                        menu_state = None;
                                    }
                                }
                            }
                            ctx.data_mut(|d| {
                                if let Some(st) = menu_state {
                                    d.insert_temp(menu_id, st);
                                } else {
                                    d.remove::<(String, Pos2, bool)>(menu_id);
                                }
                            });

                            if rresp.hovered() && !status_clicked && !star_clicked && !more_clicked {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if rresp.clicked() && !status_clicked && !star_clicked && !more_clicked {
                                action.select_paper = Some(paper.id.clone());
                            }
                            if rresp.double_clicked() && !status_clicked && !star_clicked && !more_clicked {
                                action.open_paper = Some(paper.id.clone());
                            }
                        }
                    });
            }
        });
    });

    action
}

fn menu_sep(ui: &mut Ui, p: &GlassPalette) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 9.0), Sense::hover());
    ui.painter().line_segment(
        [Pos2::new(r.left() + 8.0, r.center().y), Pos2::new(r.right() - 8.0, r.center().y)],
        Stroke::new(1.0_f32, p.divider),
    );
}

fn menu_item_row(
    ui: &mut Ui,
    p: &GlassPalette,
    icon: AppleIcon,
    label: &str,
    danger: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::click());
    let (hov, _) = animate_button(ui, &resp);
    let painter = ui.painter();
    if hov > 0.01 {
        let hbg = if danger { p.danger_soft } else { p.hover_bg };
        painter.rect_filled(rect, CornerRadius::same(8), lerp_color(Color32::TRANSPARENT, hbg, hov));
    }
    let ic_col = if danger {
        p.danger
    } else if matches!(icon, AppleIcon::StarFilled) {
        p.star_gold
    } else {
        lerp_color(p.text_secondary, p.accent, hov * 0.65)
    };
    let fg = if danger { p.danger } else { p.text_primary };
    paint_icon(painter, Pos2::new(rect.left() + 14.0, rect.center().y), 13.0, icon, ic_col);
    painter.text(
        Pos2::new(rect.left() + 29.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.2),
        fg,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn truncate_to_width(
    painter: &egui::Painter,
    text: &str,
    size: f32,
    max_w: f32,
    color: Color32,
) -> String {
    let g = painter.layout_no_wrap(text.to_owned(), FontId::proportional(size), color);
    if g.size().x <= max_w {
        return text.to_string();
    }
    let mut s = text.to_string();
    while s.chars().count() > 2 {
        s.pop();
        let candidate = format!("{}…", s.trim_end());
        if painter.layout_no_wrap(candidate.clone(), FontId::proportional(size), color).size().x <= max_w {
            return candidate;
        }
    }
    s
}
