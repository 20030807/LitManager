use crate::db::{Category, Paper};
use crate::ui::theme::{attachment_kind_meta, pastel_tag_colors, GlassPalette};
use crate::ui::widgets::{
    animate_button, apple_dropdown_pill, centered_row, draw_badge, filter_pill, format_bytes,
    format_short_date, icon_button, lerp_color, paint_apple_hover_sheen, paint_click_fx,
    paint_icon, paint_paper_thumbnail, parse_hex_color, read_status_pill, scale_rect_center,
    star_button, with_alpha, AppleIcon,
};
use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, Pos2, Rect, Sense,
    Shadow, Stroke, StrokeKind, Ui, Vec2,
};
use std::collections::{HashMap, HashSet};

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
    pub batch_set_read: Option<(Vec<String>, bool)>,
    pub batch_set_category: Option<(Vec<String>, Option<String>)>,
    pub batch_add_tag: Option<(Vec<String>, String)>,
    pub batch_delete: Option<Vec<Paper>>,
    pub select_tag: Option<Option<String>>,
    pub drag_out_papers: Option<Vec<String>>,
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
            batch_set_read: None,
            batch_set_category: None,
            batch_add_tag: None,
            batch_delete: None,
            select_tag: None,
            drag_out_papers: None,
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
    all_tags: &[(String, i64)],
    available_years: &[i32],
    view: &str,
    date_filter: &mut String,
    selected_tag: Option<&str>,
    sort: &mut String,
    selected_paper_id: Option<&str>,
    multi_select_mode: &mut bool,
    selected_ids: &mut HashSet<String>,
    can_drag_out: bool,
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

                // Date / Year filter pill + floating Apple menu
                let df_active = date_filter.as_str() != "all";
                let df_label = match date_filter.as_str() {
                    "today" => "今天".to_string(),
                    "7d" => "近7天".to_string(),
                    "30d" => "近30天".to_string(),
                    "this_month" => "本月".to_string(),
                    "this_year" => "今年".to_string(),
                    "year:unknown" => "未知年份".to_string(),
                    s if s.starts_with("year:") => format!("{}年", s.trim_start_matches("year:")),
                    _ => "日期".to_string(),
                };
                let df_resp = date_filter_pill(ui, &df_label, df_active, p);
                {
                    let ctx = ui.ctx().clone();
                    let df_menu_id = egui::Id::new("date_filter_menu_open");
                    let mut df_open =
                        ctx.data(|d| d.get_temp::<bool>(df_menu_id).unwrap_or(false));
                    let mut opened_df_this_frame = false;
                    if df_resp.clicked() {
                        opened_df_this_frame = true;
                        df_open = !df_open;
                    }
                    if df_open {
                        let menu_w = 174.0_f32;
                        let screen = ctx.screen_rect();
                        let mut mx = df_resp.rect.left();
                        if mx + menu_w > screen.right() - 8.0 {
                            mx = screen.right() - menu_w - 8.0;
                        }
                        if mx < screen.left() + 8.0 {
                            mx = screen.left() + 8.0;
                        }
                        let my = df_resp.rect.bottom() + 6.0;
                        let mut close_df = false;

                        let area_resp = egui::Area::new(egui::Id::new("date_filter_menu_area"))
                            .order(egui::Order::Foreground)
                            .fixed_pos(Pos2::new(mx, my))
                            .show(&ctx, |ui| {
                                Frame::NONE
                                    .fill(p.glass_strong_bg)
                                    .corner_radius(CornerRadius::same(12))
                                    .stroke(Stroke::new(1.0_f32, p.glass_border))
                                    .shadow(Shadow {
                                        offset: [0, 8],
                                        blur: 22,
                                        spread: 0,
                                        color: p.shadow_color,
                                    })
                                    .inner_margin(Margin::same(6))
                                    .show(ui, |ui| {
                                        ui.set_min_width(menu_w - 12.0);
                                        ui.set_max_width(menu_w - 12.0);
                                        ui.spacing_mut().item_spacing.y = 0.0;

                                        section_hdr(ui, p, "导入时间");
                                        for (val, lbl) in [
                                            ("all", "全部日期"),
                                            ("today", "今天导入"),
                                            ("7d", "最近 7 天"),
                                            ("30d", "最近 30 天"),
                                            ("this_month", "本月导入"),
                                            ("this_year", "今年导入"),
                                        ] {
                                            let sel = date_filter.as_str() == val;
                                            if check_menu_row(ui, p, lbl, sel).clicked() {
                                                *date_filter = val.to_string();
                                                close_df = true;
                                            }
                                        }

                                        menu_sep(ui, p);
                                        section_hdr(ui, p, "发表年份");
                                        for yr in available_years {
                                            let val = format!("year:{}", yr);
                                            let lbl = format!("{} 年", yr);
                                            let sel = date_filter.as_str() == val.as_str();
                                            if check_menu_row(ui, p, &lbl, sel).clicked() {
                                                *date_filter = val;
                                                close_df = true;
                                            }
                                        }
                                        let unk_sel = date_filter.as_str() == "year:unknown";
                                        if check_menu_row(ui, p, "未知年份", unk_sel).clicked() {
                                            *date_filter = "year:unknown".to_string();
                                            close_df = true;
                                        }
                                    });
                            });

                        let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
                        let clicked_outside = !opened_df_this_frame
                            && ctx.input(|i| {
                                (i.pointer.primary_clicked() || i.pointer.secondary_clicked())
                                    && i.pointer
                                        .interact_pos()
                                        .map(|pos| {
                                            !area_resp.response.rect.contains(pos)
                                                && !df_resp.rect.contains(pos)
                                        })
                                        .unwrap_or(false)
                            });
                        if close_df || esc || clicked_outside {
                            df_open = false;
                        }
                    }
                    ctx.data_mut(|d| {
                        if df_open {
                            d.insert_temp(df_menu_id, true);
                        } else {
                            d.remove::<bool>(df_menu_id);
                        }
                    });
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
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

                    let ms_label = if *multi_select_mode { "完成" } else { "多选" };
                    if filter_pill(ui, ms_label, *multi_select_mode, p).clicked() {
                        *multi_select_mode = !*multi_select_mode;
                        if !*multi_select_mode {
                            selected_ids.clear();
                            ui.ctx().data_mut(|d| {
                                d.remove::<bool>(egui::Id::new("batch_cat_menu_open"));
                            });
                        }
                    }
                });
            });

            // Smooth multi-select animation factor (0.0 -> 1.0 over 180ms)
            let ms_t = ui.ctx().animate_bool_with_time(
                egui::Id::new("multi_select_anim"),
                *multi_select_mode,
                0.18,
            );

            // Batch Action Bar shown when multi-select mode is active
            if *multi_select_mode {
                ui.add_space(6.0);
                let selected_papers: Vec<Paper> = papers
                    .iter()
                    .filter(|x| selected_ids.contains(&x.id))
                    .cloned()
                    .collect();
                let sel_ids_vec: Vec<String> =
                    selected_papers.iter().map(|x| x.id.clone()).collect();
                let sel_count = selected_papers.len();
                let all_selected = !papers.is_empty() && sel_count == papers.len();
                let has_sel = sel_count > 0;

                Frame::NONE
                    .fill(p.soft_surface)
                    .corner_radius(CornerRadius::same(12))
                    .stroke(Stroke::new(1.0_f32, p.glass_border))
                    .inner_margin(Margin::symmetric(10, 5))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        centered_row(ui, 26.0, |ui| {
                            ui.spacing_mut().item_spacing.x = 7.0;
                            let sel_lbl = if all_selected { "取消全选" } else { "全选" };
                            if batch_pill_btn(
                                ui,
                                "batch_toggle_all",
                                sel_lbl,
                                None,
                                false,
                                p,
                                !papers.is_empty(),
                                None,
                            )
                            .clicked()
                            {
                                if all_selected {
                                    selected_ids.clear();
                                } else {
                                    for paper in papers {
                                        selected_ids.insert(paper.id.clone());
                                    }
                                }
                            }
                            let count_col = if has_sel { p.accent } else { p.text_tertiary };
                            ui.label(
                                egui::RichText::new(format!("已选 {} 篇", sel_count))
                                    .size(12.0)
                                    .strong()
                                    .color(count_col),
                            );

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 5.0;

                                if batch_pill_btn(
                                    ui,
                                    "batch_delete",
                                    "删除",
                                    Some(AppleIcon::Trash),
                                    false,
                                    p,
                                    has_sel,
                                    Some((p.danger, p.danger_soft)),
                                )
                                .clicked()
                                {
                                    action.batch_delete = Some(selected_papers.clone());
                                }

                                // Category assignment button with floating Apple dropdown menu
                                let cat_btn_resp = batch_pill_btn(
                                    ui,
                                    "batch_cat",
                                    "分类",
                                    Some(AppleIcon::ChevronDown),
                                    true,
                                    p,
                                    has_sel,
                                    None,
                                );
                                let ctx = ui.ctx().clone();
                                let cat_menu_id = egui::Id::new("batch_cat_menu_open");
                                let mut cat_menu_open =
                                    ctx.data(|d| d.get_temp::<bool>(cat_menu_id).unwrap_or(false));
                                let mut opened_cat_this_frame = false;
                                if cat_btn_resp.clicked() && has_sel {
                                    opened_cat_this_frame = true;
                                    cat_menu_open = !cat_menu_open;
                                }
                                if !has_sel {
                                    cat_menu_open = false;
                                }
                                if cat_menu_open {
                                    let menu_w = 156.0_f32;
                                    let screen = ctx.screen_rect();
                                    let mut mx = cat_btn_resp.rect.right() - menu_w;
                                    if mx < screen.left() + 8.0 {
                                        mx = screen.left() + 8.0;
                                    }
                                    if mx + menu_w > screen.right() - 8.0 {
                                        mx = screen.right() - menu_w - 8.0;
                                    }
                                    let my = cat_btn_resp.rect.bottom() + 6.0;
                                    let mut close_cat_menu = false;

                                    let area_resp = egui::Area::new(egui::Id::new("batch_cat_menu_area"))
                                        .order(egui::Order::Foreground)
                                        .fixed_pos(Pos2::new(mx, my))
                                        .show(&ctx, |ui| {
                                            Frame::NONE
                                                .fill(p.glass_strong_bg)
                                                .corner_radius(CornerRadius::same(12))
                                                .stroke(Stroke::new(1.0_f32, p.glass_border))
                                                .shadow(Shadow {
                                                    offset: [0, 8],
                                                    blur: 22,
                                                    spread: 0,
                                                    color: p.shadow_color,
                                                })
                                                .inner_margin(Margin::same(6))
                                                .show(ui, |ui| {
                                                    ui.set_min_width(menu_w - 12.0);
                                                    ui.set_max_width(menu_w - 12.0);
                                                    ui.spacing_mut().item_spacing.y = 0.0;

                                                    if cat_menu_row(ui, p, None, "未分类").clicked() {
                                                        action.batch_set_category =
                                                            Some((sel_ids_vec.clone(), None));
                                                        close_cat_menu = true;
                                                    }
                                                    if !categories.is_empty() {
                                                        menu_sep(ui, p);
                                                    }
                                                    for cat in categories {
                                                        if cat_menu_row(
                                                            ui,
                                                            p,
                                                            Some(parse_hex_color(&cat.color)),
                                                            &cat.name,
                                                        )
                                                        .clicked()
                                                        {
                                                            action.batch_set_category = Some((
                                                                sel_ids_vec.clone(),
                                                                Some(cat.id.clone()),
                                                            ));
                                                            close_cat_menu = true;
                                                        }
                                                    }
                                                });
                                        });

                                    let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
                                    let clicked_outside = !opened_cat_this_frame
                                        && ctx.input(|i| {
                                            (i.pointer.primary_clicked()
                                                || i.pointer.secondary_clicked())
                                                && i.pointer
                                                    .interact_pos()
                                                    .map(|pos| {
                                                        !area_resp.response.rect.contains(pos)
                                                            && !cat_btn_resp.rect.contains(pos)
                                                    })
                                                    .unwrap_or(false)
                                        });
                                    if close_cat_menu || esc || clicked_outside {
                                        cat_menu_open = false;
                                    }
                                }
                                ctx.data_mut(|d| {
                                    if cat_menu_open {
                                        d.insert_temp(cat_menu_id, true);
                                    } else {
                                        d.remove::<bool>(cat_menu_id);
                                    }
                                });

                                // Batch tag popover button
                                let btag_btn_resp = batch_pill_btn(
                                    ui,
                                    "batch_tag",
                                    "标签",
                                    Some(AppleIcon::ChevronDown),
                                    true,
                                    p,
                                    has_sel,
                                    None,
                                );
                                let btag_menu_id = egui::Id::new("batch_tag_menu_open");
                                let btag_input_id = egui::Id::new("batch_tag_input_buf");
                                let mut btag_open =
                                    ctx.data(|d| d.get_temp::<bool>(btag_menu_id).unwrap_or(false));
                                let mut btag_opened_now = false;
                                if btag_btn_resp.clicked() && has_sel {
                                    btag_opened_now = true;
                                    btag_open = !btag_open;
                                }
                                if !has_sel {
                                    btag_open = false;
                                }
                                if btag_open {
                                    let menu_w = 224.0_f32;
                                    let screen = ctx.screen_rect();
                                    let mut mx = btag_btn_resp.rect.right() - menu_w;
                                    if mx < screen.left() + 8.0 {
                                        mx = screen.left() + 8.0;
                                    }
                                    if mx + menu_w > screen.right() - 8.0 {
                                        mx = screen.right() - menu_w - 8.0;
                                    }
                                    let my = btag_btn_resp.rect.bottom() + 6.0;
                                    let mut buf = ctx
                                        .data(|d| d.get_temp::<String>(btag_input_id))
                                        .unwrap_or_default();
                                    let mut close_btag = false;

                                    let area_resp = egui::Area::new(egui::Id::new("batch_tag_menu_area"))
                                        .order(egui::Order::Foreground)
                                        .fixed_pos(Pos2::new(mx, my))
                                        .show(&ctx, |ui| {
                                            Frame::NONE
                                                .fill(p.glass_strong_bg)
                                                .corner_radius(CornerRadius::same(12))
                                                .stroke(Stroke::new(1.0_f32, p.glass_border))
                                                .shadow(Shadow {
                                                    offset: [0, 8],
                                                    blur: 22,
                                                    spread: 0,
                                                    color: p.shadow_color,
                                                })
                                                .inner_margin(Margin::same(10))
                                                .show(ui, |ui| {
                                                    ui.set_min_width(menu_w - 20.0);
                                                    ui.set_max_width(menu_w - 20.0);
                                                    ui.spacing_mut().item_spacing.y = 8.0;
                                                    let mut submit = false;
                                                    centered_row(ui, 26.0, |ui| {
                                                        ui.spacing_mut().item_spacing.x = 6.0;
                                                        let te = ui.add(
                                                            egui::TextEdit::singleline(&mut buf)
                                                                .id_salt("batch_tag_te")
                                                                .background_color(p.input_bg)
                                                                .text_color(p.text_primary)
                                                                .hint_text("输入标签按回车…")
                                                                .desired_width(menu_w - 20.0 - 54.0),
                                                        );
                                                        if btag_opened_now {
                                                            te.request_focus();
                                                        }
                                                        if (te.lost_focus() || te.has_focus())
                                                            && ctx.input(|i| i.key_pressed(egui::Key::Enter))
                                                        {
                                                            submit = true;
                                                        }
                                                        let (br, bresp) = ui.allocate_exact_size(
                                                            Vec2::new(46.0, 24.0),
                                                            Sense::click(),
                                                        );
                                                        ui.painter().rect_filled(
                                                            br,
                                                            CornerRadius::same(8),
                                                            if bresp.hovered() {
                                                                p.accent_hover
                                                            } else {
                                                                p.accent
                                                            },
                                                        );
                                                        ui.painter().text(
                                                            br.center(),
                                                            Align2::CENTER_CENTER,
                                                            "添加",
                                                            FontId::proportional(11.4),
                                                            Color32::WHITE,
                                                        );
                                                        if bresp.hovered() {
                                                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                                        }
                                                        if bresp.clicked() {
                                                            submit = true;
                                                        }
                                                    });
                                                    if submit && !buf.trim().is_empty() {
                                                        action.batch_add_tag = Some((
                                                            sel_ids_vec.clone(),
                                                            buf.trim().to_string(),
                                                        ));
                                                        buf.clear();
                                                        close_btag = true;
                                                    }
                                                    if !all_tags.is_empty() {
                                                        ui.horizontal_wrapped(|ui| {
                                                            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                                                            for (t, _c) in all_tags {
                                                                let (fg, bg) = pastel_tag_colors(t, p.is_dark);
                                                                let font = FontId::proportional(11.0);
                                                                let g = ui.painter().layout_no_wrap(t.clone(), font.clone(), fg);
                                                                let (tr, tresp) = ui.allocate_exact_size(
                                                                    Vec2::new(g.size().x + 12.0, 20.0),
                                                                    Sense::click(),
                                                                );
                                                                ui.painter().rect_filled(tr, CornerRadius::same(10), bg);
                                                                if tresp.hovered() {
                                                                    ui.painter().rect_stroke(
                                                                        tr,
                                                                        CornerRadius::same(10),
                                                                        Stroke::new(1.0_f32, with_alpha(fg, 120)),
                                                                        StrokeKind::Inside,
                                                                    );
                                                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                                                }
                                                                ui.painter().text(tr.center(), Align2::CENTER_CENTER, t, font, fg);
                                                                if tresp.clicked() {
                                                                    action.batch_add_tag = Some((sel_ids_vec.clone(), t.clone()));
                                                                    close_btag = true;
                                                                }
                                                            }
                                                        });
                                                    }
                                                });
                                        });

                                    ctx.data_mut(|d| {
                                        if close_btag {
                                            d.remove::<String>(btag_input_id);
                                        } else {
                                            d.insert_temp(btag_input_id, buf);
                                        }
                                    });
                                    let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
                                    let clicked_outside = !btag_opened_now
                                        && ctx.input(|i| {
                                            (i.pointer.primary_clicked()
                                                || i.pointer.secondary_clicked())
                                                && i.pointer
                                                    .interact_pos()
                                                    .map(|pos| {
                                                        !area_resp.response.rect.contains(pos)
                                                            && !btag_btn_resp.rect.contains(pos)
                                                    })
                                                    .unwrap_or(false)
                                        });
                                    if close_btag || esc || clicked_outside {
                                        btag_open = false;
                                    }
                                }
                                ctx.data_mut(|d| {
                                    if btag_open {
                                        d.insert_temp(btag_menu_id, true);
                                    } else {
                                        d.remove::<bool>(btag_menu_id);
                                    }
                                });

                                if batch_pill_btn(
                                    ui,
                                    "batch_unread",
                                    "未读",
                                    Some(AppleIcon::Circle),
                                    false,
                                    p,
                                    has_sel,
                                    None,
                                )
                                .clicked()
                                {
                                    action.batch_set_read = Some((sel_ids_vec.clone(), false));
                                }

                                if batch_pill_btn(
                                    ui,
                                    "batch_read",
                                    "已读",
                                    Some(AppleIcon::Check),
                                    false,
                                    p,
                                    has_sel,
                                    Some((p.success, p.success_soft)),
                                )
                                .clicked()
                                {
                                    action.batch_set_read = Some((sel_ids_vec.clone(), true));
                                }
                            });
                        });
                    });
            }

            if let Some(tag_name) = selected_tag {
                ui.add_space(4.0);
                centered_row(ui, 24.0, |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(egui::RichText::new("标签筛选:").size(11.6).color(p.text_secondary));
                    let (fg, bg) = pastel_tag_colors(tag_name, p.is_dark);
                    let font = FontId::proportional(11.2);
                    let txt = format!("# {}  ×", tag_name);
                    let g = ui.painter().layout_no_wrap(txt.clone(), font.clone(), fg);
                    let (cr_rect, cresp) = ui.allocate_exact_size(Vec2::new(g.size().x + 16.0, 21.0), Sense::click());
                    ui.painter().rect_filled(cr_rect, CornerRadius::same(11), bg);
                    ui.painter().rect_stroke(
                        cr_rect,
                        CornerRadius::same(11),
                        Stroke::new(1.0_f32, with_alpha(fg, if cresp.hovered() { 150 } else { 70 })),
                        StrokeKind::Inside,
                    );
                    ui.painter().text(cr_rect.center(), Align2::CENTER_CENTER, txt, font, fg);
                    if cresp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if cresp.on_hover_text("清除标签筛选").clicked() {
                        action.select_tag = Some(None);
                    }
                });
            }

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
                    .drag_to_scroll(false)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        let row_w = (ui.available_width() - 4.0).max(240.0);
                        for paper in papers {
                            let is_selected = selected_paper_id == Some(paper.id.as_str());
                            let is_checked = *multi_select_mode && selected_ids.contains(&paper.id);
                            let card_active = if *multi_select_mode { is_checked } else { is_selected };
                            let row_h = 94.0;
                            let (rr_raw, rresp) = ui.allocate_exact_size(Vec2::new(row_w, row_h), Sense::click_and_drag());
                            let (hov, prs) = animate_button(ui, &rresp);
                            // Gentle macOS hover lift (2px up) on non-active cards
                            let lift_y = if card_active { 0.0 } else { -2.0 * hov };
                            let rr = rr_raw.translate(Vec2::new(0.0, lift_y));
                            let rp = ui.painter().clone();

                            // Apple Native List Row: selected/checked has #E8EDF7 fill + 3.5px #007AFF left accent bar!
                            if card_active {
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

                            // Animated circular Apple checkbox on left when multi-select mode is active
                            let cb_offset = 28.0 * ms_t;
                            if ms_t > 0.05 {
                                let cb_c = Pos2::new(rr.left() + 24.0, rr.center().y);
                                if is_checked {
                                    rp.circle_filled(
                                        cb_c,
                                        9.0 * ms_t,
                                        with_alpha(p.accent, (255.0 * ms_t).round() as u8),
                                    );
                                    paint_icon(
                                        &rp,
                                        cb_c,
                                        10.5 * ms_t,
                                        AppleIcon::Check,
                                        with_alpha(Color32::WHITE, (255.0 * ms_t).round() as u8),
                                    );
                                } else {
                                    let stroke_col = lerp_color(p.text_tertiary, p.accent, hov);
                                    rp.circle_stroke(
                                        cb_c,
                                        8.5 * ms_t,
                                        Stroke::new(
                                            1.5_f32,
                                            with_alpha(stroke_col, (255.0 * ms_t).round() as u8),
                                        ),
                                    );
                                }
                            }

                            // Miniature Academic Paper Cover Thumbnail (46x60)
                            let thumb_rect = Rect::from_min_size(
                                Pos2::new(rr.left() + 16.0 + cb_offset, rr.center().y - 30.0),
                                Vec2::new(46.0, 60.0),
                            );
                            paint_paper_thumbnail(&rp, thumb_rect, &paper.venue, &paper.title, &paper.file_name, p);

                            // Title + metadata + pastel tag pills
                            let text_left = thumb_rect.right() + 16.0;
                            let right_col_w = 136.0;
                            let title_max_w = (rr.right() - right_col_w - text_left - 8.0).max(120.0);

                            let title_col = if card_active {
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
                                for tag in crate::db::parse_tags(&paper.tags).into_iter().take(2) {
                                    let (fg, bg) = pastel_tag_colors(&tag, p.is_dark);
                                    draw_badge(ui, &tag, fg, bg);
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

                            if can_drag_out
                                && rresp.dragged_by(egui::PointerButton::Primary)
                                && !status_clicked
                                && !star_clicked
                                && !more_clicked
                            {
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
                                if dist >= 14.0 && action.drag_out_papers.is_none() {
                                    if *multi_select_mode
                                        && selected_ids.contains(&paper.id)
                                        && selected_ids.len() > 1
                                    {
                                        let ids: Vec<String> = papers
                                            .iter()
                                            .filter(|x| selected_ids.contains(&x.id))
                                            .map(|x| x.id.clone())
                                            .collect();
                                        action.drag_out_papers = Some(ids);
                                    } else {
                                        action.drag_out_papers = Some(vec![paper.id.clone()]);
                                    }
                                }
                            } else if rresp.hovered() && !status_clicked && !star_clicked && !more_clicked {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if rresp.clicked() && !status_clicked && !star_clicked && !more_clicked {
                                if *multi_select_mode {
                                    if selected_ids.contains(&paper.id) {
                                        selected_ids.remove(&paper.id);
                                    } else {
                                        selected_ids.insert(paper.id.clone());
                                    }
                                    action.select_paper = Some(paper.id.clone());
                                } else {
                                    action.select_paper = Some(paper.id.clone());
                                }
                            }
                            if !*multi_select_mode
                                && rresp.double_clicked()
                                && !status_clicked
                                && !star_clicked
                                && !more_clicked
                            {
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

#[allow(clippy::too_many_arguments)]
fn batch_pill_btn(
    ui: &mut Ui,
    id_salt: &str,
    label: &str,
    icon: Option<AppleIcon>,
    icon_right: bool,
    p: &GlassPalette,
    enabled: bool,
    tint: Option<(Color32, Color32)>,
) -> egui::Response {
    let font = FontId::proportional(11.6);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), p.text_primary);
    let icon_w = if icon.is_some() { 15.0 } else { 0.0 };
    let w = (galley.size().x + icon_w + 18.0).max(46.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 24.0), sense);
    let (hov, prs) = if enabled {
        animate_button(ui, &resp)
    } else {
        (0.0, 0.0)
    };
    let dr = scale_rect_center(rect, 1.0 - prs * 0.04);
    let cr = CornerRadius::same(12);
    let painter = ui.painter();

    let (base_fg, base_bg) = if let Some((tfg, tbg)) = tint {
        (tfg, tbg)
    } else {
        (p.text_primary, if p.is_dark { p.hover_bg } else { Color32::WHITE })
    };
    let fg = if enabled {
        base_fg
    } else {
        with_alpha(p.text_tertiary, 145)
    };
    let bg = if enabled {
        lerp_color(base_bg, with_alpha(base_fg, if p.is_dark { 52 } else { 32 }), hov * 0.45)
    } else {
        with_alpha(base_bg, if p.is_dark { 95 } else { 145 })
    };
    painter.rect_filled(dr, cr, bg);
    painter.rect_stroke(
        dr,
        cr,
        Stroke::new(
            1.0_f32,
            if enabled && hov > 0.01 {
                lerp_color(p.glass_border, with_alpha(base_fg, 90), hov)
            } else {
                p.glass_border
            },
        ),
        StrokeKind::Inside,
    );
    if enabled {
        paint_apple_hover_sheen(painter, dr, cr, hov, p.is_dark);
        let _ = paint_click_fx(ui, painter, dr, cr, &resp, base_fg);
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }

    let total_inner = galley.size().x + if icon.is_some() { 14.0 } else { 0.0 };
    let start_x = dr.center().x - total_inner * 0.5;
    if let Some(ic) = icon {
        if icon_right {
            painter.text(Pos2::new(start_x, dr.center().y), Align2::LEFT_CENTER, label, font, fg);
            paint_icon(
                painter,
                Pos2::new(start_x + galley.size().x + 9.0, dr.center().y),
                10.5,
                ic,
                fg,
            );
        } else {
            paint_icon(painter, Pos2::new(start_x + 5.0, dr.center().y), 11.5, ic, fg);
            painter.text(
                Pos2::new(start_x + 14.0, dr.center().y),
                Align2::LEFT_CENTER,
                label,
                font,
                fg,
            );
        }
    } else {
        painter.text(dr.center(), Align2::CENTER_CENTER, label, font, fg);
    }
    let _ = id_salt;
    resp
}

fn cat_menu_row(ui: &mut Ui, p: &GlassPalette, dot_color: Option<Color32>, label: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::click());
    let (hov, _) = animate_button(ui, &resp);
    let painter = ui.painter();
    if hov > 0.01 {
        painter.rect_filled(rect, CornerRadius::same(8), lerp_color(Color32::TRANSPARENT, p.hover_bg, hov));
    }
    let dot_c = Pos2::new(rect.left() + 14.0, rect.center().y);
    if let Some(c) = dot_color {
        painter.circle_filled(dot_c, 4.0, c);
    } else {
        painter.circle_stroke(dot_c, 4.0, Stroke::new(1.2_f32, p.text_tertiary));
    }
    painter.text(
        Pos2::new(rect.left() + 26.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.2),
        p.text_primary,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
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

fn date_filter_pill(ui: &mut Ui, label: &str, active: bool, p: &GlassPalette) -> egui::Response {
    let font = FontId::proportional(12.2);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), p.text_primary);
    let w = (galley.size().x + 42.0).max(66.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 28.0), Sense::click());
    let (hov, prs) = animate_button(ui, &resp);
    let dr = scale_rect_center(rect, 1.0 - prs * 0.03);
    let cr = CornerRadius::same(14);
    let painter = ui.painter();

    let (bg, fg, bdr) = if active {
        (
            lerp_color(p.accent_soft, with_alpha(p.accent, if p.is_dark { 72 } else { 42 }), hov),
            p.accent,
            with_alpha(p.accent, 145),
        )
    } else {
        (
            lerp_color(p.soft_surface, p.hover_bg, hov),
            lerp_color(p.text_secondary, p.text_primary, hov),
            p.glass_border,
        )
    };
    painter.rect_filled(dr, cr, bg);
    painter.rect_stroke(dr, cr, Stroke::new(1.0_f32, bdr), StrokeKind::Inside);
    paint_apple_hover_sheen(painter, dr, cr, hov, p.is_dark);
    let _ = paint_click_fx(ui, painter, dr, cr, &resp, p.accent);

    paint_icon(painter, Pos2::new(dr.left() + 13.0, dr.center().y), 11.5, AppleIcon::Calendar, fg);
    painter.text(Pos2::new(dr.left() + 23.0, dr.center().y), Align2::LEFT_CENTER, label, font, fg);
    paint_icon(painter, Pos2::new(dr.right() - 12.0, dr.center().y), 10.5, AppleIcon::ChevronDown, fg);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.on_hover_text("按导入时间或发表年份筛选")
}

fn section_hdr(ui: &mut Ui, p: &GlassPalette, title: &str) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::hover());
    ui.painter().text(
        Pos2::new(r.left() + 8.0, r.center().y),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(10.6),
        p.text_tertiary,
    );
}

fn check_menu_row(ui: &mut Ui, p: &GlassPalette, label: &str, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 27.0), Sense::click());
    let (hov, _) = animate_button(ui, &resp);
    let painter = ui.painter();
    if hov > 0.01 || selected {
        let base = if selected { p.accent_soft } else { Color32::TRANSPARENT };
        painter.rect_filled(
            rect,
            CornerRadius::same(8),
            lerp_color(base, p.hover_bg, hov * if selected { 0.35 } else { 1.0 }),
        );
    }
    let fg = if selected { p.accent } else { p.text_primary };
    painter.text(
        Pos2::new(rect.left() + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.2),
        fg,
    );
    if selected {
        paint_icon(painter, Pos2::new(rect.right() - 12.0, rect.center().y), 11.0, AppleIcon::Check, p.accent);
    }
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
