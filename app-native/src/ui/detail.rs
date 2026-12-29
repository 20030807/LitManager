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
    draft: &mut PaperDraft,
    active_tab: &mut usize,
    att_drag_hover: bool,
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
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                    if let Some(cid) = paper.category_id.as_deref() {
                        if let Some(cat) = categories.iter().find(|c| c.id == cid) {
                            let (fg, bg) = pastel_tag_colors(&cat.name, p.is_dark);
                            draw_badge(ui, &cat.name, fg, bg);
                        }
                    }
                    for tag in paper.tags.split(',').map(str::trim).filter(|t| !t.is_empty()) {
                        let (fg, bg) = pastel_tag_colors(tag, p.is_dark);
                        draw_badge(ui, tag, fg, bg);
                    }
                    if paper.attachments.iter().any(|a| a.kind == "translation") {
                        let (_, _, fg, bg) = attachment_kind_meta("translation", p.is_dark);
                        draw_badge(ui, "含中文翻译", fg, bg);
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
                                            let (tr, tresp) = ui.allocate_exact_size(Vec2::new(62.0, 80.0), Sense::click());
                                            paint_paper_thumbnail(ui.painter(), tr, &paper.venue, &paper.title, &paper.file_name, p);
                                            if tresp.hovered() {
                                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                            }
                                            if tresp.on_hover_text("点击打开原文献").clicked() {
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
                                                                .sense(Sense::click()),
                                                            )
                                                            .on_hover_text("双击打开附件");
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
