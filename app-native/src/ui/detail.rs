use crate::db::{Attachment, Category, Paper, UpdatePaper};
use crate::ui::theme::{attachment_kind_meta, pastel_tag_colors, GlassPalette};
use crate::ui::widgets::{
    centered_row, draw_badge, format_bytes, format_short_date, glass_button, icon_button,
    paint_icon, paint_paper_thumbnail, primary_button, segmented_tabs, star_button, with_alpha,
    AppleIcon,
};
use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, Pos2, Rect, Sense, Stroke, Ui, Vec2};

#[derive(Default)]
pub struct PaperDraft {
    pub paper_id: Option<String>,
    pub title: String,
    pub authors: String,
    pub year: String,
    pub venue: String,
    pub tags: String,
    pub note: String,
    pub new_tag_input: String,
}

impl PaperDraft {
    pub fn load_from(&mut self, p: &Paper) {
        self.paper_id = Some(p.id.clone());
        self.title = p.title.clone();
        self.authors = p.authors.clone();
        self.year = p.year.map(|y| y.to_string()).unwrap_or_default();
        self.venue = p.venue.clone();
        self.tags = p.tags.clone();
        self.note = p.note.clone();
        self.new_tag_input.clear();
    }
}

pub struct DetailAction {
    pub update_paper: Option<(String, UpdatePaper)>,
    pub open_paper: Option<String>,
    pub reveal_paper: Option<String>,
    pub delete_paper: Option<Paper>,
    pub add_attachment: Option<String>,
    pub open_attachment: Option<String>,
    pub reveal_attachment: Option<String>,
    pub change_att_kind: Option<(String, String)>,
    pub delete_attachment: Option<Attachment>,
    pub att_box_rect: Option<Rect>,
    pub select_tag: Option<String>,
    pub drag_out_paper: Option<String>,
    pub drag_out_attachment: Option<String>,
}

impl DetailAction {
    fn none() -> Self {
        Self {
            update_paper: None,
            open_paper: None,
            reveal_paper: None,
            delete_paper: None,
            add_attachment: None,
            open_attachment: None,
            reveal_attachment: None,
            change_att_kind: None,
            delete_attachment: None,
            att_box_rect: None,
            select_tag: None,
            drag_out_paper: None,
            drag_out_attachment: None,
        }
    }
}

/// Right Inspector Panel matching the Apple Style mockup:
/// Top 3-pill tab switcher ("文献与附件" | "阅读笔记" | "编辑信息") + summary card with large thumbnail +
/// attachment drop zone + Apple Notes style notes card!
#[allow(clippy::too_many_arguments)]
pub fn show_detail_panel(
    ui: &mut Ui,
    rect: Rect,
    corner_r: u8,
    p: &GlassPalette,
    paper: Option<&Paper>,
    categories: &[Category],
    all_tags: &[(String, i64)],
    draft: &mut PaperDraft,
    active_tab: &mut usize,
    att_drag_hover: bool,
    can_drag_out: bool,
) -> DetailAction {
    let mut action = DetailAction::none();

    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect), |ui| {
        ui.painter().rect_filled(
            rect,
            CornerRadius { nw: 0, sw: 0, ne: 0, se: corner_r },
            p.main_bg,
        );

        // Track paper-switch and tab-switch animations independently so the top segmented bar
        // stays stationary during tab switches and the body slides directionally.
        let cur_paper_id = paper.map(|x| x.id.clone());
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);

        let pid_key = egui::Id::new("detail_trans_pid");
        let pstart_key = egui::Id::new("detail_trans_pstart");
        let prev_pid = ctx.data(|d| d.get_temp::<Option<String>>(pid_key));
        let mut p_start = ctx.data(|d| d.get_temp::<f64>(pstart_key).unwrap_or(-10.0));
        let paper_changed = if let Some(prev) = prev_pid.as_ref() {
            if prev != &cur_paper_id {
                p_start = now;
                ctx.data_mut(|d| {
                    d.insert_temp(pid_key, cur_paper_id.clone());
                    d.insert_temp(pstart_key, p_start);
                });
                true
            } else {
                false
            }
        } else {
            p_start = -10.0;
            ctx.data_mut(|d| {
                d.insert_temp(pid_key, cur_paper_id.clone());
                d.insert_temp(pstart_key, p_start);
            });
            false
        };

        let tab_key = egui::Id::new("detail_trans_tab");
        let tstart_key = egui::Id::new("detail_trans_tstart");
        let tdir_key = egui::Id::new("detail_trans_tdir");
        let prev_tab = ctx.data(|d| d.get_temp::<usize>(tab_key));
        let mut t_start = ctx.data(|d| d.get_temp::<f64>(tstart_key).unwrap_or(-10.0));
        let mut t_dir = ctx.data(|d| d.get_temp::<f32>(tdir_key).unwrap_or(1.0));
        if let Some(prev) = prev_tab {
            if prev != *active_tab {
                if !paper_changed {
                    t_dir = if *active_tab > prev { 1.0 } else { -1.0 };
                    t_start = now;
                }
                ctx.data_mut(|d| {
                    d.insert_temp(tab_key, *active_tab);
                    d.insert_temp(tstart_key, t_start);
                    d.insert_temp(tdir_key, t_dir);
                });
            }
        } else {
            t_start = -10.0;
            ctx.data_mut(|d| {
                d.insert_temp(tab_key, *active_tab);
                d.insert_temp(tstart_key, t_start);
                d.insert_temp(tdir_key, t_dir);
            });
        }

        let p_elapsed = now - p_start;
        let (paper_slide_x, paper_veil_a) = if p_elapsed >= 0.0 && p_elapsed < 0.22 {
            ctx.request_repaint();
            let t = (p_elapsed / 0.22) as f32;
            let ease = 1.0 - (1.0 - t).powi(3);
            (8.0 * (1.0 - ease), ((1.0 - ease).powi(2) * 140.0).round() as u8)
        } else {
            (0.0, 0)
        };

        let t_elapsed = now - t_start;
        let (tab_slide_x, tab_veil_a) = if t_elapsed >= 0.0 && t_elapsed < 0.24 {
            ctx.request_repaint();
            let t = (t_elapsed / 0.24) as f32;
            let ease = 1.0 - (1.0 - t).powi(3);
            (t_dir * 26.0 * (1.0 - ease), ((1.0 - ease).powf(1.6) * 165.0).round() as u8)
        } else {
            (0.0, 0)
        };

        let inner = Rect::from_min_max(
            Pos2::new(rect.left() + 18.0, rect.top() + 12.0),
            Pos2::new(rect.right() - 18.0, rect.bottom() - 14.0),
        );
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.set_clip_rect(rect);
            ui.set_min_size(inner.size());
            ui.set_max_size(inner.size());

            let Some(paper) = paper else {
                ui.vertical_centered(|ui| {
                    ui.add_space(inner.height() * 0.36);
                    let (br, _) = ui.allocate_exact_size(Vec2::splat(52.0), Sense::hover());
                    ui.painter().rect_filled(br, CornerRadius::same(16), p.soft_surface);
                    paint_icon(ui.painter(), br.center(), 24.0, AppleIcon::Paperclip, p.text_tertiary);
                    ui.add_space(12.0);
                    ui.label(egui::RichText::new("文献详情与附件").size(15.0).strong().color(p.text_primary));
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("选择中间任意文献，在这里查看摘要、\n写阅读笔记或挂载中文翻译等附件。")
                            .size(12.2)
                            .color(p.text_tertiary),
                    );
                });
                return;
            };

            // Top Sliding Segmented Tab Switcher + Star / Folder / Delete (always stationary)
            centered_row(ui, 34.0, |ui| {
                segmented_tabs(ui, "detail_seg_tabs", &["文献与附件", "笔记", "信息"], active_tab, p);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    if icon_button(ui, AppleIcon::Trash, 28.0, 14.0, p.danger, p.danger_soft, "删除文献").clicked() {
                        action.delete_paper = Some(paper.clone());
                    }
                    if icon_button(ui, AppleIcon::Folder, 28.0, 14.5, p.text_secondary, p.soft_surface, "打开所在文件夹").clicked() {
                        action.reveal_paper = Some(paper.id.clone());
                    }
                    if star_button(ui, ("detail_star", &paper.id), paper.is_starred, 28.0, p).clicked()
                    {
                        action.update_paper = Some((
                            paper.id.clone(),
                            UpdatePaper {
                                is_starred: Some(!paper.is_starred),
                                ..Default::default()
                            },
                        ));
                    }
                });
            });

            ui.add_space(10.0);

            // Anchored Paper Title + Pastel Tag Pills (only slides on paper switch, never on tab switch)
            let header_top = ui.cursor().top();
            let header_rect = Rect::from_min_max(
                Pos2::new(inner.left() + paper_slide_x, header_top),
                Pos2::new(inner.right() + paper_slide_x, inner.bottom()),
            );
            let mut body_top = header_top;
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(header_rect), |ui| {
                ui.set_clip_rect(Rect::from_min_max(
                    Pos2::new(rect.left(), header_top),
                    rect.max,
                ));
                ui.set_width(inner.width());
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&paper.title)
                            .size(17.5)
                            .strong()
                            .color(p.text_primary),
                    )
                    .wrap(),
                );
                ui.add_space(8.0);
                let cur_tags = crate::db::parse_tags(&paper.tags);
                let mut add_btn_rect = Rect::NOTHING;
                let mut add_btn_clicked = false;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                    if let Some(cid) = paper.category_id.as_deref() {
                        if let Some(cat) = categories.iter().find(|c| c.id == cid) {
                            let (fg, bg) = pastel_tag_colors(&cat.name, p.is_dark);
                            draw_badge(ui, &cat.name, fg, bg);
                        }
                    }
                    for tag in &cur_tags {
                        let (fg, bg) = pastel_tag_colors(tag, p.is_dark);
                        let (lbl_clicked, rm_clicked) =
                            removable_tag_pill(ui, ("det_tag", &paper.id, tag), tag, fg, bg);
                        if rm_clicked {
                            let next_tags: Vec<String> = cur_tags
                                .iter()
                                .filter(|t| !t.eq_ignore_ascii_case(tag))
                                .cloned()
                                .collect();
                            let next_str = crate::db::join_tags(&next_tags);
                            draft.tags = next_str.clone();
                            action.update_paper = Some((
                                paper.id.clone(),
                                UpdatePaper {
                                    tags: Some(next_str),
                                    ..Default::default()
                                },
                            ));
                        } else if lbl_clicked {
                            action.select_tag = Some(tag.clone());
                        }
                    }
                    if paper.attachments.iter().any(|a| a.kind == "translation") {
                        let (_, _, fg, bg) = attachment_kind_meta("translation", p.is_dark);
                        draw_badge(ui, "含中文翻译", fg, bg);
                    }
                    let add_resp = add_tag_pill(ui, p);
                    add_btn_rect = add_resp.rect;
                    if add_resp.clicked() {
                        add_btn_clicked = true;
                    }
                });

                // Floating Apple Tag Popover for 1-click inline tagging
                let pop_id = egui::Id::new("detail_tag_pop_paper");
                let mut pop_paper = ctx.data(|d| d.get_temp::<String>(pop_id));
                let mut opened_this_frame = false;
                if add_btn_clicked {
                    opened_this_frame = true;
                    if pop_paper.as_deref() == Some(paper.id.as_str()) {
                        pop_paper = None;
                    } else {
                        pop_paper = Some(paper.id.clone());
                        draft.new_tag_input.clear();
                    }
                }
                if pop_paper.as_deref() == Some(paper.id.as_str()) {
                    let pop_w = 248.0_f32;
                    let screen = ctx.screen_rect();
                    let mut px = add_btn_rect.left();
                    if px + pop_w > screen.right() - 10.0 {
                        px = screen.right() - pop_w - 10.0;
                    }
                    if px < screen.left() + 10.0 {
                        px = screen.left() + 10.0;
                    }
                    let py = (add_btn_rect.bottom() + 6.0).min(screen.bottom() - 180.0);
                    let mut close_pop = false;

                    let area_resp = egui::Area::new(egui::Id::new("detail_tag_popover_area"))
                        .order(egui::Order::Foreground)
                        .fixed_pos(Pos2::new(px, py))
                        .show(&ctx, |ui| {
                            Frame::NONE
                                .fill(p.glass_strong_bg)
                                .corner_radius(CornerRadius::same(14))
                                .stroke(Stroke::new(1.0_f32, p.glass_border))
                                .shadow(egui::Shadow {
                                    offset: [0, 8],
                                    blur: 24,
                                    spread: 0,
                                    color: p.shadow_color,
                                })
                                .inner_margin(Margin::same(12))
                                .show(ui, |ui| {
                                    ui.set_min_width(pop_w - 24.0);
                                    ui.set_max_width(pop_w - 24.0);
                                    ui.spacing_mut().item_spacing.y = 8.0;

                                    let mut submit = false;
                                    centered_row(ui, 26.0, |ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        let te_resp = ui.add(
                                            egui::TextEdit::singleline(&mut draft.new_tag_input)
                                                .id_salt("detail_tag_input")
                                                .background_color(p.input_bg)
                                                .text_color(p.text_primary)
                                                .hint_text("输入标签按回车…")
                                                .desired_width(pop_w - 24.0 - 54.0),
                                        );
                                        if opened_this_frame {
                                            te_resp.request_focus();
                                        }
                                        if (te_resp.lost_focus() || te_resp.has_focus())
                                            && ctx.input(|i| i.key_pressed(egui::Key::Enter))
                                        {
                                            submit = true;
                                        }
                                        let (btn_r, btn_resp) = ui.allocate_exact_size(
                                            Vec2::new(46.0, 24.0),
                                            Sense::click(),
                                        );
                                        ui.painter().rect_filled(
                                            btn_r,
                                            CornerRadius::same(8),
                                            if btn_resp.hovered() {
                                                p.accent_hover
                                            } else {
                                                p.accent
                                            },
                                        );
                                        ui.painter().text(
                                            btn_r.center(),
                                            egui::Align2::CENTER_CENTER,
                                            "添加",
                                            egui::FontId::proportional(11.6),
                                            Color32::WHITE,
                                        );
                                        if btn_resp.hovered() {
                                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                        }
                                        if btn_resp.clicked() {
                                            submit = true;
                                        }
                                    });

                                    if submit {
                                        let added = crate::db::parse_tags(&draft.new_tag_input);
                                        if !added.is_empty() {
                                            let mut merged = cur_tags.clone();
                                            for t in added {
                                                if !merged.iter().any(|x| x.eq_ignore_ascii_case(&t)) {
                                                    merged.push(t);
                                                }
                                            }
                                            let next_str = crate::db::join_tags(&merged);
                                            draft.tags = next_str.clone();
                                            draft.new_tag_input.clear();
                                            action.update_paper = Some((
                                                paper.id.clone(),
                                                UpdatePaper {
                                                    tags: Some(next_str),
                                                    ..Default::default()
                                                },
                                            ));
                                        }
                                    }

                                    if !all_tags.is_empty() {
                                        ui.label(
                                            egui::RichText::new("常用标签（点击切换）")
                                                .size(11.0)
                                                .color(p.text_tertiary),
                                        );
                                        ui.horizontal_wrapped(|ui| {
                                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                                            for (t, _cnt) in all_tags {
                                                let has_it =
                                                    cur_tags.iter().any(|x| x.eq_ignore_ascii_case(t));
                                                let (fg, bg) = pastel_tag_colors(t, p.is_dark);
                                                let resp = selectable_tag_pill(
                                                    ui,
                                                    ("pop_tag", t),
                                                    t,
                                                    fg,
                                                    bg,
                                                    has_it,
                                                    p.accent,
                                                );
                                                if resp.clicked() {
                                                    let mut next_tags = cur_tags.clone();
                                                    if has_it {
                                                        next_tags.retain(|x| !x.eq_ignore_ascii_case(t));
                                                    } else {
                                                        next_tags.push(t.clone());
                                                    }
                                                    let next_str = crate::db::join_tags(&next_tags);
                                                    draft.tags = next_str.clone();
                                                    action.update_paper = Some((
                                                        paper.id.clone(),
                                                        UpdatePaper {
                                                            tags: Some(next_str),
                                                            ..Default::default()
                                                        },
                                                    ));
                                                }
                                            }
                                        });
                                    } else {
                                        ui.label(
                                            egui::RichText::new("输入标签并回车即可为文献打标")
                                                .size(11.0)
                                                .color(p.text_tertiary),
                                        );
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
                                            && !add_btn_rect.contains(pos)
                                    })
                                    .unwrap_or(false)
                        });
                    if close_pop || esc || clicked_outside {
                        pop_paper = None;
                    }
                    let _ = &mut close_pop;
                }
                ctx.data_mut(|d| {
                    if let Some(pid) = pop_paper {
                        d.insert_temp(pop_id, pid);
                    } else {
                        d.remove::<String>(pop_id);
                    }
                });
                ui.add_space(12.0);
                body_top = ui.cursor().top();
            });

            if paper_veil_a > 0 && body_top > header_top {
                ui.painter().rect_filled(
                    Rect::from_min_max(
                        Pos2::new(rect.left(), header_top),
                        Pos2::new(rect.right(), body_top),
                    ),
                    CornerRadius::ZERO,
                    with_alpha(p.main_bg, paper_veil_a),
                );
            }

            // Directionally sliding Tab Body ScrollArea (clipped strictly to body_rect)
            let body_slide_x = if paper_veil_a > 0 { paper_slide_x } else { tab_slide_x };
            let body_veil_a = paper_veil_a.max(tab_veil_a);
            let body_rect = Rect::from_min_max(
                Pos2::new(inner.left(), body_top.min(inner.bottom())),
                inner.max,
            );
            let body_clip = Rect::from_min_max(
                Pos2::new(rect.left(), body_top.min(rect.bottom())),
                rect.max,
            );
            let body_shifted = Rect::from_min_max(
                Pos2::new(body_rect.left() + body_slide_x, body_rect.top()),
                Pos2::new(body_rect.right() + body_slide_x, body_rect.bottom()),
            );

            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(body_shifted), |ui| {
                ui.set_clip_rect(body_clip);
                ui.set_min_size(body_rect.size());
                ui.set_max_size(body_rect.size());

                egui::ScrollArea::vertical()
                    .id_salt("detail_scroll")
                    .drag_to_scroll(false)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());

                        match *active_tab {
                        0 => {
                            // Summary Card (#F5F5F7) with fine-line icons + large thumbnail (Mockup Match!)
                            Frame::NONE
                                .fill(p.soft_surface)
                                .corner_radius(CornerRadius::same(14))
                                .stroke(Stroke::new(1.0_f32, p.glass_border))
                                .inner_margin(Margin::symmetric(14, 12))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        let info_w = (ui.available_width() - 80.0).max(120.0);
                                        ui.vertical(|ui| {
                                            ui.set_width(info_w);
                                            ui.spacing_mut().item_spacing.y = 8.0;
                                            info_meta_row(
                                                ui,
                                                p,
                                                AppleIcon::User,
                                                if paper.authors.is_empty() { "未填写作者" } else { &paper.authors },
                                            );
                                            let yr_str = paper
                                                .year
                                                .map(|y| y.to_string())
                                                .unwrap_or_else(|| "未知年份".to_string());
                                            info_meta_row(ui, p, AppleIcon::Calendar, &yr_str);
                                            let venue_str = if !paper.venue.is_empty() {
                                                paper.venue.clone()
                                            } else if let Some(pc) = paper.page_count {
                                                format!("{} 页 · {}", pc, format_bytes(paper.file_size))
                                            } else {
                                                format_bytes(paper.file_size)
                                            };
                                            info_meta_row(ui, p, AppleIcon::Building, &venue_str);
                                        });

                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            let (tr, tresp) = ui.allocate_exact_size(Vec2::new(62.0, 80.0), Sense::click_and_drag());
                                            paint_paper_thumbnail(ui.painter(), tr, &paper.venue, &paper.title, &paper.file_name, p);
                                            if can_drag_out && tresp.dragged_by(egui::PointerButton::Primary) {
                                                let dist = ui.ctx().input(|i| {
                                                    i.pointer
                                                        .press_origin()
                                                        .zip(i.pointer.interact_pos())
                                                        .map(|(a, b)| a.distance(b))
                                                        .unwrap_or(0.0)
                                                });
                                                if dist >= 6.0 {
                                                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                                                }
                                                if dist >= 14.0 && action.drag_out_paper.is_none() {
                                                    action.drag_out_paper = Some(paper.id.clone());
                                                }
                                            } else if tresp.hovered() {
                                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                            }
                                            if tresp.on_hover_text("点击打开原文献 · 按住拖出文件").clicked() {
                                                action.open_paper = Some(paper.id.clone());
                                            }
                                        });
                                    });
                                });

                            ui.add_space(10.0);
                            centered_row(ui, 34.0, |ui| {
                                let open_w = (ui.available_width() - 96.0).max(120.0);
                                if primary_button(ui, "打开原文献", Some(AppleIcon::ExternalLink), p, open_w).clicked() {
                                    action.open_paper = Some(paper.id.clone());
                                }
                                let tint = if paper.is_read {
                                    Some((p.success, p.success_soft))
                                } else {
                                    None
                                };
                                let lbl = if paper.is_read { "已读" } else { "标已读" };
                                let ic = if paper.is_read { AppleIcon::Check } else { AppleIcon::Circle };
                                if glass_button(ui, lbl, Some(ic), p, tint).clicked() {
                                    action.update_paper = Some((
                                        paper.id.clone(),
                                        UpdatePaper { is_read: Some(!paper.is_read), ..Default::default() },
                                    ));
                                }
                            });

                            ui.add_space(14.0);

                            // Attachments Drop Zone (#F5F5F7 card)
                            let att_frame = Frame::NONE
                                .fill(if att_drag_hover { p.accent_soft } else { p.soft_surface })
                                .corner_radius(CornerRadius::same(14))
                                .stroke(Stroke::new(
                                    if att_drag_hover { 1.6_f32 } else { 1.0_f32 },
                                    if att_drag_hover { p.accent } else { p.glass_border },
                                ))
                                .inner_margin(Margin::same(12));
                            let att_resp = att_frame.show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                centered_row(ui, 30.0, |ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    let (pr, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                                    paint_icon(ui.painter(), pr.center(), 14.0, AppleIcon::Paperclip, p.accent);
                                    ui.label(
                                        egui::RichText::new(format!("附加文件 ({})", paper.attachments.len()))
                                            .size(13.0)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if glass_button(ui, "添加附件", Some(AppleIcon::Plus), p, None).clicked() {
                                            action.add_attachment = Some(paper.id.clone());
                                        }
                                    });
                                });
                                ui.add_space(6.0);

                                if paper.attachments.is_empty() {
                                    ui.vertical_centered(|ui| {
                                        ui.add_space(8.0);
                                        ui.label(
                                            egui::RichText::new("可点击添加或直接把 中文翻译 / 汇报 PPT / 笔记\n拖入此区域")
                                                .size(11.6)
                                                .color(p.text_tertiary),
                                        );
                                        ui.add_space(8.0);
                                    });
                                } else {
                                    for att in &paper.attachments {
                                        let (k_label, _, k_fg, _) = attachment_kind_meta(&att.kind, p.is_dark);
                                        Frame::NONE
                                            .fill(if p.is_dark { p.hover_bg } else { Color32::WHITE })
                                            .corner_radius(CornerRadius::same(11))
                                            .stroke(Stroke::new(1.0_f32, p.glass_border))
                                            .inner_margin(Margin::symmetric(10, 8))
                                            .show(ui, |ui| {
                                                ui.set_width(ui.available_width());
                                                centered_row(ui, 38.0, |ui| {
                                                    ui.vertical(|ui| {
                                                        let name_w = (ui.available_width() - 80.0).max(80.0);
                                                        let lresp = ui
                                                            .add_sized(
                                                                [name_w, 18.0],
                                                                egui::Label::new(
                                                                    egui::RichText::new(&att.name)
                                                                        .size(12.2)
                                                                        .strong()
                                                                        .color(p.text_primary),
                                                                )
                                                                .truncate()
                                                                .sense(Sense::click_and_drag()),
                                                            )
                                                            .on_hover_text("双击打开附件 · 按住拖出文件");
                                                        if can_drag_out && lresp.dragged_by(egui::PointerButton::Primary) {
                                                            let dist = ui.ctx().input(|i| {
                                                                i.pointer
                                                                    .press_origin()
                                                                    .zip(i.pointer.interact_pos())
                                                                    .map(|(a, b)| a.distance(b))
                                                                    .unwrap_or(0.0)
                                                            });
                                                            if dist >= 6.0 {
                                                                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                                                            }
                                                            if dist >= 14.0 && action.drag_out_attachment.is_none() {
                                                                action.drag_out_attachment = Some(att.id.clone());
                                                            }
                                                        } else if lresp.hovered() {
                                                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                                        }
                                                        if lresp.double_clicked() {
                                                            action.open_attachment = Some(att.id.clone());
                                                        }
                                                        ui.horizontal(|ui| {
                                                            egui::ComboBox::from_id_salt(("att_kind", &att.id))
                                                                .selected_text(egui::RichText::new(k_label).size(10.8).color(k_fg))
                                                                .width(74.0)
                                                                .show_ui(ui, |ui| {
                                                                    for (kid, klbl) in [
                                                                        ("translation", "中文翻译"),
                                                                        ("slides", "汇报 PPT"),
                                                                        ("notes", "阅读笔记"),
                                                                        ("code", "代码数据"),
                                                                        ("other", "其他附件"),
                                                                    ] {
                                                                        if ui.selectable_label(att.kind == kid, klbl).clicked() {
                                                                            action.change_att_kind = Some((att.id.clone(), kid.to_string()));
                                                                        }
                                                                    }
                                                                });
                                                            ui.label(egui::RichText::new(format_bytes(att.file_size)).size(10.8).color(p.text_tertiary));
                                                        });
                                                    });
                                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                        ui.spacing_mut().item_spacing.x = 1.0;
                                                        if icon_button(ui, AppleIcon::Trash, 24.0, 12.5, p.danger, p.danger_soft, "移除").clicked() {
                                                            action.delete_attachment = Some(att.clone());
                                                        }
                                                        if icon_button(ui, AppleIcon::Folder, 24.0, 13.0, p.text_secondary, p.selected_bg, "定位").clicked() {
                                                            action.reveal_attachment = Some(att.id.clone());
                                                        }
                                                        if icon_button(ui, AppleIcon::ExternalLink, 24.0, 13.0, p.accent, p.accent_soft, "打开").clicked() {
                                                            action.open_attachment = Some(att.id.clone());
                                                        }
                                                    });
                                                });
                                            });
                                        ui.add_space(5.0);
                                    }
                                }
                            });
                            action.att_box_rect = Some(att_resp.response.rect);

                            ui.add_space(14.0);

                            // Compact "My Notes" Card (Mockup Match!)
                            centered_row(ui, 22.0, |ui| {
                                let (er, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                                paint_icon(ui.painter(), er.center(), 13.5, AppleIcon::Edit, p.text_secondary);
                                ui.label(egui::RichText::new("我的笔记").size(13.0).strong().color(p.text_primary));
                            });
                            ui.add_space(4.0);
                            Frame::NONE
                                .fill(p.soft_surface)
                                .corner_radius(CornerRadius::same(14))
                                .stroke(Stroke::new(1.0_f32, p.glass_border))
                                .inner_margin(Margin::same(10))
                                .show(ui, |ui| {
                                    let te = ui.add(
                                        egui::TextEdit::multiline(&mut draft.note)
                                            .frame(false)
                                            .background_color(Color32::TRANSPARENT)
                                            .text_color(p.text_primary)
                                            .desired_rows(3)
                                            .hint_text("写下这篇文献的核心想法或复现要点…")
                                            .desired_width(ui.available_width()),
                                    );
                                    if te.lost_focus() && draft.note != paper.note {
                                        action.update_paper = Some((
                                            paper.id.clone(),
                                            UpdatePaper { note: Some(draft.note.clone()), ..Default::default() },
                                        ));
                                    }
                                });

                            ui.add_space(10.0);
                            centered_row(ui, 20.0, |ui| {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "导入：{}{}",
                                        format_short_date(&paper.created_at),
                                        if paper.is_read {
                                            format!("  ·  已读：{}", paper.read_at.as_deref().map(format_short_date).unwrap_or_default())
                                        } else {
                                            String::new()
                                        }
                                    ))
                                    .size(11.0)
                                    .color(p.text_tertiary),
                                );
                            });
                        }
                        1 => {
                            // Full Notes Tab (Apple Notes style)
                            ui.label(egui::RichText::new("阅读笔记（失焦自动保存）").size(12.0).color(p.text_secondary));
                            ui.add_space(6.0);
                            Frame::NONE
                                .fill(p.soft_surface)
                                .corner_radius(CornerRadius::same(14))
                                .stroke(Stroke::new(1.0_f32, p.glass_border))
                                .inner_margin(Margin::same(12))
                                .show(ui, |ui| {
                                    let te = ui.add(
                                        egui::TextEdit::multiline(&mut draft.note)
                                            .frame(false)
                                            .background_color(Color32::TRANSPARENT)
                                            .text_color(p.text_primary)
                                            .desired_rows(18)
                                            .hint_text("记录研究动机、核心方法、公式结论、实验对比与复现笔记…")
                                            .desired_width(ui.available_width()),
                                    );
                                    if te.lost_focus() && draft.note != paper.note {
                                        action.update_paper = Some((
                                            paper.id.clone(),
                                            UpdatePaper { note: Some(draft.note.clone()), ..Default::default() },
                                        ));
                                    }
                                });
                        }
                        _ => {
                            // Edit Metadata Tab
                            field_label(ui, p, "文献名称");
                            let te_title = ui.add(
                                egui::TextEdit::multiline(&mut draft.title)
                                    .background_color(p.input_bg)
                                    .text_color(p.text_primary)
                                    .desired_rows(2)
                                    .desired_width(ui.available_width()),
                            );
                            if te_title.lost_focus() {
                                let t = draft.title.trim().to_string();
                                if !t.is_empty() && t != paper.title {
                                    action.update_paper = Some((paper.id.clone(), UpdatePaper { title: Some(t), ..Default::default() }));
                                }
                            }
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                let w = ui.available_width();
                                ui.vertical(|ui| {
                                    field_label(ui, p, "作者");
                                    let te = ui.add(
                                        egui::TextEdit::singleline(&mut draft.authors)
                                            .background_color(p.input_bg)
                                            .text_color(p.text_primary)
                                            .desired_width((w - 88.0).max(100.0)),
                                    );
                                    if te.lost_focus() && draft.authors != paper.authors {
                                        action.update_paper = Some((paper.id.clone(), UpdatePaper { authors: Some(draft.authors.clone()), ..Default::default() }));
                                    }
                                });
                                ui.vertical(|ui| {
                                    field_label(ui, p, "年份");
                                    let te = ui.add(
                                        egui::TextEdit::singleline(&mut draft.year)
                                            .background_color(p.input_bg)
                                            .text_color(p.text_primary)
                                            .desired_width(70.0)
                                            .hint_text("2026"),
                                    );
                                    if te.lost_focus() {
                                        let y = draft.year.trim().parse::<i32>().ok().filter(|v| (1900..=2100).contains(v));
                                        if y != paper.year {
                                            action.update_paper = Some((paper.id.clone(), UpdatePaper { year: Some(y), ..Default::default() }));
                                        }
                                    }
                                });
                            });
                            ui.add_space(8.0);
                            field_label(ui, p, "期刊 / 会议");
                            let te_v = ui.add(
                                egui::TextEdit::singleline(&mut draft.venue)
                                    .background_color(p.input_bg)
                                    .text_color(p.text_primary)
                                    .hint_text("例如：IEEE TWC / TPAMI / arXiv")
                                    .desired_width(ui.available_width()),
                            );
                            if te_v.lost_focus() && draft.venue != paper.venue {
                                action.update_paper = Some((paper.id.clone(), UpdatePaper { venue: Some(draft.venue.clone()), ..Default::default() }));
                            }
                            ui.add_space(8.0);
                            field_label(ui, p, "分类文件夹");
                            let current_name = paper
                                .category_id
                                .as_deref()
                                .and_then(|cid| categories.iter().find(|c| c.id == cid))
                                .map(|c| c.name.as_str())
                                .unwrap_or("未分类");
                            egui::ComboBox::from_id_salt("detail_cat")
                                .selected_text(current_name)
                                .width(ui.available_width() - 8.0)
                                .show_ui(ui, |ui| {
                                    if ui.selectable_label(paper.category_id.is_none(), "未分类").clicked() {
                                        action.update_paper = Some((paper.id.clone(), UpdatePaper { category_id: Some(None), ..Default::default() }));
                                    }
                                    for c in categories {
                                        let sel = paper.category_id.as_deref() == Some(c.id.as_str());
                                        if ui.selectable_label(sel, &c.name).clicked() {
                                            action.update_paper = Some((paper.id.clone(), UpdatePaper { category_id: Some(Some(c.id.clone())), ..Default::default() }));
                                        }
                                    }
                                });
                            ui.add_space(8.0);
                            field_label(ui, p, "标签（逗号分隔，自动马卡龙配色）");
                            let te_tags = ui.add(
                                egui::TextEdit::singleline(&mut draft.tags)
                                    .background_color(p.input_bg)
                                    .text_color(p.text_primary)
                                    .hint_text("射频指纹, 深度学习, 开集识别")
                                    .desired_width(ui.available_width()),
                            );
                            if te_tags.lost_focus() && draft.tags != paper.tags {
                                action.update_paper = Some((paper.id.clone(), UpdatePaper { tags: Some(draft.tags.clone()), ..Default::default() }));
                            }
                            ui.add_space(14.0);
                            ui.label(egui::RichText::new(format!("文件名：{}", paper.file_name)).size(11.2).color(p.text_tertiary));
                            ui.label(egui::RichText::new(format!("大小：{}", format_bytes(paper.file_size))).size(11.2).color(p.text_tertiary));
                            ui.label(
                                egui::RichText::new(format!(
                                    "存储方式：{}",
                                    if paper.storage_mode == "managed" { "托管复制到软件库" } else { "仅关联原路径" }
                                ))
                                .size(11.2)
                                .color(p.text_tertiary),
                            );
                        }
                    }
                    });
            });

            if body_veil_a > 0 {
                ui.painter().rect_filled(
                    body_clip,
                    CornerRadius { nw: 0, sw: 0, ne: 0, se: corner_r },
                    with_alpha(p.main_bg, body_veil_a),
                );
            }
        });
    });

    action
}

fn info_meta_row(ui: &mut Ui, p: &GlassPalette, icon: AppleIcon, text: &str) {
    centered_row(ui, 20.0, |ui| {
        ui.spacing_mut().item_spacing.x = 7.0;
        let (ir, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
        paint_icon(ui.painter(), ir.center(), 13.5, icon, p.text_secondary);
        ui.add(egui::Label::new(egui::RichText::new(text).size(12.6).color(p.text_primary)).truncate());
    });
}

fn field_label(ui: &mut Ui, p: &GlassPalette, text: &str) {
    ui.label(egui::RichText::new(text).size(11.5).strong().color(p.text_secondary));
    ui.add_space(2.0);
}

fn removable_tag_pill(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    text: &str,
    fg: Color32,
    bg: Color32,
) -> (bool, bool) {
    let font = egui::FontId::proportional(11.0);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), fg);
    let w = galley.size().x + 26.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 20.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(10), bg);

    let lbl_rect = Rect::from_min_max(rect.min, Pos2::new(rect.right() - 16.0, rect.max.y));
    let rm_rect = Rect::from_min_max(Pos2::new(rect.right() - 16.0, rect.min.y), rect.max);
    let base_id = ui.make_persistent_id(id_salt);
    let lbl_resp = ui.interact(lbl_rect, base_id.with("lbl"), Sense::click());
    let rm_resp = ui.interact(rm_rect, base_id.with("rm"), Sense::click());

    ui.painter().text(
        Pos2::new(rect.left() + 8.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        font,
        fg,
    );
    let xc = Pos2::new(rect.right() - 9.0, rect.center().y);
    if rm_resp.hovered() {
        ui.painter().circle_filled(xc, 6.2, with_alpha(fg, 40));
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    } else if lbl_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    paint_icon(ui.painter(), xc, 7.5, AppleIcon::Close, with_alpha(fg, if rm_resp.hovered() { 255 } else { 185 }));
    (lbl_resp.on_hover_text("点击按此标签筛选").clicked(), rm_resp.on_hover_text("移除标签").clicked())
}

fn add_tag_pill(ui: &mut Ui, p: &GlassPalette) -> egui::Response {
    let font = egui::FontId::proportional(11.0);
    let text = "添加标签";
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), p.accent);
    let w = galley.size().x + 25.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 20.0), Sense::click());
    let cr = CornerRadius::same(10);
    ui.painter().rect_filled(
        rect,
        cr,
        if resp.hovered() {
            with_alpha(p.accent, if p.is_dark { 62 } else { 36 })
        } else {
            p.accent_soft
        },
    );
    ui.painter().rect_stroke(
        rect,
        cr,
        Stroke::new(1.0_f32, with_alpha(p.accent, if resp.hovered() { 150 } else { 90 })),
        egui::StrokeKind::Inside,
    );
    paint_icon(ui.painter(), Pos2::new(rect.left() + 9.0, rect.center().y), 8.5, AppleIcon::Plus, p.accent);
    ui.painter().text(
        Pos2::new(rect.left() + 17.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        font,
        p.accent,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.on_hover_text("快捷添加或切换标签")
}

fn selectable_tag_pill(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    text: &str,
    fg: Color32,
    bg: Color32,
    active: bool,
    accent: Color32,
) -> egui::Response {
    let font = egui::FontId::proportional(11.2);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), fg);
    let icon_pad = if active { 12.0 } else { 0.0 };
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(galley.size().x + 14.0 + icon_pad, 22.0), Sense::click());
    let cr = CornerRadius::same(11);
    let _ = ui.make_persistent_id(id_salt);
    ui.painter().rect_filled(rect, cr, bg);
    if active || resp.hovered() {
        ui.painter().rect_stroke(
            rect,
            cr,
            Stroke::new(if active { 1.4_f32 } else { 1.0_f32 }, if active { accent } else { with_alpha(fg, 120) }),
            egui::StrokeKind::Inside,
        );
    }
    if active {
        paint_icon(
            ui.painter(),
            Pos2::new(rect.left() + 10.0, rect.center().y),
            9.5,
            AppleIcon::Check,
            fg,
        );
        ui.painter().text(
            Pos2::new(rect.left() + 18.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            text,
            font,
            fg,
        );
    } else {
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, text, font, fg);
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}
