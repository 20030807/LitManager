use crate::db::{Category, Stats};
use crate::ui::theme::GlassPalette;
use crate::ui::widgets::{
    animate_button, centered_row, icon_button, lerp_color, paint_apple_hover_sheen,
    paint_click_fx, paint_icon, paint_progress_bar, parse_hex_color, scale_rect_center, with_alpha,
    AppleIcon,
};
use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, Pos2, Rect, Sense,
    Shadow, Stroke, Ui, Vec2,
};

pub struct SidebarAction {
    pub select_view: Option<String>,
    pub select_category: Option<Option<String>>,
    pub select_tag: Option<Option<String>>,
    pub create_category: Option<(String, String)>,
    pub rename_category: Option<(String, String)>,
    pub delete_category: Option<String>,
    pub open_lan_modal: bool,
    pub open_settings: bool,
}

impl SidebarAction {
    fn none() -> Self {
        Self {
            select_view: None,
            select_category: None,
            select_tag: None,
            create_category: None,
            rename_category: None,
            delete_category: None,
            open_lan_modal: false,
            open_settings: false,
        }
    }
}

const CAT_COLORS: &[&str] = &[
    "#3478f6", "#f5a623", "#34c759", "#8b5cf6", "#94a3b8", "#ec4899",
];

#[allow(clippy::too_many_arguments)]
pub fn show_sidebar(
    ui: &mut Ui,
    rect: Rect,
    clip_rect: Rect,
    corner_r: u8,
    p: &GlassPalette,
    stats: &Stats,
    categories: &[Category],
    all_tags: &[(String, i64)],
    view: &str,
    selected_cat: Option<&str>,
    selected_tag: Option<&str>,
    adding_cat: &mut bool,
    new_cat_name: &mut String,
    new_cat_color: &mut String,
    renaming_cat_id: &mut Option<String>,
    rename_draft: &mut String,
) -> SidebarAction {
    let mut action = SidebarAction::none();

    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect), |ui| {
        ui.set_clip_rect(clip_rect);
        let painter = ui.painter();
        painter.rect_filled(
            rect,
            CornerRadius { nw: corner_r, sw: corner_r, ne: 0, se: 0 },
            p.sidebar_bg,
        );
        // Subtle vertical divider separating sidebar from pure white main area
        painter.line_segment(
            [Pos2::new(rect.right(), rect.top()), Pos2::new(rect.right(), rect.bottom())],
            Stroke::new(1.0_f32, p.divider),
        );

        let left_x = rect.left() + 14.0;
        let right_x = rect.right() - 14.0;
        let inner_w = (right_x - left_x).max(40.0);

        // Strict 3-zone geometry:
        // 1. Top Zone (vertically aligned with the 58px topbar since window controls live on the right)
        let top_zone = Rect::from_min_max(
            Pos2::new(left_x, rect.top() + 10.0),
            Pos2::new(right_x, rect.top() + 56.0),
        );
        // 3. Bottom Fixed Zone (never clipped at any window height!)
        let bot_h = 166.0;
        let bot_zone = Rect::from_min_max(
            Pos2::new(left_x, rect.bottom() - 14.0 - bot_h),
            Pos2::new(right_x, rect.bottom() - 14.0),
        );
        // 2. Middle Scroll Zone strictly between top and bottom zones
        let mid_top = top_zone.bottom() + 10.0;
        let mid_bot = (bot_zone.top() - 10.0).max(mid_top + 40.0);
        let mid_zone = Rect::from_min_max(Pos2::new(left_x, mid_top), Pos2::new(right_x, mid_bot));

        // Zone 1: Brand Header ("Literature Hub" -> LitManager)
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(top_zone), |ui| {
            ui.set_clip_rect(clip_rect.intersect(top_zone));
            centered_row(ui, 44.0, |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let (br, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                let bp = ui.painter();
                let shadow = Shadow {
                    offset: [0, 3],
                    blur: 10,
                    spread: 0,
                    color: with_alpha(p.accent, 65),
                };
                bp.add(shadow.as_shape(br, CornerRadius::same(10)));
                bp.rect_filled(br, CornerRadius::same(10), p.accent);
                paint_icon(bp, br.center(), 20.0, AppleIcon::BookFilled, Color32::WHITE);

                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(egui::RichText::new("LitManager").size(15.5).strong().color(p.text_primary));
                    ui.label(egui::RichText::new("Read · Organize · Grow").size(10.5).color(p.text_tertiary));
                });
            });
        });

        // Zone 2: Scrollable Navigation & Categories
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(mid_zone), |ui| {
            ui.set_clip_rect(clip_rect.intersect(mid_zone));
            ui.set_min_size(mid_zone.size());
            ui.set_max_size(mid_zone.size());

            egui::ScrollArea::vertical()
                .id_salt("sidebar_scroll")
                .max_height(mid_zone.height())
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let navs = [
                        ("all", "全部文献", stats.total, AppleIcon::Book, None),
                        ("unread", "未读文献", stats.unread, AppleIcon::Clock, None),
                        ("read", "已读文献", stats.read, AppleIcon::CheckCircle, Some(p.success)),
                        ("translation", "含中文翻译", stats.with_translation, AppleIcon::Translate, None),
                        ("attachments", "含附件", stats.with_attachments, AppleIcon::Paperclip, None),
                        ("starred", "星标收藏", stats.starred, AppleIcon::Star, None),
                    ];
                    for (id, label, count, icon, special_col) in navs {
                        let active = view == id && selected_cat.is_none() && selected_tag.is_none();
                        if nav_row(ui, p, Some(icon), None, special_col, label, count, active).clicked() {
                            action.select_category = Some(None);
                            action.select_tag = Some(None);
                            action.select_view = Some(id.to_string());
                        }
                    }

                    ui.add_space(16.0);
                    centered_row(ui, 24.0, |ui| {
                        ui.label(egui::RichText::new("分类与标签").size(11.5).strong().color(p.text_secondary));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon_button(ui, AppleIcon::Plus, 22.0, 12.0, p.text_secondary, p.hover_bg, "新建分类").clicked() {
                                *adding_cat = !*adding_cat;
                            }
                        });
                    });
                    ui.add_space(4.0);

                    if *adding_cat {
                        Frame::NONE
                            .fill(p.main_bg)
                            .corner_radius(CornerRadius::same(12))
                            .stroke(Stroke::new(1.0_f32, p.glass_border))
                            .inner_margin(Margin::same(8))
                            .show(ui, |ui| {
                                ui.add(
                                    egui::TextEdit::singleline(new_cat_name)
                                        .background_color(p.input_bg)
                                        .hint_text("分类名称…")
                                        .desired_width(ui.available_width()),
                                );
                                ui.add_space(6.0);
                                centered_row(ui, 22.0, |ui| {
                                    for c in CAT_COLORS {
                                        let col = parse_hex_color(c);
                                        let (cr, resp) = ui.allocate_exact_size(Vec2::splat(15.0), Sense::click());
                                        ui.painter().circle_filled(cr.center(), 5.5, col);
                                        if *new_cat_color == *c {
                                            ui.painter().circle_stroke(cr.center(), 7.2, Stroke::new(1.5_f32, p.text_primary));
                                        }
                                        if resp.clicked() {
                                            *new_cat_color = (*c).to_string();
                                        }
                                    }
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui.small_button("添加").clicked() {
                                            let trimmed = new_cat_name.trim().to_string();
                                            if !trimmed.is_empty() {
                                                action.create_category = Some((trimmed, new_cat_color.clone()));
                                                new_cat_name.clear();
                                                *adding_cat = false;
                                            }
                                        }
                                    });
                                });
                            });
                        ui.add_space(6.0);
                    }

                    for cat in categories {
                        let is_renaming = renaming_cat_id.as_deref() == Some(cat.id.as_str());
                        if is_renaming {
                            centered_row(ui, 28.0, |ui| {
                                let te = ui.add(
                                    egui::TextEdit::singleline(rename_draft)
                                        .background_color(p.input_bg)
                                        .desired_width(ui.available_width() - 46.0),
                                );
                                if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                    let t = rename_draft.trim().to_string();
                                    if !t.is_empty() {
                                        action.rename_category = Some((cat.id.clone(), t));
                                    }
                                    *renaming_cat_id = None;
                                }
                                if ui.small_button("好").clicked() {
                                    let t = rename_draft.trim().to_string();
                                    if !t.is_empty() {
                                        action.rename_category = Some((cat.id.clone(), t));
                                    }
                                    *renaming_cat_id = None;
                                }
                            });
                        } else {
                            let active = selected_cat == Some(cat.id.as_str());
                            let resp = nav_row(
                                ui,
                                p,
                                None,
                                Some(parse_hex_color(&cat.color)),
                                None,
                                &cat.name,
                                cat.count,
                                active,
                            );
                            if resp.clicked() {
                                action.select_category = Some(if active { None } else { Some(cat.id.clone()) });
                            }
                            resp.context_menu(|ui| {
                                if ui.button("重命名分类").clicked() {
                                    *renaming_cat_id = Some(cat.id.clone());
                                    *rename_draft = cat.name.clone();
                                    ui.close_menu();
                                }
                                if ui.button(egui::RichText::new("删除分类").color(p.danger)).clicked() {
                                    action.delete_category = Some(cat.id.clone());
                                    ui.close_menu();
                                }
                            });
                        }
                    }

                    if !all_tags.is_empty() {
                        ui.add_space(12.0);
                        ui.label(egui::RichText::new("标签").size(11.2).strong().color(p.text_secondary));
                        ui.add_space(5.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                            for (tag, cnt) in all_tags {
                                let active = selected_tag
                                    .map(|s| s.eq_ignore_ascii_case(tag))
                                    .unwrap_or(false);
                                let (fg, bg) = crate::ui::theme::pastel_tag_colors(tag, p.is_dark);
                                let txt = format!("{} {}", tag, cnt);
                                let font = FontId::proportional(11.0);
                                let galley = ui.painter().layout_no_wrap(txt.clone(), font.clone(), fg);
                                let (tr, resp) = ui.allocate_exact_size(
                                    Vec2::new(galley.size().x + 12.0, 20.0),
                                    Sense::click(),
                                );
                                let cr = CornerRadius::same(10);
                                ui.painter().rect_filled(tr, cr, bg);
                                if active || resp.hovered() {
                                    ui.painter().rect_stroke(
                                        tr,
                                        cr,
                                        Stroke::new(
                                            if active { 1.5_f32 } else { 1.0_f32 },
                                            if active { p.accent } else { with_alpha(fg, 120) },
                                        ),
                                        egui::StrokeKind::Inside,
                                    );
                                }
                                ui.painter().text(tr.center(), Align2::CENTER_CENTER, txt, font, fg);
                                if resp.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                if resp.clicked() {
                                    action.select_tag = Some(if active {
                                        None
                                    } else {
                                        Some(tag.clone())
                                    });
                                }
                            }
                        });
                    }
                });
        });

        // Zone 3: Fixed Bottom Reading Progress Card + Footer Links
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(bot_zone), |ui| {
            ui.set_clip_rect(clip_rect.intersect(bot_zone));
            ui.set_min_size(Vec2::new(inner_w, bot_h));
            ui.set_max_size(Vec2::new(inner_w, bot_h));
            ui.spacing_mut().item_spacing.y = 0.0;

            let pct = if stats.total > 0 {
                stats.read as f32 / stats.total as f32
            } else {
                0.0
            };
            let pct_text = if stats.total == 0 {
                "0%".to_string()
            } else {
                let raw = pct * 100.0;
                if (raw - raw.round()).abs() < 0.05 {
                    format!("{:.0}%", raw)
                } else {
                    format!("{:.1}%", raw)
                }
            };

            Frame::NONE
                .fill(if p.is_dark { p.soft_surface } else { Color32::WHITE })
                .corner_radius(CornerRadius::same(14))
                .stroke(Stroke::new(1.0_f32, p.glass_border))
                .shadow(Shadow {
                    offset: [0, 2],
                    blur: 10,
                    spread: 0,
                    color: p.shadow_color,
                })
                .inner_margin(Margin::symmetric(14, 11))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 0.0;
                    centered_row(ui, 18.0, |ui| {
                        ui.label(egui::RichText::new("阅读进度").size(12.0).color(p.text_secondary));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!("{}/{}", stats.read, stats.total))
                                    .size(11.2)
                                    .color(p.text_tertiary),
                            );
                        });
                    });
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(pct_text).size(22.0).strong().color(p.text_primary));
                    ui.add_space(7.0);
                    paint_progress_bar(ui, pct, p);
                });

            ui.add_space(10.0);
            if compact_footer_btn(ui, p, AppleIcon::Phone, "手机扫码连接").clicked() {
                action.open_lan_modal = true;
            }
            ui.add_space(4.0);
            if compact_footer_btn(ui, p, AppleIcon::Settings, "偏好设置与主题").clicked() {
                action.open_settings = true;
            }
        });
    });

    action
}

#[allow(clippy::too_many_arguments)]
fn nav_row(
    ui: &mut Ui,
    p: &GlassPalette,
    icon: Option<AppleIcon>,
    dot_color: Option<Color32>,
    special_icon_color: Option<Color32>,
    label: &str,
    count: i64,
    active: bool,
) -> egui::Response {
    let w = ui.available_width();
    let h = 34.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let (hov, prs) = animate_button(ui, &resp);
    let dr = scale_rect_center(rect, 1.0 - prs * 0.03);
    let cr = CornerRadius::same(10);
    let painter = ui.painter();

    if active {
        painter.rect_filled(dr, cr, p.accent_soft);
        // Thin rounded Apple Blue left indicator bar
        let bar = Rect::from_min_size(
            Pos2::new(dr.left() + 2.0, dr.center().y - 9.0),
            Vec2::new(3.0, 18.0),
        );
        painter.rect_filled(bar, CornerRadius::same(2), p.accent);
    } else if hov > 0.01 {
        let hbg = if p.is_dark { p.hover_bg } else { Color32::from_rgb(236, 239, 245) };
        painter.rect_filled(dr, cr, lerp_color(Color32::TRANSPARENT, hbg, hov));
    }
    paint_apple_hover_sheen(painter, dr, cr, hov, p.is_dark);
    let _ = paint_click_fx(ui, painter, dr, cr, &resp, p.accent);

    let icon_col = if active {
        p.accent
    } else if let Some(sc) = special_icon_color {
        sc
    } else {
        lerp_color(p.text_secondary, p.text_primary, hov)
    };
    let text_col = if active { p.accent } else { p.text_primary };

    let icon_scale = 1.0 + hov * 0.05;
    if let Some(c) = dot_color {
        painter.circle_filled(Pos2::new(dr.left() + 16.0, dr.center().y), 4.2 * icon_scale, c);
    } else if let Some(ic) = icon {
        paint_icon(painter, Pos2::new(dr.left() + 16.0, dr.center().y), 14.5 * icon_scale, ic, icon_col);
    }

    let max_label_w = (w - 66.0).max(40.0);
    let mut display_label = label.to_string();
    let g = painter.layout_no_wrap(display_label.clone(), FontId::proportional(13.0), text_col);
    if g.size().x > max_label_w {
        while display_label.chars().count() > 2 {
            display_label.pop();
            let cand = format!("{}…", display_label);
            if painter.layout_no_wrap(cand.clone(), FontId::proportional(13.0), text_col).size().x <= max_label_w {
                display_label = cand;
                break;
            }
        }
    }
    painter.text(
        Pos2::new(dr.left() + 32.0, dr.center().y),
        Align2::LEFT_CENTER,
        display_label,
        FontId::proportional(13.0),
        text_col,
    );

    let count_txt = count.to_string();
    let count_col = if active {
        p.accent
    } else {
        lerp_color(p.text_tertiary, p.text_primary, hov * 0.65)
    };
    painter.text(
        Pos2::new(dr.right() - 10.0, dr.center().y),
        Align2::RIGHT_CENTER,
        count_txt,
        FontId::proportional(12.2),
        count_col,
    );

    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn compact_footer_btn(ui: &mut Ui, p: &GlassPalette, icon: AppleIcon, label: &str) -> egui::Response {
    let w = ui.available_width();
    let h = 29.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let (hov, prs) = animate_button(ui, &resp);
    let dr = scale_rect_center(rect, 1.0 - prs * 0.03);
    let cr = CornerRadius::same(9);
    let painter = ui.painter();
    if hov > 0.01 {
        let hbg = if p.is_dark { p.hover_bg } else { Color32::from_rgb(236, 239, 245) };
        painter.rect_filled(dr, cr, lerp_color(Color32::TRANSPARENT, hbg, hov));
    }
    paint_apple_hover_sheen(painter, dr, cr, hov, p.is_dark);
    let _ = paint_click_fx(ui, painter, dr, cr, &resp, p.accent);
    let fg = lerp_color(p.text_secondary, p.text_primary, hov);
    paint_icon(painter, Pos2::new(dr.left() + 12.0, dr.center().y), 14.0 * (1.0 + hov * 0.05), icon, fg);
    painter.text(
        Pos2::new(dr.left() + 28.0, dr.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.5),
        fg,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}
