use crate::ui::theme::GlassPalette;
use egui::{
    Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Response, Sense, Shadow, Stroke,
    StrokeKind, Ui, Vec2,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppleIcon {
    Book,
    BookFilled,
    Circle,
    CheckCircle,
    Translate,
    Paperclip,
    Star,
    StarFilled,
    Phone,
    Settings,
    Plus,
    Search,
    ChevronDown,
    ExternalLink,
    Folder,
    Trash,
    Close,
    Check,
    Sidebar,
    MoreDots,
    User,
    Calendar,
    Building,
    Edit,
    Clock,
    Minimize,
    Maximize,
    Restore,
}

pub const ANIM_HOVER: f32 = 0.15;
pub const ANIM_PRESS: f32 = 0.08;
pub const ANIM_CLICK: f64 = 0.22;

#[derive(Debug, Clone, Copy)]
struct ClickFxState {
    start_time: f64,
}

#[derive(Debug, Clone, Copy)]
struct StarAnimState {
    prev_starred: bool,
    start_time: f64,
}

#[derive(Debug, Clone, Copy)]
struct ReadPulseState {
    prev_read: bool,
    start_time: f64,
}

/// Converts to gamma-space premultiplied alpha matching `egui_glow`'s
/// `(GL_ONE, GL_ONE_MINUS_SRC_ALPHA)` blend function, preventing dark or white flashes.
pub fn with_alpha(c: Color32, a: u8) -> Color32 {
    if a == 0 {
        return Color32::TRANSPARENT;
    }
    let [r, g, b, _] = c.to_srgba_unmultiplied();
    if a == 255 {
        return Color32::from_rgb(r, g, b);
    }
    let f = a as f32 / 255.0;
    Color32::from_rgba_premultiplied(
        (r as f32 * f).round() as u8,
        (g as f32 * f).round() as u8,
        (b as f32 * f).round() as u8,
        a,
    )
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let [ar, ag, ab, aa] = a.to_srgba_unmultiplied();
    let [br, bg, bb, ba] = b.to_srgba_unmultiplied();
    if aa == 0 {
        return with_alpha(b, (ba as f32 * t).round() as u8);
    }
    if ba == 0 {
        return with_alpha(a, (aa as f32 * (1.0 - t)).round() as u8);
    }
    let r = ar as f32 + (br as f32 - ar as f32) * t;
    let g = ag as f32 + (bg as f32 - ag as f32) * t;
    let bl = ab as f32 + (bb as f32 - ab as f32) * t;
    let al = (aa as f32 + (ba as f32 - aa as f32) * t).round().clamp(0.0, 255.0) as u8;
    if al == 0 {
        return Color32::TRANSPARENT;
    }
    if al == 255 {
        return Color32::from_rgb(r.round() as u8, g.round() as u8, bl.round() as u8);
    }
    let f = al as f32 / 255.0;
    Color32::from_rgba_premultiplied(
        (r * f).round() as u8,
        (g * f).round() as u8,
        (bl * f).round() as u8,
        al,
    )
}

pub fn scale_rect_center(rect: Rect, scale: f32) -> Rect {
    Rect::from_center_size(rect.center(), rect.size() * scale)
}

/// Subtle restrained macOS rim highlight on hover (zero continuous repaints after 150ms fade).
pub fn paint_apple_hover_sheen(
    painter: &Painter,
    draw_r: Rect,
    cr: CornerRadius,
    hov: f32,
    is_dark: bool,
) {
    if hov <= 0.01 {
        return;
    }
    let max_a = if is_dark { 22.0 } else { 18.0 };
    let a = (max_a * hov).round().clamp(0.0, 24.0) as u8;
    if a > 0 {
        painter.rect_stroke(
            draw_r.shrink(0.5),
            cr,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, a)),
            StrokeKind::Inside,
        );
    }
}

pub fn animate_button(ui: &Ui, resp: &Response) -> (f32, f32) {
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hov"), resp.hovered(), ANIM_HOVER);
    let press_t = ui.ctx().animate_bool_with_time(
        resp.id.with("prs"),
        resp.is_pointer_button_down_on(),
        ANIM_PRESS,
    );
    (hover_t, press_t)
}

/// Apple Micro Ripple (B + C): restrained 220ms ease-out low-opacity inner glow + soft outer rounded halo.
pub fn paint_click_fx(
    ui: &Ui,
    painter: &Painter,
    draw_r: Rect,
    cr: CornerRadius,
    resp: &Response,
    fx_color: Color32,
) -> f32 {
    let ctx = ui.ctx();
    let fx_id = resp.id.with("click_fx");
    let now = ctx.input(|i| i.time);
    let pressed_here = resp.hovered() && ctx.input(|i| i.pointer.primary_pressed());

    let mut state = ctx.data(|d| d.get_temp::<ClickFxState>(fx_id));
    if pressed_here || resp.clicked() {
        let should_trigger = if pressed_here {
            true
        } else {
            state.map(|s| now - s.start_time > 0.16).unwrap_or(true)
        };
        if should_trigger {
            let ns = ClickFxState { start_time: now };
            ctx.data_mut(|d| d.insert_temp(fx_id, ns));
            state = Some(ns);
        }
    }

    let Some(fx) = state else {
        return 0.0;
    };

    let elapsed = now - fx.start_time;
    if elapsed < 0.0 || elapsed >= ANIM_CLICK {
        ctx.data_mut(|d| d.remove::<ClickFxState>(fx_id));
        return 0.0;
    }

    ctx.request_repaint();
    let t = (elapsed / ANIM_CLICK).clamp(0.0, 1.0) as f32;
    let ease = 1.0 - (1.0 - t).powi(3);
    let fade = (1.0 - t).powf(1.3);
    let bright = (fx_color.r() as u16 + fx_color.g() as u16 + fx_color.b() as u16) > 520;

    // Subtle low-opacity inner glow wash (never obscures text)
    let inner_a = ((if bright { 10.0 } else { 18.0 }) * fade)
        .round()
        .clamp(0.0, 22.0) as u8;
    if inner_a > 0 {
        painter.rect_filled(draw_r, cr, with_alpha(fx_color, inner_a));
    }

    // Soft outer rounded halo ring (0 -> 3.5px)
    let halo_a = (62.0 * fade).round().clamp(0.0, 68.0) as u8;
    if halo_a > 0 {
        painter.rect_stroke(
            draw_r.expand(ease * 3.5),
            cr,
            Stroke::new(1.8 * (1.0 - t), with_alpha(fx_color, halo_a)),
            StrokeKind::Outside,
        );
    }

    (t * std::f32::consts::PI).sin() * 0.25
}

/// Pure vector Apple SF Symbols-style fine-line icon renderer (zero tofu □ glyphs).
pub fn paint_icon(painter: &Painter, c: Pos2, size: f32, icon: AppleIcon, color: Color32) {
    let r = size * 0.44;
    let sw = (size * 0.10).max(1.25_f32);
    let st = Stroke::new(sw, color);

    match icon {
        AppleIcon::Book => {
            let rect = Rect::from_center_size(c, Vec2::new(size * 0.74, size * 0.80));
            painter.rect_stroke(rect, CornerRadius::same(2), st, StrokeKind::Middle);
            painter.line_segment(
                [Pos2::new(c.x, rect.top() + sw * 0.4), Pos2::new(c.x, rect.bottom() - sw * 0.4)],
                Stroke::new(sw * 0.85, color),
            );
        }
        AppleIcon::BookFilled => {
            // Cute Apple Books-style open book glyph inside blue brand badge
            let lw = size * 0.36;
            let lh = size * 0.48;
            let left = vec![
                Pos2::new(c.x - 1.2, c.y - lh * 0.42),
                Pos2::new(c.x - lw, c.y - lh * 0.56),
                Pos2::new(c.x - lw, c.y + lh * 0.40),
                Pos2::new(c.x - 1.2, c.y + lh * 0.54),
            ];
            let right = vec![
                Pos2::new(c.x + 1.2, c.y - lh * 0.42),
                Pos2::new(c.x + lw, c.y - lh * 0.56),
                Pos2::new(c.x + lw, c.y + lh * 0.40),
                Pos2::new(c.x + 1.2, c.y + lh * 0.54),
            ];
            painter.add(egui::Shape::convex_polygon(left, color, Stroke::NONE));
            painter.add(egui::Shape::convex_polygon(right, color, Stroke::NONE));
        }
        AppleIcon::Circle => {
            painter.circle_stroke(c, r * 0.88, st);
        }
        AppleIcon::CheckCircle => {
            painter.circle_stroke(c, r * 0.90, st);
            painter.line_segment(
                [Pos2::new(c.x - r * 0.36, c.y + r * 0.04), Pos2::new(c.x - r * 0.08, c.y + r * 0.32)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x - r * 0.08, c.y + r * 0.32), Pos2::new(c.x + r * 0.42, c.y - r * 0.28)],
                st,
            );
        }
        AppleIcon::Translate => {
            painter.text(
                Pos2::new(c.x, c.y - size * 0.04),
                Align2::CENTER_CENTER,
                "译",
                FontId::proportional(size * 0.88),
                color,
            );
        }
        AppleIcon::Paperclip => {
            let rect = Rect::from_center_size(c, Vec2::new(size * 0.44, size * 0.78));
            painter.rect_stroke(rect, CornerRadius::same((size * 0.22) as u8), st, StrokeKind::Middle);
            let inner = Rect::from_center_size(
                Pos2::new(c.x, c.y + size * 0.06),
                Vec2::new(size * 0.20, size * 0.44),
            );
            painter.rect_stroke(
                inner,
                CornerRadius::same((size * 0.10) as u8),
                Stroke::new(sw * 0.85, color),
                StrokeKind::Middle,
            );
        }
        AppleIcon::Star | AppleIcon::StarFilled => {
            let mut pts = Vec::with_capacity(10);
            for i in 0..10 {
                let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                let rad = if i % 2 == 0 { r * 1.02 } else { r * 0.44 };
                pts.push(Pos2::new(c.x + rad * angle.cos(), c.y + rad * angle.sin()));
            }
            if icon == AppleIcon::StarFilled {
                painter.add(egui::Shape::convex_polygon(pts.clone(), color, Stroke::NONE));
            }
            pts.push(pts[0]);
            painter.add(egui::Shape::line(pts, Stroke::new(sw * 0.9, color)));
        }
        AppleIcon::Phone => {
            let rect = Rect::from_center_size(c, Vec2::new(size * 0.56, size * 0.86));
            painter.rect_stroke(rect, CornerRadius::same(3), st, StrokeKind::Middle);
            painter.line_segment(
                [
                    Pos2::new(c.x - size * 0.10, rect.bottom() - size * 0.12),
                    Pos2::new(c.x + size * 0.10, rect.bottom() - size * 0.12),
                ],
                Stroke::new(sw, color),
            );
        }
        AppleIcon::Settings => {
            painter.circle_stroke(c, r * 0.56, st);
            painter.circle_stroke(c, r * 0.22, Stroke::new(sw * 0.85, color));
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let p1 = Pos2::new(c.x + r * 0.62 * a.cos(), c.y + r * 0.62 * a.sin());
                let p2 = Pos2::new(c.x + r * 0.96 * a.cos(), c.y + r * 0.96 * a.sin());
                painter.line_segment([p1, p2], Stroke::new(sw * 1.1, color));
            }
        }
        AppleIcon::Plus => {
            let d = r * 0.78;
            painter.line_segment([Pos2::new(c.x - d, c.y), Pos2::new(c.x + d, c.y)], st);
            painter.line_segment([Pos2::new(c.x, c.y - d), Pos2::new(c.x, c.y + d)], st);
        }
        AppleIcon::Search => {
            let lens_c = Pos2::new(c.x - r * 0.16, c.y - r * 0.16);
            painter.circle_stroke(lens_c, r * 0.58, st);
            painter.line_segment(
                [
                    Pos2::new(lens_c.x + r * 0.42, lens_c.y + r * 0.42),
                    Pos2::new(c.x + r * 0.84, c.y + r * 0.84),
                ],
                Stroke::new(sw * 1.1, color),
            );
        }
        AppleIcon::ChevronDown => {
            painter.line_segment(
                [Pos2::new(c.x - r * 0.54, c.y - r * 0.22), Pos2::new(c.x, c.y + r * 0.30)],
                Stroke::new((size * 0.12).max(1.3_f32), color),
            );
            painter.line_segment(
                [Pos2::new(c.x, c.y + r * 0.30), Pos2::new(c.x + r * 0.54, c.y - r * 0.22)],
                Stroke::new((size * 0.12).max(1.3_f32), color),
            );
        }
        AppleIcon::ExternalLink => {
            let box_r = Rect::from_min_max(
                Pos2::new(c.x - r * 0.76, c.y - r * 0.42),
                Pos2::new(c.x + r * 0.38, c.y + r * 0.78),
            );
            painter.line_segment([box_r.left_top(), box_r.left_bottom()], st);
            painter.line_segment([box_r.left_bottom(), box_r.right_bottom()], st);
            painter.line_segment([box_r.left_top(), Pos2::new(c.x - r * 0.14, box_r.top())], st);
            painter.line_segment([box_r.right_bottom(), Pos2::new(box_r.right(), c.y + r * 0.22)], st);
            let tip = Pos2::new(c.x + r * 0.80, c.y - r * 0.78);
            painter.line_segment([Pos2::new(c.x - r * 0.08, c.y + r * 0.10), tip], st);
            painter.line_segment([Pos2::new(tip.x - r * 0.50, tip.y), tip], st);
            painter.line_segment([Pos2::new(tip.x, tip.y + r * 0.50), tip], st);
        }
        AppleIcon::Folder => {
            let top = c.y - r * 0.58;
            let bot = c.y + r * 0.66;
            let left = c.x - r * 0.84;
            let right = c.x + r * 0.84;
            let pts = vec![
                Pos2::new(left, bot),
                Pos2::new(left, top),
                Pos2::new(c.x - r * 0.18, top),
                Pos2::new(c.x, top + r * 0.24),
                Pos2::new(right, top + r * 0.24),
                Pos2::new(right, bot),
                Pos2::new(left, bot),
            ];
            painter.add(egui::Shape::line(pts, st));
        }
        AppleIcon::Trash => {
            let top = c.y - r * 0.50;
            let bot = c.y + r * 0.78;
            painter.line_segment([Pos2::new(c.x - r * 0.76, top), Pos2::new(c.x + r * 0.76, top)], st);
            painter.line_segment(
                [Pos2::new(c.x - r * 0.30, top - r * 0.24), Pos2::new(c.x + r * 0.30, top - r * 0.24)],
                st,
            );
            let body = Rect::from_min_max(Pos2::new(c.x - r * 0.54, top), Pos2::new(c.x + r * 0.54, bot));
            painter.rect_stroke(body, CornerRadius::same(2), st, StrokeKind::Middle);
            painter.line_segment(
                [Pos2::new(c.x - r * 0.18, top + r * 0.26), Pos2::new(c.x - r * 0.18, bot - r * 0.22)],
                Stroke::new(sw * 0.8, color),
            );
            painter.line_segment(
                [Pos2::new(c.x + r * 0.18, top + r * 0.26), Pos2::new(c.x + r * 0.18, bot - r * 0.22)],
                Stroke::new(sw * 0.8, color),
            );
        }
        AppleIcon::Close => {
            let d = r * 0.64;
            painter.line_segment([Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)], st);
            painter.line_segment([Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)], st);
        }
        AppleIcon::Check => {
            painter.line_segment(
                [Pos2::new(c.x - r * 0.62, c.y + r * 0.04), Pos2::new(c.x - r * 0.16, c.y + r * 0.52)],
                Stroke::new(sw * 1.2, color),
            );
            painter.line_segment(
                [Pos2::new(c.x - r * 0.16, c.y + r * 0.52), Pos2::new(c.x + r * 0.68, c.y - r * 0.46)],
                Stroke::new(sw * 1.2, color),
            );
        }
        AppleIcon::Sidebar => {
            let rect = Rect::from_center_size(c, Vec2::new(size * 0.90, size * 0.72));
            painter.rect_stroke(rect, CornerRadius::same(3), st, StrokeKind::Middle);
            let div_x = rect.left() + rect.width() * 0.34;
            painter.line_segment(
                [Pos2::new(div_x, rect.top() + sw * 0.4), Pos2::new(div_x, rect.bottom() - sw * 0.4)],
                st,
            );
            let lx1 = rect.left() + rect.width() * 0.12;
            let lx2 = div_x - rect.width() * 0.09;
            painter.line_segment(
                [Pos2::new(lx1, rect.top() + rect.height() * 0.36), Pos2::new(lx2, rect.top() + rect.height() * 0.36)],
                Stroke::new(sw * 0.85, color),
            );
            painter.line_segment(
                [Pos2::new(lx1, rect.top() + rect.height() * 0.60), Pos2::new(lx2, rect.top() + rect.height() * 0.60)],
                Stroke::new(sw * 0.85, color),
            );
        }
        AppleIcon::MoreDots => {
            let dr = (size * 0.085).max(1.25);
            let gap = size * 0.28;
            painter.circle_filled(Pos2::new(c.x - gap, c.y), dr, color);
            painter.circle_filled(c, dr, color);
            painter.circle_filled(Pos2::new(c.x + gap, c.y), dr, color);
        }
        AppleIcon::User => {
            painter.circle_stroke(Pos2::new(c.x, c.y - r * 0.34), r * 0.34, st);
            let mut pts = Vec::with_capacity(12);
            for i in 0..=10 {
                let a = std::f32::consts::PI + (i as f32 / 10.0) * std::f32::consts::PI;
                pts.push(Pos2::new(c.x + r * 0.68 * a.cos(), c.y + r * 0.78 + r * 0.48 * a.sin()));
            }
            painter.add(egui::Shape::line(pts, st));
        }
        AppleIcon::Calendar => {
            let rect = Rect::from_center_size(c, Vec2::new(size * 0.76, size * 0.74));
            painter.rect_stroke(rect, CornerRadius::same(2), st, StrokeKind::Middle);
            painter.line_segment(
                [Pos2::new(rect.left(), rect.top() + size * 0.22), Pos2::new(rect.right(), rect.top() + size * 0.22)],
                st,
            );
            painter.line_segment(
                [Pos2::new(rect.left() + size * 0.20, rect.top() - size * 0.08), Pos2::new(rect.left() + size * 0.20, rect.top() + size * 0.08)],
                st,
            );
            painter.line_segment(
                [Pos2::new(rect.right() - size * 0.20, rect.top() - size * 0.08), Pos2::new(rect.right() - size * 0.20, rect.top() + size * 0.08)],
                st,
            );
        }
        AppleIcon::Building => {
            let rect = Rect::from_center_size(c, Vec2::new(size * 0.74, size * 0.70));
            painter.line_segment([rect.left_bottom(), rect.right_bottom()], st);
            painter.line_segment([Pos2::new(rect.left(), rect.top() + size * 0.14), rect.center_top()], st);
            painter.line_segment([rect.center_top(), Pos2::new(rect.right(), rect.top() + size * 0.14)], st);
            for frac in [0.22_f32, 0.50_f32, 0.78_f32] {
                let x = rect.left() + rect.width() * frac;
                painter.line_segment([Pos2::new(x, rect.top() + size * 0.22), Pos2::new(x, rect.bottom() - size * 0.04)], st);
            }
        }
        AppleIcon::Edit => {
            let p1 = Pos2::new(c.x - r * 0.68, c.y + r * 0.68);
            let p2 = Pos2::new(c.x + r * 0.58, c.y - r * 0.58);
            painter.line_segment([p1, p2], Stroke::new(sw * 1.4, color));
            painter.line_segment([p1, Pos2::new(p1.x + r * 0.34, p1.y - r * 0.06)], st);
            painter.line_segment([p1, Pos2::new(p1.x + r * 0.06, p1.y - r * 0.34)], st);
        }
        AppleIcon::Clock => {
            painter.circle_stroke(c, r * 0.88, st);
            painter.line_segment([c, Pos2::new(c.x, c.y - r * 0.48)], st);
            painter.line_segment([c, Pos2::new(c.x + r * 0.38, c.y + r * 0.18)], st);
        }
        AppleIcon::Minimize => {
            let d = r * 0.72;
            painter.line_segment([Pos2::new(c.x - d, c.y), Pos2::new(c.x + d, c.y)], st);
        }
        AppleIcon::Maximize => {
            let sq = Rect::from_center_size(c, Vec2::splat(size * 0.66));
            painter.rect_stroke(sq, CornerRadius::same(2), st, StrokeKind::Middle);
        }
        AppleIcon::Restore => {
            let front = Rect::from_min_size(
                Pos2::new(c.x - size * 0.34, c.y - size * 0.16),
                Vec2::splat(size * 0.50),
            );
            let back = Rect::from_min_size(
                Pos2::new(c.x - size * 0.16, c.y - size * 0.34),
                Vec2::splat(size * 0.50),
            );
            painter.line_segment([back.left_top(), back.right_top()], st);
            painter.line_segment([back.right_top(), back.right_bottom()], st);
            painter.line_segment([back.left_top(), Pos2::new(back.left(), front.top())], st);
            painter.line_segment([Pos2::new(front.right(), back.bottom()), back.right_bottom()], st);
            painter.rect_stroke(front, CornerRadius::same(1), st, StrokeKind::Middle);
        }
    }
}

/// Miniature Academic Paper Cover Thumbnail (replaces garish red PDF icons!).
pub fn paint_paper_thumbnail(
    painter: &Painter,
    rect: Rect,
    venue: &str,
    title: &str,
    file_name: &str,
    p: &GlassPalette,
) {
    let cr = CornerRadius::same(7);
    // Subtle paper drop shadow
    let shadow = Shadow {
        offset: [0, 2],
        blur: 6,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(15, 23, 42, if p.is_dark { 65 } else { 18 }),
    };
    painter.add(shadow.as_shape(rect, cr));
    painter.rect_filled(rect, cr, Color32::WHITE);
    painter.rect_stroke(
        rect,
        cr,
        Stroke::new(1.0_f32, Color32::from_rgb(220, 224, 234)),
        StrokeKind::Inside,
    );

    let hay = format!("{} {} {}", venue, title, file_name).to_lowercase();
    let (badge_txt, badge_col) = if hay.contains("arxiv") {
        ("arXiv", Color32::from_rgb(179, 44, 44))
    } else if hay.contains("tpami") {
        ("TPAMI", Color32::from_rgb(38, 66, 128))
    } else if hay.contains("tsp") {
        ("TSP", Color32::from_rgb(29, 78, 168))
    } else if hay.contains("twc") {
        ("TWC", Color32::from_rgb(29, 78, 168))
    } else if hay.contains("ieee") {
        ("IEEE", Color32::from_rgb(0, 98, 155))
    } else if hay.contains("cvpr") {
        ("CVPR", Color32::from_rgb(36, 86, 148))
    } else if hay.contains("neurips") || hay.contains("nips") {
        ("NeurIPS", Color32::from_rgb(82, 56, 148))
    } else if file_name.to_lowercase().ends_with(".docx") || file_name.to_lowercase().ends_with(".doc") {
        ("DOC", Color32::from_rgb(43, 87, 154))
    } else if file_name.to_lowercase().ends_with(".pptx") || file_name.to_lowercase().ends_with(".ppt") {
        ("PPT", Color32::from_rgb(198, 84, 38))
    } else {
        ("PAPER", Color32::from_rgb(76, 86, 108))
    };

    let font_sz = (rect.width() * 0.215).clamp(8.0, 12.5);
    painter.text(
        Pos2::new(rect.left() + rect.width() * 0.14, rect.top() + rect.height() * 0.20),
        Align2::LEFT_CENTER,
        badge_txt,
        FontId::proportional(font_sz),
        badge_col,
    );

    // Subtle miniature academic text lines below header
    let line_col = Color32::from_rgb(220, 224, 232);
    let lx1 = rect.left() + rect.width() * 0.14;
    let max_lw = rect.width() * 0.72;
    let line_h = (rect.height() * 0.042).clamp(2.0, 3.2);
    let start_y = rect.top() + rect.height() * 0.36;
    let gap_y = rect.height() * 0.095;
    let widths = [0.96_f32, 0.88, 0.94, 0.78, 0.90, 0.64];
    for (i, wf) in widths.iter().enumerate() {
        let y = start_y + i as f32 * gap_y;
        if y + line_h < rect.bottom() - rect.height() * 0.08 {
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(lx1, y), Vec2::new(max_lw * wf, line_h)),
                CornerRadius::same(1),
                if i == 0 { Color32::from_rgb(198, 204, 216) } else { line_col },
            );
        }
    }
}

pub fn paint_progress_bar(ui: &mut Ui, pct: f32, p: &GlassPalette) {
    let w = ui.available_width();
    let h = 6.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let painter = ui.painter();
    let cr = CornerRadius::same(3);
    painter.rect_filled(rect, cr, if p.is_dark { p.pill_bg } else { Color32::from_rgb(226, 232, 242) });
    let fill_w = (w * pct.clamp(0.0, 1.0)).max(if pct > 0.001 { 6.0 } else { 0.0 });
    if fill_w > 0.0 {
        let fill_rect = Rect::from_min_size(rect.min, Vec2::new(fill_w, h));
        painter.rect_filled(fill_rect, cr, p.accent);
    }
}

pub fn icon_button(
    ui: &mut Ui,
    icon: AppleIcon,
    btn_size: f32,
    icon_size: f32,
    color: Color32,
    hover_bg: Color32,
    tooltip: &str,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(btn_size), Sense::click());
    let (hov, prs) = animate_button(ui, &resp);
    let draw_r = scale_rect_center(rect, 1.0 - prs * 0.03);
    let cr = CornerRadius::same((btn_size * 0.36) as u8);
    let painter = ui.painter();

    if hov > 0.01 {
        let bg = lerp_color(Color32::TRANSPARENT, hover_bg, hov);
        painter.rect_filled(draw_r, cr, bg);
    }
    paint_apple_hover_sheen(painter, draw_r, cr, hov, false);
    let _ = paint_click_fx(ui, painter, draw_r, cr, &resp, color);
    let scale = 1.0 + hov * 0.05 - prs * 0.04;
    paint_icon(painter, draw_r.center(), icon_size * scale, icon, color);

    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if tooltip.is_empty() {
        resp
    } else {
        resp.on_hover_text(tooltip)
    }
}

/// Apple Music-style elastic star favorite button (0.85 -> 1.22 -> 1.0 + soft gold halo).
pub fn star_button(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    is_starred: bool,
    btn_size: f32,
    p: &GlassPalette,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(btn_size), Sense::click());
    let (hov, prs) = animate_button(ui, &resp);
    let ctx = ui.ctx();
    let now = ctx.input(|i| i.time);
    let anim_id = egui::Id::new(("star_bounce", id_salt));

    let mut st = ctx.data(|d| d.get_temp::<StarAnimState>(anim_id));
    if let Some(prev) = st {
        if prev.prev_starred != is_starred {
            let next = StarAnimState { prev_starred: is_starred, start_time: now };
            ctx.data_mut(|d| d.insert_temp(anim_id, next));
            st = Some(next);
        }
    } else {
        let init = StarAnimState { prev_starred: is_starred, start_time: -10.0 };
        ctx.data_mut(|d| d.insert_temp(anim_id, init));
        st = Some(init);
    }

    let mut bounce = 1.0_f32;
    let mut halo_a = 0u8;
    if let Some(s) = st {
        let elapsed = now - s.start_time;
        if elapsed >= 0.0 && elapsed < 0.30 {
            ctx.request_repaint();
            let t = (elapsed / 0.30) as f32;
            if is_starred {
                bounce = if t < 0.28 {
                    0.85 + (1.22 - 0.85) * (t / 0.28)
                } else {
                    1.22 + (1.0 - 1.22) * ((t - 0.28) / 0.72).powf(0.75)
                };
                halo_a = (52.0 * (1.0 - t).powf(1.2)).round().clamp(0.0, 56.0) as u8;
            } else {
                bounce = 1.0 - (t * std::f32::consts::PI).sin() * 0.14;
            }
        }
    }

    let draw_r = scale_rect_center(rect, 1.0 - prs * 0.05);
    let cr = CornerRadius::same((btn_size * 0.5) as u8);
    let painter = ui.painter();
    if hov > 0.01 {
        painter.rect_filled(draw_r, cr, lerp_color(Color32::TRANSPARENT, p.soft_surface, hov));
    }
    if halo_a > 0 {
        painter.circle_filled(draw_r.center(), btn_size * 0.58, with_alpha(p.star_gold, halo_a));
    }
    let ic = if is_starred { AppleIcon::StarFilled } else { AppleIcon::Star };
    let col = if is_starred {
        p.star_gold
    } else {
        lerp_color(p.text_tertiary, p.star_gold, hov * 0.85)
    };
    paint_icon(painter, draw_r.center(), 14.5 * bounce * (1.0 + hov * 0.05), ic, col);

    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.on_hover_text(if is_starred { "取消星标" } else { "加入星标收藏" })
}

pub fn centered_row<R>(
    ui: &mut Ui,
    height: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), height),
        egui::Layout::left_to_right(egui::Align::Center),
        add_contents,
    )
}

pub fn primary_button(
    ui: &mut Ui,
    label: &str,
    icon: Option<AppleIcon>,
    p: &GlassPalette,
    min_width: f32,
) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), FontId::proportional(13.0), Color32::WHITE);
    let icon_gap = 6.0;
    let icon_dim = 14.0;
    let icon_space = if icon.is_some() { icon_dim + icon_gap } else { 0.0 };
    let w = (galley.size().x + 28.0 + icon_space).max(min_width);
    let h = 34.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let (hov, prs) = animate_button(ui, &resp);
    // Subtle Apple hover lift (1px up) + crisp tactile press scale (0.97)
    let lifted = rect.translate(Vec2::new(0.0, -hov));
    let draw_r = scale_rect_center(lifted, 1.0 - prs * 0.03);
    let cr = CornerRadius::same(17);
    let painter = ui.painter();

    let shadow_a = 18.0 + hov * 48.0;
    let shadow = Shadow {
        offset: [0, 3],
        blur: (8.0 + hov * 6.0).round() as u8,
        spread: 0,
        color: with_alpha(p.accent, shadow_a as u8),
    };
    painter.add(shadow.as_shape(draw_r, cr));

    let bg = lerp_color(p.accent, p.accent_hover, hov);
    painter.rect_filled(draw_r, cr, bg);
    paint_apple_hover_sheen(painter, draw_r, cr, hov, true);
    let _ = paint_click_fx(ui, painter, draw_r, cr, &resp, p.accent);
    let content_w = galley.size().x + icon_space;
    let start_x = draw_r.center().x - content_w * 0.5;
    if let Some(ic) = icon {
        let ic_c = Pos2::new(start_x + icon_dim * 0.5, draw_r.center().y);
        if ic == AppleIcon::Plus {
            // Subtle 15° rotation on '+' hover (Raycast / macOS feel)
            let ang = hov * 15.0_f32.to_radians();
            let d = icon_dim * 0.34;
            let (s, c) = ang.sin_cos();
            let st = Stroke::new((icon_dim * 0.11).max(1.3_f32), Color32::WHITE);
            painter.line_segment([Pos2::new(ic_c.x - d * c, ic_c.y - d * s), Pos2::new(ic_c.x + d * c, ic_c.y + d * s)], st);
            painter.line_segment([Pos2::new(ic_c.x + d * s, ic_c.y - d * c), Pos2::new(ic_c.x - d * s, ic_c.y + d * c)], st);
        } else {
            paint_icon(painter, ic_c, icon_dim, ic, Color32::WHITE);
        }
    }
    painter.text(
        Pos2::new(start_x + icon_space, draw_r.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        Color32::WHITE,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn glass_button(
    ui: &mut Ui,
    label: &str,
    icon: Option<AppleIcon>,
    p: &GlassPalette,
    tint: Option<(Color32, Color32)>,
) -> Response {
    let fg = tint.map(|t| t.0).unwrap_or(p.text_primary);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), FontId::proportional(12.6), fg);
    let icon_gap = 6.0;
    let icon_dim = 13.5;
    let icon_space = if icon.is_some() { icon_dim + icon_gap } else { 0.0 };
    let w = galley.size().x + 24.0 + icon_space;
    let h = 34.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let (hov, prs) = animate_button(ui, &resp);
    let draw_r = scale_rect_center(rect, 1.0 - prs * 0.03);
    let base_bg = tint.map(|t| t.1).unwrap_or(p.soft_surface);
    let bg = lerp_color(base_bg, if tint.is_some() { base_bg } else { p.selected_bg }, hov * 0.55);
    let cr = CornerRadius::same(17);
    let painter = ui.painter();
    painter.rect_filled(draw_r, cr, bg);
    paint_apple_hover_sheen(painter, draw_r, cr, hov, p.is_dark);
    let fx_col = tint.map(|t| t.0).unwrap_or(p.accent);
    let _ = paint_click_fx(ui, painter, draw_r, cr, &resp, fx_col);
    let bdr = lerp_color(p.glass_border, p.accent, hov * 0.35);
    painter.rect_stroke(draw_r, cr, Stroke::new(1.0_f32, bdr), StrokeKind::Inside);

    let content_w = galley.size().x + icon_space;
    let start_x = draw_r.center().x - content_w * 0.5;
    if let Some(ic) = icon {
        paint_icon(painter, Pos2::new(start_x + icon_dim * 0.5, draw_r.center().y), icon_dim, ic, fg);
    }
    painter.text(
        Pos2::new(start_x + icon_space, draw_r.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.6),
        fg,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn filter_pill(ui: &mut Ui, label: &str, active: bool, p: &GlassPalette) -> Response {
    let fg = if active { Color32::WHITE } else { p.text_secondary };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), FontId::proportional(12.4), fg);
    let w = galley.size().x + 24.0;
    let h = 29.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let (hov, prs) = animate_button(ui, &resp);
    let draw_r = scale_rect_center(rect, 1.0 - prs * 0.03);
    let cr = CornerRadius::same(15);
    let bg = if active {
        lerp_color(p.accent, p.accent_hover, hov)
    } else {
        lerp_color(p.soft_surface, p.selected_bg, hov * 0.85)
    };
    let painter = ui.painter();
    painter.rect_filled(draw_r, cr, bg);
    paint_apple_hover_sheen(painter, draw_r, cr, hov, active || p.is_dark);
    let _ = paint_click_fx(ui, painter, draw_r, cr, &resp, p.accent);
    if !active {
        painter.rect_stroke(draw_r, cr, Stroke::new(1.0_f32, p.glass_border), StrokeKind::Inside);
    }
    painter.text(draw_r.center(), Align2::CENTER_CENTER, label, FontId::proportional(12.4), if active { Color32::WHITE } else { lerp_color(p.text_secondary, p.text_primary, hov) });
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Custom Apple-style capsule dropdown pill replacing default egui ComboBox black triangle.
pub fn apple_dropdown_pill(
    ui: &mut Ui,
    id_salt: &str,
    prefix_label: &str,
    current_label: &str,
    options: &[(&str, &str)],
    current_val: &str,
    p: &GlassPalette,
) -> Option<String> {
    let ctx = ui.ctx().clone();
    let open_id = egui::Id::new(("apple_dd_open", id_salt));
    let mut is_open = ctx.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));

    let prefix_g = if prefix_label.is_empty() {
        None
    } else {
        Some(ui.painter().layout_no_wrap(
            prefix_label.to_owned(),
            FontId::proportional(12.0),
            p.text_tertiary,
        ))
    };
    let val_g = ui.painter().layout_no_wrap(
        current_label.to_owned(),
        FontId::proportional(12.2),
        p.text_primary,
    );
    let prefix_w = prefix_g.as_ref().map(|g| g.size().x + 5.0).unwrap_or(0.0);
    let pill_w = 13.0 + prefix_w + val_g.size().x + 7.0 + 11.0 + 12.0;
    let pill_h = 29.0;

    let (rect, resp) = ui.allocate_exact_size(Vec2::new(pill_w, pill_h), Sense::click());
    let (hov, prs) = animate_button(ui, &resp);
    let draw_r = scale_rect_center(rect, 1.0 - prs * 0.03);
    let cr = CornerRadius::same(15);

    let bg = if is_open {
        lerp_color(p.soft_surface, p.selected_bg, 0.72)
    } else {
        lerp_color(p.soft_surface, p.selected_bg, hov * 0.55)
    };
    let bdr = if is_open {
        lerp_color(p.glass_border, p.accent, 0.55)
    } else {
        lerp_color(p.glass_border, p.accent, hov * 0.25)
    };

    let painter = ui.painter();
    painter.rect_filled(draw_r, cr, bg);
    paint_apple_hover_sheen(painter, draw_r, cr, hov, p.is_dark);
    let _ = paint_click_fx(ui, painter, draw_r, cr, &resp, p.accent);
    painter.rect_stroke(draw_r, cr, Stroke::new(1.0_f32, bdr), StrokeKind::Inside);

    let mut x = draw_r.left() + 13.0;
    if !prefix_label.is_empty() {
        painter.text(
            Pos2::new(x, draw_r.center().y),
            Align2::LEFT_CENTER,
            prefix_label,
            FontId::proportional(12.0),
            p.text_tertiary,
        );
        x += prefix_w;
    }
    painter.text(
        Pos2::new(x, draw_r.center().y),
        Align2::LEFT_CENTER,
        current_label,
        FontId::proportional(12.2),
        p.text_primary,
    );
    let chev_c = Pos2::new(draw_r.right() - 16.0, draw_r.center().y + 0.5);
    paint_icon(
        painter,
        chev_c,
        10.5,
        AppleIcon::ChevronDown,
        lerp_color(p.text_secondary, p.text_primary, hov.max(if is_open { 1.0 } else { 0.0 })),
    );

    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() {
        is_open = !is_open;
    }

    let mut picked: Option<String> = None;
    if is_open {
        let menu_w = 134.0_f32.max(rect.width());
        let menu_h = options.len() as f32 * 30.0 + 12.0;
        let screen = ctx.screen_rect();
        let mut mx = rect.right() - menu_w;
        if mx < screen.left() + 8.0 {
            mx = rect.left();
        }
        if mx + menu_w > screen.right() - 8.0 {
            mx = screen.right() - menu_w - 8.0;
        }
        let mut my = rect.bottom() + 6.0;
        if my + menu_h > screen.bottom() - 8.0 {
            my = (rect.top() - menu_h - 6.0).max(screen.top() + 8.0);
        }
        let popup_pos = Pos2::new(mx, my);
        let popup_rect = Rect::from_min_size(popup_pos, Vec2::new(menu_w, menu_h));

        let area_resp = egui::Area::new(egui::Id::new(("apple_dd_menu", id_salt)))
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
                        ui.spacing_mut().item_spacing.y = 2.0;
                        for (val, label) in options {
                            let selected = *val == current_val;
                            let (rr, rresp) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 28.0),
                                Sense::click(),
                            );
                            let (rh, _) = animate_button(ui, &rresp);
                            let rp = ui.painter();
                            if selected {
                                rp.rect_filled(rr, CornerRadius::same(8), p.accent_soft);
                            } else if rh > 0.01 {
                                rp.rect_filled(
                                    rr,
                                    CornerRadius::same(8),
                                    lerp_color(Color32::TRANSPARENT, p.hover_bg, rh),
                                );
                            }
                            let fg = if selected { p.accent } else { p.text_primary };
                            rp.text(
                                Pos2::new(rr.left() + 10.0, rr.center().y),
                                Align2::LEFT_CENTER,
                                *label,
                                FontId::proportional(12.2),
                                fg,
                            );
                            if selected {
                                paint_icon(
                                    rp,
                                    Pos2::new(rr.right() - 12.0, rr.center().y),
                                    10.5,
                                    AppleIcon::Check,
                                    p.accent,
                                );
                            }
                            if rresp.hovered() {
                                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if rresp.clicked() {
                                picked = Some((*val).to_string());
                                is_open = false;
                            }
                        }
                    });
            });

        let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let clicked_outside = ctx.input(|i| {
            i.pointer.primary_clicked()
                && i.pointer
                    .interact_pos()
                    .map(|pos| !rect.contains(pos) && !popup_rect.contains(pos) && !area_resp.response.rect.contains(pos))
                    .unwrap_or(false)
        });
        if esc || (clicked_outside && !resp.clicked()) {
            is_open = false;
        }
    }

    ctx.data_mut(|d| d.insert_temp(open_id, is_open));
    picked
}

/// Read status toggle pill matching the Apple Style mockup ("✓ 已读" green / "○ 未读" muted grey).
pub fn read_status_pill(ui: &mut Ui, is_read: bool, p: &GlassPalette) -> Response {
    let w = 66.0;
    let h = 24.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let (hov, prs) = animate_button(ui, &resp);
    let ctx = ui.ctx();
    let check_t = ctx.animate_bool_with_time(resp.id.with("rchk"), is_read, 0.22);

    // Elastic spring pop on green checkmark circle when toggling to read
    let pulse_id = resp.id.with("rpulse");
    let now = ctx.input(|i| i.time);
    let mut ps = ctx.data(|d| d.get_temp::<ReadPulseState>(pulse_id));
    if let Some(prev) = ps {
        if prev.prev_read != is_read {
            let next = ReadPulseState { prev_read: is_read, start_time: now };
            ctx.data_mut(|d| d.insert_temp(pulse_id, next));
            ps = Some(next);
        }
    } else {
        let init = ReadPulseState { prev_read: is_read, start_time: -10.0 };
        ctx.data_mut(|d| d.insert_temp(pulse_id, init));
        ps = Some(init);
    }
    let mut pop_scale = 1.0_f32;
    if let Some(s) = ps {
        let elapsed = now - s.start_time;
        if elapsed >= 0.0 && elapsed < 0.28 {
            ctx.request_repaint();
            let t = (elapsed / 0.28) as f32;
            pop_scale = 1.0 + (t * std::f32::consts::PI).sin() * 0.22;
        }
    }

    let draw_r = scale_rect_center(rect, 1.0 - prs * 0.03);
    let painter = ui.painter();

    let cr = CornerRadius::same(12);
    if hov > 0.01 {
        let hbg = if is_read { p.success_soft } else { p.soft_surface };
        painter.rect_filled(draw_r, cr, lerp_color(Color32::TRANSPARENT, hbg, hov));
    }
    let fx_col = if is_read { p.success } else { p.accent };
    let _ = paint_click_fx(ui, painter, draw_r, cr, &resp, fx_col);

    let c_pos = Pos2::new(draw_r.left() + 12.0, draw_r.center().y);
    if check_t > 0.05 {
        let fc = with_alpha(p.success, (check_t * 255.0).round() as u8);
        painter.circle_filled(c_pos, 7.6 * (0.65 + 0.35 * check_t) * pop_scale, fc);
        paint_icon(painter, c_pos, 9.5 * pop_scale, AppleIcon::Check, Color32::WHITE);
    } else {
        painter.circle_stroke(c_pos, 7.2 * pop_scale, Stroke::new(1.5_f32, lerp_color(p.text_tertiary, p.success, hov)));
    }

    let txt = if is_read { "已读" } else { "未读" };
    let tcol = if is_read {
        p.success
    } else {
        lerp_color(p.text_secondary, p.text_primary, hov)
    };
    painter.text(
        Pos2::new(draw_r.left() + 25.0, draw_r.center().y),
        Align2::LEFT_CENTER,
        txt,
        FontId::proportional(12.2),
        tcol,
    );

    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Apple-style sliding segmented control with smoothly gliding blue pill thumb.
pub fn segmented_tabs(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    labels: &[&str],
    active: &mut usize,
    p: &GlassPalette,
) -> bool {
    if labels.is_empty() {
        return false;
    }
    let font = FontId::proportional(12.2);
    let pad_x = 3.0_f32;
    let gap = 2.0_f32;
    let track_h = 32.0_f32;
    let thumb_h = 26.0_f32;

    let mut seg_widths = Vec::with_capacity(labels.len());
    let mut seg_offsets = Vec::with_capacity(labels.len());
    let mut cur_x = pad_x;
    for lbl in labels {
        let galley = ui.painter().layout_no_wrap((*lbl).to_owned(), font.clone(), Color32::WHITE);
        let w = (galley.size().x + 22.0).max(46.0);
        seg_offsets.push(cur_x);
        seg_widths.push(w);
        cur_x += w + gap;
    }
    let total_w = cur_x - gap + pad_x;
    let (track_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, track_h), Sense::hover());
    let track_cr = CornerRadius::same(16);
    let base_id = ui.make_persistent_id(id_salt);

    let act_idx = (*active).min(labels.len() - 1);
    let target_x = seg_offsets[act_idx];
    let target_w = seg_widths[act_idx];
    let anim_x = ui.ctx().animate_value_with_time(base_id.with("thumb_x"), target_x, 0.22);
    let anim_w = ui.ctx().animate_value_with_time(base_id.with("thumb_w"), target_w, 0.22);

    let painter = ui.painter();
    painter.rect_filled(track_rect, track_cr, p.seg_track);
    painter.rect_stroke(
        track_rect,
        track_cr,
        Stroke::new(1.0_f32, p.glass_border),
        StrokeKind::Inside,
    );

    // Gliding Apple Blue pill thumb
    let thumb_rect = Rect::from_min_size(
        Pos2::new(track_rect.left() + anim_x, track_rect.top() + (track_h - thumb_h) * 0.5),
        Vec2::new(anim_w, thumb_h),
    );
    let thumb_cr = CornerRadius::same(13);
    let thumb_shadow = Shadow {
        offset: [0, 1],
        blur: 6,
        spread: 0,
        color: with_alpha(p.accent, 44),
    };
    painter.add(thumb_shadow.as_shape(thumb_rect, thumb_cr));
    painter.rect_filled(thumb_rect, thumb_cr, p.accent);
    painter.rect_stroke(
        thumb_rect.shrink(0.5),
        thumb_cr,
        Stroke::new(1.0_f32, with_alpha(Color32::WHITE, 28)),
        StrokeKind::Inside,
    );

    let mut changed = false;
    for (idx, lbl) in labels.iter().enumerate() {
        let seg_rect = Rect::from_min_size(
            Pos2::new(track_rect.left() + seg_offsets[idx], track_rect.top() + (track_h - thumb_h) * 0.5),
            Vec2::new(seg_widths[idx], thumb_h),
        );
        let resp = ui.interact(seg_rect, base_id.with(("seg", idx)), Sense::click());
        let hov = ui.ctx().animate_bool_with_time(base_id.with(("hov", idx)), resp.hovered(), ANIM_HOVER);
        let act_t = ui.ctx().animate_bool_with_time(base_id.with(("act", idx)), act_idx == idx, 0.18);

        let _ = paint_click_fx(ui, ui.painter(), seg_rect, thumb_cr, &resp, p.accent);

        let inactive_fg = lerp_color(p.text_secondary, p.text_primary, hov);
        let fg = lerp_color(inactive_fg, Color32::WHITE, act_t);
        ui.painter().text(
            seg_rect.center(),
            Align2::CENTER_CENTER,
            *lbl,
            font.clone(),
            fg,
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() && *active != idx {
            *active = idx;
            changed = true;
        }
    }

    changed
}

/// Compact macOS-style pill toggle switch (`38 × 22`).
pub fn apple_toggle(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    on: bool,
    p: &GlassPalette,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(38.0, 22.0), Sense::click());
    let id = ui.make_persistent_id(id_salt);
    let t = ui.ctx().animate_bool_with_time(id.with("tgl"), on, 0.16);
    let (hov, prs) = animate_button(ui, &resp);
    let draw_r = scale_rect_center(rect, 1.0 - prs * 0.04);
    let cr = CornerRadius::same(11);

    let off_bg = if p.is_dark {
        p.pill_bg
    } else {
        Color32::from_rgb(216, 220, 228)
    };
    let track_bg = lerp_color(off_bg, p.accent, t);
    let painter = ui.painter();
    painter.rect_filled(draw_r, cr, track_bg);
    painter.rect_stroke(
        draw_r,
        cr,
        Stroke::new(
            1.0_f32,
            lerp_color(p.glass_border, with_alpha(p.accent, 110), t),
        ),
        StrokeKind::Inside,
    );
    paint_apple_hover_sheen(painter, draw_r, cr, hov, p.is_dark || on);
    let _ = paint_click_fx(ui, painter, draw_r, cr, &resp, p.accent);

    let knob_x = (draw_r.left() + 11.0) + ((draw_r.right() - 11.0) - (draw_r.left() + 11.0)) * t;
    let knob_c = Pos2::new(knob_x, draw_r.center().y);
    let knob_r = 8.5_f32;
    let sh = Shadow {
        offset: [0, 1],
        blur: 4,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(15, 23, 42, if p.is_dark { 92 } else { 36 }),
    };
    painter.add(sh.as_shape(Rect::from_center_size(knob_c, Vec2::splat(knob_r * 2.0)), CornerRadius::same(9)));
    painter.circle_filled(knob_c, knob_r, Color32::WHITE);

    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn draw_badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(11.0), fg);
    let size = Vec2::new(galley.size().x + 14.0, 20.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(10), bg);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, FontId::proportional(11.0), fg);
}

pub fn parse_hex_color(hex: &str) -> Color32 {
    let s = hex.trim().trim_start_matches('#');
    if s.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&s[0..2], 16),
            u8::from_str_radix(&s[2..4], 16),
            u8::from_str_radix(&s[4..6], 16),
        ) {
            return Color32::from_rgb(r, g, b);
        }
    }
    Color32::from_rgb(52, 120, 246)
}

pub fn format_bytes(bytes: i64) -> String {
    if bytes <= 0 {
        return "0 B".to_string();
    }
    let b = bytes as f64;
    if b < 1024.0 {
        format!("{} B", bytes)
    } else if b < 1024.0 * 1024.0 {
        format!("{:.1} KB", b / 1024.0)
    } else if b < 1024.0 * 1024.0 * 1024.0 {
        format!("{:.1} MB", b / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", b / (1024.0 * 1024.0 * 1024.0))
    }
}

pub fn format_short_date(iso: &str) -> String {
    if iso.len() >= 10 {
        iso[..10].to_string()
    } else {
        iso.to_string()
    }
}
