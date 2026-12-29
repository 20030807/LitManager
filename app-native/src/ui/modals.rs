use crate::db::Settings;
use crate::lan::LanInfo;
use crate::ui::theme::GlassPalette;
use crate::ui::widgets::{
    animate_button, apple_toggle, centered_row, glass_button, icon_button, lerp_color,
    paint_apple_hover_sheen, paint_click_fx, paint_icon, primary_button, scale_rect_center,
    with_alpha, AppleIcon,
};
use egui::{
    Align, Align2, Color32, Context, CornerRadius, FontId, Frame, Layout, Margin, Order, Pos2,
    Rect, Sense, Shadow, Stroke, StrokeKind, TextureHandle, Vec2,
};

pub struct ModalResult {
    pub close: bool,
    pub toggle_lan: Option<bool>,
    pub change_preferred_ip: Option<String>,
    pub toggle_pin: Option<bool>,
    pub save_pin: Option<String>,
    pub change_theme: Option<String>,
    pub change_storage_mode: Option<String>,
    pub preview_bg_opacity: Option<f32>,
    pub commit_bg_opacity: Option<f32>,
    pub toggle_bg_blur: Option<bool>,
    pub open_data_dir: bool,
    pub copy_url: Option<String>,
}

impl ModalResult {
    fn none() -> Self {
        Self {
            close: false,
            toggle_lan: None,
            change_preferred_ip: None,
            toggle_pin: None,
            save_pin: None,
            change_theme: None,
            change_storage_mode: None,
            preview_bg_opacity: None,
            commit_bg_opacity: None,
            toggle_bg_blur: None,
            open_data_dir: false,
            copy_url: None,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn with_modal_shell(
    ctx: &Context,
    id_salt: &str,
    p: &GlassPalette,
    shell_rect: Rect,
    shell_cr: CornerRadius,
    open_time: f64,
    card_size: Vec2,
    build_content: impl FnOnce(&mut egui::Ui, &mut bool),
) -> bool {
    let mut should_close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let sr = ctx.screen_rect();

    // Smooth macOS spring entrance driven strictly by explicit `open_time`
    // (never replays after idle pauses!).
    let now = ctx.input(|i| i.time);
    let elapsed = (now - open_time).max(0.0);
    let (scale, alpha_t) = if elapsed < 0.28 {
        ctx.request_repaint();
        let t = (elapsed / 0.28) as f32;
        let c1 = 1.25_f32;
        let c3 = c1 + 1.0;
        let back = 1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2);
        let s = 0.96 + 0.04 * back;
        (s, (1.0 - (1.0 - t).powi(3)).clamp(0.0, 1.0))
    } else {
        (1.0, 1.0)
    };

    let card_rect = Rect::from_center_size(shell_rect.center(), card_size * scale);
    let backdrop = with_alpha(
        p.modal_backdrop,
        (p.modal_backdrop.a() as f32 * alpha_t).round() as u8,
    );

    egui::Area::new(egui::Id::new(id_salt))
        .order(Order::Middle)
        .fixed_pos(sr.min)
        .show(ctx, |ui| {
            let bg_resp = ui.allocate_rect(sr, Sense::click());
            ui.painter().rect_filled(shell_rect, shell_cr, backdrop);
            if bg_resp.clicked() {
                if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                    if !card_rect.contains(pos) {
                        should_close = true;
                    }
                }
            }

            let painter = ui.painter().clone();
            let shadow = Shadow {
                offset: [0, 18],
                blur: 42,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(15, 23, 42, if p.is_dark { 145 } else { 42 }),
            };
            painter.add(shadow.as_shape(card_rect, CornerRadius::same(20)));
            painter.rect_filled(card_rect, CornerRadius::same(20), p.glass_strong_bg);
            painter.rect_stroke(
                card_rect,
                CornerRadius::same(20),
                Stroke::new(1.0_f32, p.glass_border),
                StrokeKind::Inside,
            );

            let inner_rect = card_rect.shrink(22.0);
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(inner_rect), |ui| {
                ui.set_min_size(inner_rect.size());
                ui.set_max_size(inner_rect.size());
                build_content(ui, &mut should_close);
            });
        });

    should_close
}

#[allow(clippy::too_many_arguments)]
pub fn show_lan_modal(
    ctx: &Context,
    p: &GlassPalette,
    shell_rect: Rect,
    shell_cr: CornerRadius,
    open_time: f64,
    settings: &Settings,
    lan_info: &LanInfo,
    qr_texture: Option<&TextureHandle>,
    pin_draft: &mut String,
) -> ModalResult {
    let mut res = ModalResult::none();
    let extra_iface = if lan_info.interfaces.len() > 1 { 34.0 } else { 0.0 };
    let extra_pin = if settings.lan_pin_enabled { 44.0 } else { 0.0 };
    let card_h = if !settings.lan_enabled {
        164.0
    } else {
        532.0 + extra_iface + extra_pin
    };

    let closed = with_modal_shell(
        ctx,
        "lan_modal_area",
        p,
        shell_rect,
        shell_cr,
        open_time,
        Vec2::new(432.0, card_h),
        |ui, close_flag| {
            ui.spacing_mut().item_spacing.y = 0.0;
            centered_row(ui, 38.0, |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let (ir, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                ui.painter().rect_filled(ir, CornerRadius::same(11), p.accent_soft);
                paint_icon(ui.painter(), ir.center(), 18.0, AppleIcon::Phone, p.accent);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(egui::RichText::new("安卓手机扫码连接").size(16.5).strong().color(p.text_primary));
                    ui.label(
                        egui::RichText::new("同一 Wi-Fi 下扫码即用 · 实时双向同步")
                            .size(11.5)
                            .color(p.text_tertiary),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(ui, AppleIcon::Close, 30.0, 13.5, p.text_secondary, p.soft_surface, "关闭").clicked() {
                        *close_flag = true;
                    }
                });
            });

            ui.add_space(12.0);
            Frame::NONE
                .fill(p.soft_surface)
                .corner_radius(CornerRadius::same(14))
                .stroke(Stroke::new(1.0_f32, p.glass_border))
                .inner_margin(Margin::symmetric(12, 9))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    centered_row(ui, 24.0, |ui| {
                        ui.label(egui::RichText::new("局域网手机访问").size(13.0).strong().color(p.text_primary));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let mut enabled = settings.lan_enabled;
                            let en_label = if enabled { "已开启" } else { "已关闭" };
                            if ui.checkbox(&mut enabled, en_label).changed() {
                                res.toggle_lan = Some(enabled);
                            }
                        });
                    });
                });

            if settings.lan_enabled {
                ui.add_space(14.0);
                ui.vertical_centered(|ui| {
                    Frame::NONE
                        .fill(Color32::WHITE)
                        .corner_radius(CornerRadius::same(16))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(228, 232, 240)))
                        .inner_margin(Margin::same(10))
                        .show(ui, |ui| {
                            if let Some(tex) = qr_texture {
                                ui.add(egui::Image::new(tex).fit_to_exact_size(Vec2::splat(196.0)));
                            } else {
                                ui.allocate_exact_size(Vec2::splat(196.0), Sense::hover());
                            }
                        });
                });

                ui.add_space(12.0);
                centered_row(ui, 34.0, |ui| {
                    let mut url_copy = lan_info.url.clone();
                    ui.add(
                        egui::TextEdit::singleline(&mut url_copy)
                            .background_color(p.input_bg)
                            .text_color(p.text_primary)
                            .desired_width(ui.available_width() - 94.0)
                            .font(FontId::monospace(12.8)),
                    );
                    if primary_button(ui, "复制地址", None, p, 82.0).clicked() {
                        res.copy_url = Some(lan_info.url.clone());
                    }
                });

                if lan_info.interfaces.len() > 1 {
                    ui.add_space(8.0);
                    centered_row(ui, 26.0, |ui| {
                        ui.label(egui::RichText::new("网卡：").size(12.0).color(p.text_secondary));
                        egui::ComboBox::from_id_salt("lan_iface")
                            .selected_text(&lan_info.active_ip)
                            .width(296.0)
                            .show_ui(ui, |ui| {
                                for iface in &lan_info.interfaces {
                                    let txt = format!("{} — {}", iface.ip, iface.name);
                                    if ui.selectable_label(lan_info.active_ip == iface.ip, txt).clicked() {
                                        res.change_preferred_ip = Some(iface.ip.clone());
                                    }
                                }
                            });
                    });
                }

                ui.add_space(8.0);
                Frame::NONE
                    .fill(p.soft_surface)
                    .corner_radius(CornerRadius::same(14))
                    .stroke(Stroke::new(1.0_f32, p.glass_border))
                    .inner_margin(Margin::symmetric(12, 9))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        centered_row(ui, 24.0, |ui| {
                            let mut pin_on = settings.lan_pin_enabled;
                            if ui.checkbox(&mut pin_on, "启用访问 PIN 密码").changed() {
                                res.toggle_pin = Some(pin_on);
                            }
                        });
                        if settings.lan_pin_enabled {
                            ui.add_space(6.0);
                            centered_row(ui, 34.0, |ui| {
                                ui.add(
                                    egui::TextEdit::singleline(pin_draft)
                                        .background_color(p.input_bg)
                                        .text_color(p.text_primary)
                                        .hint_text("4-8 位数字密码")
                                        .desired_width(ui.available_width() - 88.0),
                                );
                                if glass_button(ui, "保存密码", None, p, None).clicked() {
                                    let clean: String = pin_draft
                                        .chars()
                                        .filter(|c| c.is_ascii_digit())
                                        .take(8)
                                        .collect();
                                    *pin_draft = clean.clone();
                                    res.save_pin = Some(clean);
                                }
                            });
                        }
                    });

                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("• 安卓 Chrome / Edge 扫码打开后，点菜单「添加到主屏幕」即可全屏使用。\n• 若手机无法访问，请在 Windows 防火墙放行「专用网络」或切换上面的网卡。")
                        .size(11.2)
                        .color(p.text_tertiary),
                );
            }
        },
    );

    if closed {
        res.close = true;
    }
    res
}

#[allow(clippy::too_many_arguments)]
pub fn show_settings_modal(
    ctx: &Context,
    p: &GlassPalette,
    shell_rect: Rect,
    shell_cr: CornerRadius,
    open_time: f64,
    settings: &Settings,
    data_dir: &str,
) -> ModalResult {
    let mut res = ModalResult::none();

    let closed = with_modal_shell(
        ctx,
        "settings_modal_area",
        p,
        shell_rect,
        shell_cr,
        open_time,
        Vec2::new(492.0, 620.0),
        |ui, close_flag| {
            ui.spacing_mut().item_spacing.y = 0.0;
            centered_row(ui, 38.0, |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let (ir, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                ui.painter().rect_filled(ir, CornerRadius::same(11), p.accent_soft);
                paint_icon(ui.painter(), ir.center(), 17.5, AppleIcon::Settings, p.accent);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(egui::RichText::new("偏好设置与外观").size(16.5).strong().color(p.text_primary));
                    ui.label(
                        egui::RichText::new("Apple Style 原生质感 · 可随时切换深浅主题")
                            .size(11.2)
                            .color(p.text_tertiary),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(ui, AppleIcon::Close, 30.0, 13.5, p.text_secondary, p.soft_surface, "关闭").clicked() {
                        *close_flag = true;
                    }
                });
            });

            ui.add_space(14.0);
            ui.label(egui::RichText::new("外观主题").size(12.0).strong().color(p.text_secondary));
            ui.add_space(8.0);

            // Featured full-width card: Apple 浅色原生 (Default!)
            let full_w = ui.available_width();
            {
                let active = settings.theme == "apple-light";
                let (r, resp) = ui.allocate_exact_size(Vec2::new(full_w, 64.0), Sense::click());
                let (hov, prs) = animate_button(ui, &resp);
                let dr = scale_rect_center(r, 1.0 - prs * 0.03);
                let painter = ui.painter();
                let cr = CornerRadius::same(14);
                painter.rect_filled(dr, cr, lerp_color(p.soft_surface, p.hover_bg, hov));
                paint_apple_hover_sheen(painter, dr, cr, hov, p.is_dark);
                let _ = paint_click_fx(ui, painter, dr, cr, &resp, p.accent);
                painter.rect_stroke(
                    dr,
                    cr,
                    Stroke::new(if active { 2.0_f32 } else { 1.0_f32 }, if active { p.accent } else { p.glass_border }),
                    StrokeKind::Inside,
                );
                let sw = Rect::from_min_size(dr.min + Vec2::new(10.0, 10.0), Vec2::new(128.0, 44.0));
                painter.rect_filled(sw, CornerRadius::same(9), Color32::WHITE);
                painter.rect_stroke(sw, CornerRadius::same(9), Stroke::new(1.0_f32, Color32::from_rgb(222, 228, 238)), StrokeKind::Inside);
                painter.rect_filled(
                    Rect::from_min_size(sw.min, Vec2::new(40.0, sw.height())),
                    CornerRadius { nw: 9, sw: 9, ne: 0, se: 0 },
                    Color32::from_rgb(245, 245, 247),
                );
                painter.rect_filled(
                    Rect::from_min_size(sw.min + Vec2::new(48.0, 12.0), Vec2::new(68.0, 14.0)),
                    CornerRadius::same(4),
                    Color32::from_rgb(232, 237, 247),
                );
                painter.rect_filled(
                    Rect::from_min_size(sw.min + Vec2::new(48.0, 12.0), Vec2::new(3.0, 14.0)),
                    CornerRadius::same(2),
                    Color32::from_rgb(52, 120, 246),
                );
                painter.rect_filled(
                    Rect::from_min_size(sw.min + Vec2::new(48.0, 32.0), Vec2::new(34.0, 6.0)),
                    CornerRadius::same(3),
                    Color32::from_rgb(52, 199, 89),
                );

                painter.text(Pos2::new(sw.right() + 14.0, dr.center().y - 10.0), Align2::LEFT_CENTER, "Apple 浅色原生（推荐默认）", FontId::proportional(13.5), p.text_primary);
                painter.text(Pos2::new(sw.right() + 14.0, dr.center().y + 10.0), Align2::LEFT_CENTER, "苹果蓝 #007AFF · 柔和白 · 封面缩略图列表", FontId::proportional(11.2), p.text_tertiary);
                if active {
                    let bc = Pos2::new(dr.right() - 22.0, dr.center().y);
                    painter.circle_filled(bc, 9.0, p.accent);
                    paint_icon(painter, bc, 10.5, AppleIcon::Check, Color32::WHITE);
                }
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    res.change_theme = Some("apple-light".to_string());
                }
            }
            ui.add_space(9.0);

            let themes: &[(&str, &str, &str, Color32, Color32)] = &[
                ("ice-sky", "晴空冰蓝", "淡蓝通透浅色", Color32::from_rgb(176, 212, 254), Color32::from_rgb(232, 241, 253)),
                ("warm-mist", "暖霜晨雾", "柔和护眼米白", Color32::from_rgb(252, 222, 194), Color32::from_rgb(246, 238, 228)),
                ("neon-sunset", "暮紫暖橙", "深紫霓虹液态玻璃", Color32::from_rgb(42, 28, 78), Color32::from_rgb(232, 118, 68)),
                ("aurora-night", "极光深夜", "深邃蓝黑夜间", Color32::from_rgb(18, 28, 56), Color32::from_rgb(54, 96, 178)),
            ];

            let card_w = (ui.available_width() - 10.0) * 0.5;
            for row in 0..2 {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    for col in 0..2 {
                        let (id, name, desc, c1, c2) = themes[row * 2 + col];
                        let active = settings.theme == id;
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(card_w, 72.0), Sense::click());
                        let (hov, prs) = animate_button(ui, &resp);
                        let dr = scale_rect_center(r, 1.0 - prs * 0.03);
                        let painter = ui.painter();
                        let cr = CornerRadius::same(14);
                        painter.rect_filled(dr, cr, lerp_color(p.soft_surface, p.hover_bg, hov));
                        paint_apple_hover_sheen(painter, dr, cr, hov, p.is_dark);
                        let _ = paint_click_fx(ui, painter, dr, cr, &resp, p.accent);
                        painter.rect_stroke(
                            dr,
                            cr,
                            Stroke::new(if active { 2.0_f32 } else { 1.0_f32 }, if active { p.accent } else { p.glass_border }),
                            StrokeKind::Inside,
                        );
                        let sw = Rect::from_min_size(dr.min + Vec2::new(10.0, 10.0), Vec2::new(card_w - 20.0, 24.0));
                        let sw_l = Rect::from_min_max(sw.min, Pos2::new(sw.center().x + 4.0, sw.max.y));
                        painter.rect_filled(sw, CornerRadius::same(7), c2);
                        painter.rect_filled(sw_l, CornerRadius::same(7), c1);

                        if active {
                            let badge_c = Pos2::new(sw.right() - 11.0, sw.center().y);
                            painter.circle_filled(badge_c, 7.5, p.accent);
                            paint_icon(painter, badge_c, 9.0, AppleIcon::Check, Color32::WHITE);
                        }
                        painter.text(dr.min + Vec2::new(12.0, 46.0), Align2::LEFT_CENTER, name, FontId::proportional(13.0), p.text_primary);
                        painter.text(dr.min + Vec2::new(12.0, 60.5), Align2::LEFT_CENTER, desc, FontId::proportional(10.8), p.text_tertiary);
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if resp.clicked() {
                            res.change_theme = Some(id.to_string());
                        }
                    }
                });
                if row == 0 {
                    ui.add_space(9.0);
                }
            }

            ui.add_space(12.0);
            // Apple Background Opacity Slider Card (real-time preview + SQLite persistence)
            let cur_op = settings.bg_opacity.clamp(0.55, 1.0);
            let pct_int = (cur_op * 100.0).round() as i32;
            Frame::NONE
                .fill(p.soft_surface)
                .corner_radius(CornerRadius::same(14))
                .stroke(Stroke::new(1.0_f32, p.glass_border))
                .inner_margin(Margin::symmetric(14, 9))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.set_width(ui.available_width());
                    centered_row(ui, 20.0, |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.label(egui::RichText::new("窗口背景透明度").size(12.0).strong().color(p.text_primary));
                        ui.label(
                            egui::RichText::new(format!("{}%", pct_int))
                                .size(12.0)
                                .strong()
                                .color(p.accent),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if cur_op < 0.995 {
                                let reset_r = ui.add(
                                    egui::Label::new(
                                        egui::RichText::new("恢复 100%").size(11.0).color(p.text_secondary),
                                    )
                                    .sense(Sense::click()),
                                );
                                if reset_r.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                if reset_r.clicked() {
                                    res.preview_bg_opacity = Some(1.0);
                                    res.commit_bg_opacity = Some(1.0);
                                }
                            }
                        });
                    });
                    ui.add_space(4.0);
                    let slider_w = ui.available_width();
                    let (sl_rect, sl_resp) = ui.allocate_exact_size(Vec2::new(slider_w, 20.0), Sense::click_and_drag());
                    let pad_x = 8.0;
                    let track_left = sl_rect.left() + pad_x;
                    let track_right = sl_rect.right() - pad_x;
                    let track_w = (track_right - track_left).max(40.0);
                    let track_rect = Rect::from_min_max(
                        Pos2::new(track_left, sl_rect.center().y - 2.5),
                        Pos2::new(track_right, sl_rect.center().y + 2.5),
                    );
                    let frac = ((cur_op - 0.55) / 0.45).clamp(0.0, 1.0);
                    let thumb_x = track_left + track_w * frac;

                    let tp = ui.painter();
                    tp.rect_filled(
                        track_rect,
                        CornerRadius::same(3),
                        if p.is_dark { p.pill_bg } else { Color32::from_rgb(222, 226, 234) },
                    );
                    let fill_rect = Rect::from_min_max(track_rect.min, Pos2::new(thumb_x.max(track_left + 3.0), track_rect.max.y));
                    tp.rect_filled(fill_rect, CornerRadius::same(3), p.accent);

                    let thumb_c = Pos2::new(thumb_x, sl_rect.center().y);
                    let thumb_r = if sl_resp.dragged() { 8.5 } else if sl_resp.hovered() { 8.2 } else { 7.5 };
                    let sh = Shadow {
                        offset: [0, 1],
                        blur: 5,
                        spread: 0,
                        color: Color32::from_rgba_unmultiplied(15, 23, 42, if p.is_dark { 90 } else { 36 }),
                    };
                    tp.add(sh.as_shape(Rect::from_center_size(thumb_c, Vec2::splat(thumb_r * 2.0)), CornerRadius::same(10)));
                    tp.circle_filled(thumb_c, thumb_r, Color32::WHITE);
                    tp.circle_stroke(thumb_c, thumb_r, Stroke::new(1.0_f32, with_alpha(p.accent, 90)));

                    if sl_resp.hovered() || sl_resp.dragged() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if sl_resp.dragged() || sl_resp.clicked() {
                        if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                            let f = ((pos.x - track_left) / track_w).clamp(0.0, 1.0);
                            let val = (0.55 + f * 0.45).clamp(0.55, 1.0);
                            res.preview_bg_opacity = Some(val);
                            if sl_resp.clicked() {
                                res.commit_bg_opacity = Some(val);
                            }
                        }
                    }
                    if sl_resp.drag_stopped() {
                        res.commit_bg_opacity = Some(cur_op);
                    }
                    ui.add_space(7.0);
                    let div_y = ui.cursor().top();
                    let div_r = ui.available_rect_before_wrap();
                    ui.painter().line_segment(
                        [Pos2::new(div_r.left(), div_y), Pos2::new(div_r.right(), div_y)],
                        Stroke::new(1.0_f32, p.divider),
                    );
                    ui.add_space(7.0);
                    centered_row(ui, 24.0, |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.label(egui::RichText::new("背景高斯模糊").size(12.0).strong().color(p.text_primary));
                        let hint = if settings.bg_blur || cur_op < 0.995 {
                            "半透明时启用毛玻璃磨砂"
                        } else {
                            "开启后自动启用磨砂效果"
                        };
                        ui.label(egui::RichText::new(hint).size(10.8).color(p.text_tertiary));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if apple_toggle(ui, "settings_bg_blur_tgl", settings.bg_blur, p).clicked() {
                                res.toggle_bg_blur = Some(!settings.bg_blur);
                            }
                        });
                    });
                });

            ui.add_space(12.0);
            ui.label(egui::RichText::new("文件存储方式").size(12.0).strong().color(p.text_secondary));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let modes = [
                    ("managed", "托管复制（推荐）", "原文件移动/删除也不失效"),
                    ("linked", "仅关联原路径", "不占双份空间，移动会失效"),
                ];
                for (id, title, desc) in modes {
                    let active = settings.storage_mode == id;
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(card_w, 56.0), Sense::click());
                    let (hov, prs) = animate_button(ui, &resp);
                    let dr = scale_rect_center(r, 1.0 - prs * 0.03);
                    let painter = ui.painter();
                    let cr = CornerRadius::same(14);
                    painter.rect_filled(dr, cr, lerp_color(p.soft_surface, p.hover_bg, hov));
                    paint_apple_hover_sheen(painter, dr, cr, hov, p.is_dark);
                    let _ = paint_click_fx(ui, painter, dr, cr, &resp, p.accent);
                    painter.rect_stroke(
                        dr,
                        cr,
                        Stroke::new(if active { 2.0_f32 } else { 1.0_f32 }, if active { p.accent } else { p.glass_border }),
                        StrokeKind::Inside,
                    );
                    if active {
                        let bc = Pos2::new(dr.right() - 18.0, dr.min.y + 20.0);
                        painter.circle_filled(bc, 7.5, p.accent);
                        paint_icon(painter, bc, 9.0, AppleIcon::Check, Color32::WHITE);
                    }
                    painter.text(dr.min + Vec2::new(12.0, 20.0), Align2::LEFT_CENTER, title, FontId::proportional(13.0), p.text_primary);
                    painter.text(dr.min + Vec2::new(12.0, 38.5), Align2::LEFT_CENTER, desc, FontId::proportional(11.0), p.text_tertiary);
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        res.change_storage_mode = Some(id.to_string());
                    }
                }
            });

            ui.add_space(12.0);
            Frame::NONE
                .fill(p.soft_surface)
                .corner_radius(CornerRadius::same(14))
                .stroke(Stroke::new(1.0_f32, p.glass_border))
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    centered_row(ui, 38.0, |ui| {
                        let path_max_w = (ui.available_width() - 112.0).max(120.0);
                        ui.vertical(|ui| {
                            ui.set_max_width(path_max_w);
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(egui::RichText::new("本地数据与备份目录").size(12.2).strong().color(p.text_primary));
                            ui.add(
                                egui::Label::new(egui::RichText::new(data_dir).size(11.2).color(p.text_tertiary))
                                    .truncate(),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if glass_button(ui, "打开目录", Some(AppleIcon::Folder), p, None).clicked() {
                                res.open_data_dir = true;
                            }
                        });
                    });
                });
        },
    );

    if closed {
        res.close = true;
    }
    res
}

#[allow(clippy::too_many_arguments)]
pub fn show_delete_modal(
    ctx: &Context,
    p: &GlassPalette,
    shell_rect: Rect,
    shell_cr: CornerRadius,
    open_time: f64,
    title: &str,
    is_managed: bool,
) -> (bool, bool) {
    let mut confirm = false;
    let mut cancel = false;

    let closed = with_modal_shell(
        ctx,
        "delete_modal_area",
        p,
        shell_rect,
        shell_cr,
        open_time,
        Vec2::new(380.0, 196.0),
        |ui, close_flag| {
            centered_row(ui, 34.0, |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let (ir, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                ui.painter().rect_filled(ir, CornerRadius::same(10), p.danger_soft);
                paint_icon(ui.painter(), ir.center(), 17.0, AppleIcon::Trash, p.danger);
                ui.label(egui::RichText::new("确认删除这篇文献？").size(15.5).strong().color(p.text_primary));
            });
            ui.add_space(10.0);
            ui.add(egui::Label::new(egui::RichText::new(title).size(13.0).color(p.text_primary)).truncate());
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(if is_managed {
                    "软件库内的复制副本及所有附件将一并清理。"
                } else {
                    "仅移除记录，不会删除你电脑上的原文件。"
                })
                .size(11.8)
                .color(p.text_tertiary),
            );
            ui.add_space(20.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if glass_button(ui, "确认删除", Some(AppleIcon::Trash), p, Some((p.danger, p.danger_soft))).clicked() {
                    confirm = true;
                }
                if glass_button(ui, "取消", None, p, None).clicked() {
                    cancel = true;
                    *close_flag = true;
                }
            });
        },
    );

    (confirm, cancel || closed)
}

#[allow(clippy::too_many_arguments)]
pub fn show_batch_delete_modal(
    ctx: &Context,
    p: &GlassPalette,
    shell_rect: Rect,
    shell_cr: CornerRadius,
    open_time: f64,
    count: usize,
    managed_count: usize,
) -> (bool, bool) {
    let mut confirm = false;
    let mut cancel = false;

    let subtitle = if managed_count == count {
        "软件库内的复制副本及所有附件将一并清理。".to_string()
    } else if managed_count == 0 {
        "仅移除列表记录，不会删除你电脑上的原文件。".to_string()
    } else {
        format!("其中 {} 篇托管副本及附件将被清理，其余仅移除记录。", managed_count)
    };

    let closed = with_modal_shell(
        ctx,
        "batch_delete_modal_area",
        p,
        shell_rect,
        shell_cr,
        open_time,
        Vec2::new(380.0, 196.0),
        |ui, close_flag| {
            centered_row(ui, 34.0, |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let (ir, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                ui.painter().rect_filled(ir, CornerRadius::same(10), p.danger_soft);
                paint_icon(ui.painter(), ir.center(), 17.0, AppleIcon::Trash, p.danger);
                ui.label(
                    egui::RichText::new(format!("确认删除选中的 {} 篇文献？", count))
                        .size(15.5)
                        .strong()
                        .color(p.text_primary),
                );
            });
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new("此操作不可撤销，请确认要移除所选文献。")
                    .size(13.0)
                    .color(p.text_primary),
            );
            ui.add_space(4.0);
            ui.label(egui::RichText::new(subtitle).size(11.8).color(p.text_tertiary));
            ui.add_space(20.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if glass_button(
                    ui,
                    "确认删除",
                    Some(AppleIcon::Trash),
                    p,
                    Some((p.danger, p.danger_soft)),
                )
                .clicked()
                {
                    confirm = true;
                }
                if glass_button(ui, "取消", None, p, None).clicked() {
                    cancel = true;
                    *close_flag = true;
                }
            });
        },
    );

    (confirm, cancel || closed)
}
