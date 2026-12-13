//! Drawing the wheel and its search and command card.

use super::shapes::*;
use super::theme::{PEEL, Palette, RIND, Skin, hex};
use super::wheel::{SCROLL_TO_ROW, SHORTCUT_NUMBERS, SegAction, Src, shortcut_digit};
use super::*;

const HIT_RADIUS: f32 = 142.0;
const HIT_MARGIN: f32 = 13.0;
const R_OUT: f32 = HIT_RADIUS + HIT_MARGIN;
const R_IN: f32 = 56.0;
const CENTER_WELL_WIDTH: f32 = 5.0;
const CARD_GAP: f32 = 18.0;
const CARD_INSET: f32 = 14.0;
const CARD_RADIUS: u8 = 16;
const CARD_PEEL_WIDTH: u8 = 3;
const SEARCH_HEIGHT: f32 = 36.0;
const ROW: f32 = 44.0;
const ROW_GAP: f32 = 6.0;
const HEADER_ROW: f32 = 24.0;
const ROW_CONTROL: f32 = 24.0;
const BADGE_WIDTH: f32 = 19.0;
const BADGE_HEIGHT: f32 = 18.0;

const FRAME_INSET: f32 = 6.0;
const SECTOR_INSET: f32 = 18.0;
const TRACK_INSET: f32 = 8.0;
const TRACK_OUTSET: f32 = 22.0;
const BADGE_INSET: f32 = 11.0;
const BADGE_SIDE_CLEARANCE: f32 = 16.0;
const CENTER_ARC_HALF_SPAN: f32 = 35.0 * PI / 180.0;
const SELECTION_SECONDS: f64 = 0.120;
const FRUIT_PEEL_WIDTH: f32 = 10.0;
const FRUIT_PITH_WIDTH: f32 = 4.0;
const RIND_STRIPE: Color32 = hex(0x6CCB8A);
const PALE_RIND: Color32 = hex(0xEAF7DC);
const SEED: Color32 = hex(0x2A1215);
const PORE: Color32 = hex(0xF07C10);
const LEAF: Color32 = hex(0x4CAF50);

#[derive(Clone, Copy)]
struct SelectionMotion {
    opened: f64,
    changed: f64,
    selected: usize,
    from_angle: f32,
    to_angle: f32,
    from_strengths: [f32; PER_PAGE],
}

impl SelectionMotion {
    fn update(
        ctx: &egui::Context,
        opened: f64,
        now: f64,
        selected: usize,
        target: f32,
    ) -> (f32, [f32; PER_PAGE]) {
        let id = Id::new("wheel_selection_motion");
        let mut motion = ctx
            .data(|data| data.get_temp::<Self>(id))
            .filter(|motion| motion.opened == opened)
            .unwrap_or_else(|| {
                let mut strengths = [0.0; PER_PAGE];
                strengths[selected] = 1.0;
                Self {
                    opened,
                    changed: now - SELECTION_SECONDS,
                    selected,
                    from_angle: target,
                    to_angle: target,
                    from_strengths: strengths,
                }
            });

        let progress = ((now - motion.changed) / SELECTION_SECONDS).clamp(0.0, 1.0) as f32;
        let angle = egui::lerp(motion.from_angle..=motion.to_angle, progress);
        let strengths = std::array::from_fn(|i| {
            egui::lerp(
                motion.from_strengths[i]..=f32::from(i == motion.selected),
                progress,
            )
        });
        let turn = (target - motion.to_angle + PI).rem_euclid(TAU) - PI;
        if motion.selected != selected || turn.abs() > 0.0001 {
            motion.selected = selected;
            motion.from_angle = (angle + PI).rem_euclid(TAU) - PI;
            motion.to_angle =
                motion.from_angle + (target - motion.from_angle + PI).rem_euclid(TAU) - PI;
            motion.from_strengths = strengths;
            motion.changed = now;
        }
        if now - motion.changed < SELECTION_SECONDS {
            ctx.request_repaint();
        }
        ctx.data_mut(|data| data.insert_temp(id, motion));
        (angle, strengths)
    }
}

fn shortcut_badge(
    colors: &Palette,
    painter: &egui::Painter,
    left: f32,
    center_y: f32,
    text: &str,
    alpha: f32,
) -> f32 {
    let color = with_alpha(colors.command_text, alpha);
    let label = painter.layout_no_wrap(text.to_owned(), FontId::proportional(11.0), color);
    let width = (label.size().x + 10.0).max(BADGE_WIDTH);
    let center = pos2(left + width / 2.0, center_y);
    let badge = Rect::from_center_size(center, vec2(width, BADGE_HEIGHT));
    let corner = CornerRadius::same(5);
    let shadow_opacity = if colors.dark_mode {
        alpha
    } else {
        0.32 * alpha
    };
    painter.rect_filled(
        badge.translate(vec2(0.0, 1.5)),
        corner,
        with_alpha(colors.badge_shadow, shadow_opacity),
    );
    painter.rect_filled(badge, corner, with_alpha(colors.command_bg, alpha));
    painter.galley(center - label.size() / 2.0, label, color);
    width
}

fn machined_rim(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    step: f32,
    angle: f32,
    colors: &Palette,
    alpha: f32,
) {
    let knurl = Stroke::new(1.0_f32, colors.line.gamma_multiply(alpha));
    for i in 0..120 {
        let d = egui::Vec2::angled(i as f32 * TAU / 120.0);
        painter.line_segment(
            [center + d * (radius - 4.5), center + d * (radius - 1.0)],
            knurl,
        );
    }
    for i in 0..72 {
        let d = egui::Vec2::angled(i as f32 * TAU / 72.0);
        let (length, opacity) = if i % 6 == 0 { (7.0, 0.55) } else { (3.0, 0.30) };
        painter.line_segment(
            [
                center + d * (radius - 10.0 - length),
                center + d * (radius - 10.0),
            ],
            Stroke::new(1.0_f32, colors.dim.gamma_multiply(opacity * alpha)),
        );
    }
    let half_span = 0.4 * step;
    painter.add(egui::Shape::line(
        arc_points(center, radius - 2.0, angle - half_span..=angle + half_span),
        Stroke::new(4.0_f32, colors.accent.gamma_multiply(alpha)),
    ));
}

fn paint_pad_tray(painter: &egui::Painter, center: Pos2, radius: f32, colors: &Palette) {
    let shadow = egui::epaint::Shadow {
        offset: [0, 4],
        blur: 18,
        spread: 0,
        color: Color32::from_black_alpha(26),
    };
    painter.add(shadow.as_shape(
        Rect::from_center_size(center, vec2(radius * 2.0, radius * 2.0)),
        CornerRadius::same(radius.round() as u8),
    ));
    painter.circle(
        center,
        radius,
        Color32::WHITE,
        Stroke::new(1.0_f32, hex(0xE3E5EA)),
    );
    painter.circle_filled(center, radius - 4.0, colors.sector_track);
}

fn paint_center_button(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    colors: &Palette,
    hovered: bool,
) {
    let well = match colors.skin {
        Skin::Pads => hex(0xE6E8EC),
        Skin::Watermelon => PALE_RIND,
        Skin::Mandarin => hex(0xF7E8D0),
        _ => unreachable!("only rounded-sector skins draw a center button"),
    };
    painter.circle_filled(center, radius, mix(well, Color32::BLACK, 0.13));
    // Keep the lower edges aligned so the shadow fades inward from the top.
    for (inset, shade) in [(0.75, 0.08), (1.5, 0.04), (2.25, 0.0)] {
        painter.circle_filled(
            center + vec2(0.0, inset),
            radius - inset,
            mix(well, Color32::BLACK, shade),
        );
    }

    let radius = radius - CENTER_WELL_WIDTH;
    for (spread, opacity) in [(2.5, 8), (1.5, 13), (0.5, 18)] {
        painter.circle_filled(
            center + vec2(0.0, 2.0),
            radius + spread,
            Color32::from_black_alpha(opacity),
        );
    }
    let fill = if hovered {
        mix(colors.wheel_disc, Color32::BLACK, 0.03)
    } else {
        colors.wheel_disc
    };
    painter.circle_filled(center, radius, fill);
    if colors.skin == Skin::Mandarin {
        for i in 0..24 {
            let dir = egui::Vec2::angled(i as f32 * TAU / 24.0);
            painter.line_segment(
                [
                    center + dir * (radius * 0.38),
                    center + dir * (radius - 3.0),
                ],
                Stroke::new(0.6_f32, colors.line.gamma_multiply(0.35)),
            );
        }
    }
    painter.add(egui::Shape::line(
        arc_points(center, radius, -PI..=0.0),
        egui::epaint::PathStroke::new_uv(1.0_f32, move |_, point| {
            let opacity = ((center.y - point.y) / (radius * 0.5)).clamp(0.0, 1.0);
            Color32::WHITE.gamma_multiply(opacity)
        }),
    ));
}

fn paint_fruit_rim(painter: &egui::Painter, center: Pos2, radius: f32, colors: &Palette) {
    let watermelon = colors.skin == Skin::Watermelon;
    let middle = radius - FRUIT_PEEL_WIDTH / 2.0;
    let pith = radius - FRUIT_PEEL_WIDTH;
    painter.circle_filled(center, radius, if watermelon { RIND } else { PEEL });
    painter.circle_filled(
        center,
        pith,
        if watermelon {
            PALE_RIND
        } else {
            colors.wheel_disc
        },
    );
    painter.circle_filled(center, pith - FRUIT_PITH_WIDTH, colors.sector_track);
    if watermelon {
        for i in 0..24 {
            let angle = i as f32 * TAU / 24.0;
            painter.add(egui::Shape::line(
                arc_points(center, middle, angle - 0.052..=angle + 0.052),
                Stroke::new(5.0_f32, RIND_STRIPE),
            ));
        }
    } else {
        for i in 0..180_u32 {
            let hash = (i ^ (i >> 3)).wrapping_mul(0x9E37_79B9).rotate_left(13);
            let angle = (i as f32 + (hash & 255) as f32 / 255.0) * TAU / 180.0;
            let r = middle + ((hash >> 8 & 255) as f32 / 255.0 - 0.5) * 7.0;
            let dot = 0.8 + (hash >> 16 & 255) as f32 / 255.0 * 0.4;
            painter.circle_filled(center + egui::Vec2::angled(angle) * r, dot, PORE);
        }
    }
}

fn paint_mandarin_leaf(painter: &egui::Painter, center: Pos2, radius: f32) {
    let leaf_center = center - vec2(0.0, radius - 1.0);
    let axis = egui::Vec2::angled(-0.5);
    let across = vec2(-axis.y, axis.x);
    let points = (0..16)
        .map(|i| {
            let angle = i as f32 * TAU / 16.0;
            leaf_center + axis * (7.0 * angle.cos()) + across * (4.0 * angle.sin())
        })
        .collect();
    painter.add(egui::Shape::convex_polygon(points, LEAF, Stroke::NONE));
}

fn paint_mandarin_card_pores(painter: &egui::Painter, card: Rect, alpha: f32) {
    let inset = f32::from(CARD_PEEL_WIDTH) / 2.0;
    let mut outline = Vec::new();
    egui::epaint::tessellator::path::rounded_rectangle(
        &mut outline,
        card.shrink(inset),
        egui::epaint::CornerRadiusF32::same(f32::from(CARD_RADIUS) - inset),
    );

    let color = with_alpha(PORE, alpha);
    let mut distance = 8.0;
    let mut index = 0_u32;
    for (&start, &end) in outline.iter().zip(outline.iter().cycle().skip(1)) {
        let length = start.distance(end);
        while distance < length {
            painter.circle_filled(start.lerp(end, distance / length), 0.9, color);
            let hash = (index ^ (index >> 3))
                .wrapping_mul(0x9E37_79B9)
                .rotate_left(13);
            distance += 12.0 + (hash & 255) as f32 / 255.0 * 6.0;
            index += 1;
        }
        distance -= length;
    }
}

fn paint_seeds(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    mid: f32,
    step: f32,
    strength: f32,
) {
    let offset = (0.19 * step).min(0.24);
    for angle in [mid - offset, mid + offset] {
        let outward = egui::Vec2::angled(angle);
        let across = vec2(-outward.y, outward.x);
        let seed = [
            (3.5, 0.0),
            (0.2, 1.25),
            (-1.1, 1.5),
            (-2.2, 1.05),
            (-2.5, 0.0),
            (-2.2, -1.05),
            (-1.1, -1.5),
            (0.2, -1.25),
        ];
        let points = seed
            .map(|(along, across_seed)| center + outward * (radius + along) + across * across_seed);
        painter.add(egui::Shape::convex_polygon(
            points.to_vec(),
            SEED.gamma_multiply(egui::lerp(1.0..=0.70, strength)),
            Stroke::NONE,
        ));
    }
}

fn fit_center_name(ui: &Ui, text: &str, color: Color32, width: f32) -> Arc<egui::Galley> {
    let uppercase = text.to_uppercase();
    ui.fonts(|fonts| {
        let name_job = |size| {
            let mut job =
                egui::text::LayoutJob::simple_singleline(uppercase.clone(), bold(size), color);
            job.round_output_to_gui = false;
            job
        };
        for size in (12..=15).rev() {
            let label = fonts.layout_job(name_job(size as f32));
            if label.size().x <= width {
                return label;
            }
        }
        let mut job = name_job(11.0);
        job.wrap.max_width = width;
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
        fonts.layout_job(job)
    })
}

fn pad_text_color(colors: &Palette, strength: f32, alpha: f32) -> (Color32, bool) {
    let selected = strength >= 0.5;
    let text = if selected {
        colors.on_accent
    } else {
        colors.text
    };
    (
        text.gamma_multiply(alpha),
        selected && text == Color32::WHITE && colors.skin != Skin::Pads,
    )
}

fn paint_pad_text_edge(painter: &egui::Painter, pos: Pos2, label: &Arc<egui::Galley>, alpha: f32) {
    // Keep white text distinct against the bright selected fills.
    let edge = Color32::from_black_alpha(165).gamma_multiply(alpha);
    for offset in [
        vec2(-0.7, 0.0),
        vec2(0.7, 0.0),
        vec2(0.0, -0.7),
        vec2(0.0, 0.7),
    ] {
        painter.galley_with_override_text_color(pos + offset, label.clone(), edge);
    }
}

impl App {
    pub(super) fn draw_wheel(&mut self, ctx: &egui::Context, numbered_row: Option<usize>) {
        let colors = palette(ctx);
        let (segs, pages) = self.wheel_segments();
        let n = segs.len();
        if self.wheel.sel >= n {
            self.wheel.sel = 0;
            self.wheel.item = None;
        }
        let now = ctx.input(|i| i.time);
        let t = ((now - self.wheel.opened) / 0.16).clamp(0.0, 1.0) as f32;
        if t < 1.0 {
            ctx.request_repaint();
        }
        let ease = 1.0 - (1.0 - t).powi(3);
        let scale = 0.9 + 0.1 * ease;
        let alpha = ease;
        let show_shortcuts = ctx.input(|i| command_only(i.modifiers))
            || (self.shot.is_some()
                && std::env::var("COPYWHEEL_START").as_deref() == Ok("wheel-shortcuts"));
        let show_ring_numbers = show_shortcuts && !self.wheel.number_panel;
        let show_panel_numbers = show_shortcuts && self.wheel.number_panel;

        let mut paste_row: Option<usize> = None;
        let mut copy_row: Option<usize> = None;
        let mut delete_row: Option<usize> = None;
        let mut edit_row: Option<usize> = None;
        // Drag and drop of favorites: where a release would put the dragged one.
        let mut drop_to: Option<(u64, Option<u64>)> = None;
        let mut slice_drop: Option<u64> = None;
        let released = ctx.input(|i| i.pointer.any_released());
        let drag_id = self.wheel_drag;
        let reveal_row = ctx
            .data_mut(|data| data.remove_temp::<bool>(Id::new(SCROLL_TO_ROW)))
            .unwrap_or(false);
        let mut single_copy = None;
        let mut clicked_seg: Option<usize> = None;
        let mut back = false;
        let mut close = false;
        let at_root = matches!(self.wheel.level, Level::Root);

        let mut items = Vec::new();
        let mut searching = !self.wheel_query.trim().is_empty();

        let prompt_open = self.pending_snippet.is_some();
        egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ctx, |ui| {
                if prompt_open {
                    ui.disable();
                    ctx.memory_mut(|memory| memory.surrender_focus(super::wheel::search_id()));
                }
                let rect = ui.max_rect();
                // The wheel sits in the middle; its list card opens beside the chosen piece.
                let c = pos2(rect.center().x, rect.center().y - 18.0);
                let r_out = R_OUT * scale;
                let r_in = R_IN * scale;
                let step = TAU / n as f32;
                let mid_of = |i: usize| -PI / 2.0 + i as f32 * step;
                let area = ui.interact(rect, Id::new("wheel_area"), Sense::click_and_drag());
                // Dragging the ring, the center or empty space moves the window.
                if area.drag_started() && drag_id.is_none() {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }
                let painter = ui.painter().clone();

                // ---- list card geometry: one place on each side of the wheel ----
                let card_w = (c.x - rect.left() - 14.0 - R_OUT - CARD_GAP).max(200.0);
                let card_h = rect.height() - 28.0;
                let card_right = Rect::from_min_size(
                    pos2(c.x + R_OUT + CARD_GAP, rect.top() + 14.0),
                    vec2(card_w, card_h),
                );
                let card_left = Rect::from_min_size(
                    pos2(c.x - R_OUT - CARD_GAP - card_w, rect.top() + 14.0),
                    vec2(card_w, card_h),
                );
                // Pieces on the right open it on the right, pieces on the left on the left;
                // the top piece opens it on the right and the bottom piece on the left.
                let opens_right = |i: usize| {
                    let m = mid_of(i);
                    if m.cos().abs() < 0.2 {
                        m.sin() < 0.0
                    } else {
                        m.cos() > 0.0
                    }
                };

                // ---- pointer on the wheel ----
                let pointer = if self.shot.is_some() || prompt_open {
                    None
                } else {
                    ctx.input(|i| i.pointer.hover_pos())
                };
                let moved = ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO);

                let mut hover_idx = None;
                let mut in_center = false;
                if let Some(p) =
                    pointer.filter(|p| !card_right.contains(*p) && !card_left.contains(*p))
                {
                    let d = p - c;
                    let dist = d.length();
                    if dist >= r_in && dist <= HIT_RADIUS * scale + HIT_MARGIN {
                        let a = d.y.atan2(d.x) + PI / 2.0 + step / 2.0;
                        hover_idx = Some(((a.rem_euclid(TAU) / step) as usize) % n);
                    } else if dist < r_in {
                        in_center = true;
                    }
                }
                if let (Some(h), true) = (hover_idx, drag_id.is_some()) {
                    slice_drop = segs[h].action.group_id();
                }
                if let Some(h) = hover_idx
                    && moved
                    && !searching
                    && !show_shortcuts
                    && !self.wheel.number_panel
                    && (h != self.wheel.sel || self.wheel.item.is_some())
                {
                    self.wheel.sel = h;
                    self.wheel.item = None;
                }
                // Fades out on one side and back in on the other when the side changes.
                let side = ctx.animate_bool_with_time(
                    Id::new("wheel_card_side"),
                    opens_right(self.wheel.sel),
                    0.16,
                );
                let card = if side > 0.5 { card_right } else { card_left };
                let card_alpha = alpha * (2.0 * side - 1.0).abs();

                let sel = self.wheel.sel;
                let seg = &segs[sel];
                items = self.wheel_displayed_items(seg);
                let (angle, strengths) =
                    SelectionMotion::update(ctx, self.wheel.opened, now, sel, mid_of(sel));

                let frame_radius = r_out - FRAME_INSET;
                let outer = r_out - SECTOR_INSET;
                let inner = r_in + TRACK_OUTSET;
                let rounded_sectors = colors.skin.has_rounded_sectors();
                let porcelain = colors.skin == Skin::Pads;
                let gap = match colors.skin {
                    Skin::Machined => 0.0,
                    Skin::Bolted => 6.0,
                    Skin::Glass => 5.0,
                    Skin::Flat | Skin::Neon => SECTOR_GAP,
                    Skin::Pads => 10.0,
                    Skin::Watermelon => 3.0,
                    Skin::Mandarin => 5.0,
                };
                let mut skin_painter = painter.clone();
                skin_painter.multiply_opacity(alpha);
                match colors.skin {
                    Skin::Pads => paint_pad_tray(&skin_painter, c, r_out, colors),
                    Skin::Watermelon | Skin::Mandarin => {
                        paint_fruit_rim(&skin_painter, c, r_out, colors);
                    }
                    _ => {
                        let frame_line = colors.line.gamma_multiply(0.70 * alpha);
                        painter.circle_filled(c, frame_radius, colors.bg.gamma_multiply(alpha));
                        painter.circle_stroke(c, r_out, Stroke::new(1.0_f32, frame_line));
                        if colors.skin != Skin::Neon {
                            painter.circle_stroke(
                                c,
                                frame_radius,
                                Stroke::new(1.0_f32, frame_line),
                            );
                        }
                        if colors.skin == Skin::Flat {
                            for i in -4..=4 {
                                let d = egui::Vec2::angled(-PI / 2.0 + i as f32 * PI / 16.0);
                                painter.line_segment(
                                    [c + d * (r_out + 3.0), c + d * (r_out + 9.0)],
                                    Stroke::new(1.0_f32, colors.line.gamma_multiply(alpha)),
                                );
                            }
                        }
                        if matches!(colors.skin, Skin::Flat | Skin::Neon) {
                            let dot_opacity = if colors.skin == Skin::Neon { 1.0 } else { 0.65 };
                            for i in 0..n {
                                let boundary = mid_of(i) + step / 2.0;
                                painter.circle_filled(
                                    c + egui::Vec2::angled(boundary) * r_out,
                                    1.5,
                                    colors.accent.gamma_multiply(dot_opacity * alpha),
                                );
                            }
                            painter.circle_filled(
                                c + vec2(0.0, r_out),
                                2.5,
                                colors.accent.gamma_multiply(alpha),
                            );
                        }
                        if colors.skin == Skin::Machined {
                            machined_rim(&painter, c, r_out, step, angle, colors, alpha);
                        }

                        let track_width = TRACK_OUTSET - TRACK_INSET;
                        painter.circle_stroke(
                            c,
                            inner - track_width / 2.0,
                            Stroke::new(track_width, colors.sector_track.gamma_multiply(alpha)),
                        );
                    }
                }
                let angles = |i| {
                    let mid = mid_of(i);
                    mid - step / 2.0..=mid + step / 2.0
                };
                let pad_inner = r_in + gap / 2.0 - if porcelain { 2.0 } else { 0.0 };
                let pad_outer = if porcelain {
                    frame_radius
                } else {
                    r_out - FRUIT_PEEL_WIDTH - FRUIT_PITH_WIDTH + gap / 2.0
                };
                let mut plate_screws = Vec::new();
                if rounded_sectors {
                    let corner = if porcelain { 20.0 } else { 10.0 };
                    let pads: Vec<_> = (0..n)
                        .map(|i| Sector::rounded(c, pad_inner, pad_outer, angles(i), gap, corner))
                        .collect();
                    if porcelain {
                        for (i, pad) in pads.iter().enumerate() {
                            let shadow = mix(Color32::BLACK, colors.accent, strengths[i]);
                            for (width, opacity) in [(8.0, 0.02), (5.0, 0.03), (2.5, 0.04)] {
                                pad.soft_edge(
                                    &skin_painter,
                                    vec2(0.0, 2.5),
                                    width,
                                    shadow.gamma_multiply(opacity),
                                );
                            }
                        }
                    }
                    for (i, pad) in pads.iter().enumerate() {
                        let fill = mix(colors.sector_fill, colors.accent, strengths[i]);
                        pad.fill(&skin_painter, fill);
                        match colors.skin {
                            Skin::Pads => {
                                // Feather the pad silhouette in its own fill color.
                                pad.stroke(&skin_painter, Stroke::new(0.75_f32, fill));
                                pad.highlight_top(&skin_painter, 1.0 - strengths[i]);
                            }
                            Skin::Watermelon => {
                                let seed_radius = egui::lerp(
                                    pad_inner + gap / 2.0..=pad_outer - gap / 2.0,
                                    1.0 / 3.0,
                                );
                                paint_seeds(
                                    &skin_painter,
                                    c,
                                    seed_radius,
                                    mid_of(i),
                                    step,
                                    strengths[i],
                                );
                            }
                            Skin::Mandarin => {
                                pad.highlight(
                                    &skin_painter,
                                    c,
                                    Color32::WHITE.gamma_multiply(0.45),
                                );
                            }
                            _ => unreachable!("only rounded-sector skins draw rounded pads"),
                        }
                    }
                    if colors.skin == Skin::Mandarin {
                        paint_mandarin_leaf(&skin_painter, c, r_out);
                    }
                } else {
                    let sectors: Vec<_> = (0..n)
                        .map(|i| Sector::new(c, inner, outer, angles(i), gap))
                        .collect();
                    let (outline, highlight) = match colors.skin {
                        Skin::Bolted => (colors.sector_track, 0.12),
                        Skin::Glass => (colors.sector_line, 0.22),
                        _ => (colors.sector_line, 0.0),
                    };
                    for (i, sector) in sectors.iter().enumerate() {
                        let base = if colors.skin == Skin::Flat && hover_idx == Some(i) && i != sel
                        {
                            colors.hover
                        } else {
                            colors.sector_fill
                        };
                        let fill = mix(
                            base,
                            colors.accent,
                            colors.sector_selected_opacity * strengths[i],
                        );
                        sector.fill(&painter, fill.gamma_multiply(alpha));
                        if outline != Color32::TRANSPARENT {
                            sector.stroke(
                                &painter,
                                Stroke::new(1.0_f32, outline.gamma_multiply(alpha)),
                            );
                        }
                        if highlight > 0.0 {
                            Sector::new(c, inner + 1.0, outer - 1.0, angles(i), gap + 2.0).stroke(
                                &painter,
                                Stroke::new(1.0_f32, with_alpha(Color32::WHITE, highlight * alpha)),
                            );
                        }
                    }
                    if matches!(colors.skin, Skin::Flat | Skin::Neon) {
                        for (sector, strength) in sectors.iter().zip(strengths) {
                            if strength > 0.0 {
                                sector.glow(
                                    &painter,
                                    colors.accent,
                                    alpha * strength,
                                    colors.skin == Skin::Neon,
                                );
                            }
                        }
                    }
                    if colors.skin == Skin::Bolted {
                        let mut metal = painter.clone();
                        metal.multiply_opacity(alpha);
                        for i in 0..8 {
                            let d = egui::Vec2::angled(i as f32 * TAU / 8.0);
                            paint_screw(&metal, c + d * (r_out - 12.0), 3.2, colors);
                        }
                        for i in 0..n {
                            let radius = outer - 4.5;
                            let angle = mid_of(i) - step / 2.0 + (8.0 / radius).asin();
                            let center = c + egui::Vec2::angled(angle) * radius;
                            paint_screw(&metal, center, 2.4, colors);
                            plate_screws.push(Rect::from_center_size(center, vec2(5.6, 5.6)));
                        }
                        let radius = outer - 15.0;
                        let led = mid_of(sel) - step / 2.0 + (14.0 / radius).asin();
                        metal.circle_filled(
                            c + egui::Vec2::angled(led) * radius,
                            2.4,
                            Color32::from_rgb(0xFF, 0xD3, 0x4D),
                        );
                    }
                }

                let badge_radius = if porcelain {
                    pad_outer - 18.0
                } else {
                    outer - BADGE_INSET
                };
                let badge_clearance = if porcelain {
                    23.0
                } else {
                    BADGE_SIDE_CLEARANCE
                };
                let badge_side_angle = (badge_clearance / badge_radius).asin();
                let badges: Vec<_> = segs
                    .iter()
                    .enumerate()
                    .map(|(i, seg)| {
                        if matches!(seg.action, SegAction::Nothing) {
                            return None;
                        }
                        let angle = mid_of(i) + step / 2.0 - badge_side_angle;
                        let center = c + egui::Vec2::angled(angle) * badge_radius;
                        let strength = strengths[i];
                        let (color, edge) = if porcelain {
                            if strength >= 0.5 {
                                (colors.on_accent.gamma_multiply(0.85 * alpha), false)
                            } else {
                                (colors.dim.gamma_multiply(0.70 * alpha), false)
                            }
                        } else if rounded_sectors {
                            if show_shortcuts || strength >= 0.5 {
                                pad_text_color(colors, strength, alpha)
                            } else {
                                (
                                    mix(colors.dim, colors.text, strength).gamma_multiply(alpha),
                                    false,
                                )
                            }
                        } else if strength >= 0.5
                            && (colors.skin == Skin::Glass || colors.sector_selected_opacity == 1.0)
                        {
                            (colors.on_accent.gamma_multiply(alpha), false)
                        } else if show_shortcuts {
                            (colors.text.gamma_multiply(alpha), false)
                        } else {
                            (
                                mix(colors.text, colors.accent, strength)
                                    .gamma_multiply(alpha * egui::lerp(0.35..=1.0, strength)),
                                false,
                            )
                        };
                        let galley = painter.layout_no_wrap(
                            shortcut_digit(i).to_string(),
                            FontId::proportional(12.0),
                            color,
                        );
                        Some((
                            Rect::from_center_size(center, galley.size()),
                            galley,
                            color,
                            edge,
                        ))
                    })
                    .collect();

                let label_font = if colors.skin == Skin::Bolted {
                    FontId::monospace(13.0)
                } else if porcelain {
                    bold(13.0)
                } else if rounded_sectors {
                    bold(15.0)
                } else {
                    FontId::proportional(15.0)
                };
                let (label_inner, label_outer) = if porcelain {
                    (pad_inner + gap / 2.0, pad_outer - gap / 2.0)
                } else {
                    (inner, outer)
                };
                let half_height = ui.fonts(|fonts| fonts.row_height(&label_font)) / 2.0;
                let obstacles = badges
                    .iter()
                    .flatten()
                    .map(|(rect, _, _, _)| rect)
                    .chain(&plate_screws);
                for (i, seg) in segs.iter().enumerate() {
                    let mid = mid_of(i);
                    let offset = egui::Vec2::angled(mid) * ((label_outer + label_inner) / 2.0);
                    let center = c + offset;
                    let pill = colors.skin == Skin::Machined && i == sel;
                    let padding = if pill { vec2(6.0, 2.0) } else { vec2(0.0, 0.0) };
                    let half_height = half_height + padding.y;
                    let mut width = sector_label_width(
                        offset,
                        half_height,
                        label_inner,
                        label_outer,
                        mid,
                        step,
                        gap,
                    );
                    for obstacle in obstacles.clone() {
                        let obstacle = obstacle.expand(2.0);
                        if center.y + half_height > obstacle.top()
                            && center.y - half_height < obstacle.bottom()
                        {
                            let room =
                                (center.x - obstacle.center().x).abs() - obstacle.width() / 2.0;
                            width = width.min(2.0 * room);
                        }
                    }
                    let base_opacity = if hover_idx == Some(i) { 1.0 } else { 0.85 };
                    let (color, edge) = if rounded_sectors {
                        pad_text_color(colors, strengths[i], alpha)
                    } else if pill {
                        (colors.on_accent.gamma_multiply(alpha), false)
                    } else {
                        (
                            mix(colors.text, colors.sector_selected_text, strengths[i])
                                .gamma_multiply(
                                    alpha * egui::lerp(base_opacity..=1.0, strengths[i]),
                                ),
                            false,
                        )
                    };
                    let uppercase;
                    let text = if porcelain {
                        uppercase = seg.label.to_uppercase();
                        &uppercase
                    } else {
                        &seg.label
                    };
                    let label = elided(
                        ui,
                        text,
                        label_font.clone(),
                        color,
                        (width - 4.0 - 2.0 * padding.x).max(0.0),
                        1,
                    );
                    let label_rect = Rect::from_center_size(center, label.size());
                    if obstacles
                        .clone()
                        .any(|rect| rect.expand(1.0).intersects(label_rect.expand2(padding)))
                    {
                        continue;
                    }
                    if pill && !label.is_empty() {
                        painter.rect_filled(
                            label_rect.expand2(padding),
                            CornerRadius::same(12),
                            colors.accent.gamma_multiply(alpha),
                        );
                    }
                    let pos = label_rect.min;
                    if edge {
                        paint_pad_text_edge(&painter, pos, &label, alpha);
                    }
                    painter.galley(pos, label.clone(), color);
                    if !rounded_sectors {
                        // The bundled proportional face has one weight. Offset a second pass for emphasis.
                        painter.galley_with_override_text_color(
                            pos + vec2(0.45, 0.0),
                            label,
                            color.gamma_multiply(egui::lerp(0.25..=0.85, strengths[i])),
                        );
                    }
                }
                for (rect, badge, color, edge) in badges.into_iter().flatten() {
                    if edge {
                        paint_pad_text_edge(&painter, rect.min, &badge, alpha);
                    }
                    painter.galley(rect.min, badge, color);
                }

                let title_color = colors.text.gamma_multiply(alpha);
                if rounded_sectors {
                    paint_center_button(&skin_painter, c, r_in, colors, in_center);
                    let width = 0.8 * 2.0 * (r_in - CENTER_WELL_WIDTH);
                    let title = fit_center_name(ui, &seg.label, title_color, width);
                    let title_pos = c - title.size() / 2.0 - vec2(0.0, 7.0);
                    painter.galley(title_pos, title, title_color);
                } else {
                    let disc_edge = match colors.skin {
                        Skin::Bolted => colors.sector_track.gamma_multiply(alpha),
                        Skin::Glass => with_alpha(Color32::WHITE, 0.22 * alpha),
                        _ => colors.line.gamma_multiply(alpha),
                    };
                    painter.circle(
                        c,
                        r_in,
                        colors.wheel_disc.gamma_multiply(alpha),
                        Stroke::new(1.0_f32, disc_edge),
                    );
                    match colors.skin {
                        Skin::Machined => {
                            painter.circle_filled(
                                c + egui::Vec2::angled(angle) * (r_in - 4.0),
                                2.5,
                                colors.accent.gamma_multiply(alpha),
                            );
                        }
                        Skin::Bolted => {
                            painter.circle_stroke(
                                c,
                                r_in + 2.0,
                                Stroke::new(1.5_f32, colors.dim.gamma_multiply(0.75 * alpha)),
                            );
                        }
                        _ => {
                            painter.add(egui::Shape::line(
                                arc_points(
                                    c,
                                    r_in - 6.0,
                                    angle - CENTER_ARC_HALF_SPAN..=angle + CENTER_ARC_HALF_SPAN,
                                ),
                                Stroke::new(1.5_f32, colors.accent.gamma_multiply(0.50 * alpha)),
                            ));
                        }
                    }
                    let title_font = if colors.skin == Skin::Bolted {
                        FontId::monospace(20.0)
                    } else {
                        FontId::proportional(20.0)
                    };
                    let title = elided(ui, &seg.label, title_font, title_color, r_in * 1.55, 1);
                    let title_pos = c - title.size() / 2.0 - vec2(0.0, 7.0);
                    if colors.skin == Skin::Bolted {
                        painter.galley_with_override_text_color(
                            title_pos + vec2(1.0, 1.0),
                            title.clone(),
                            colors.accent_soft.gamma_multiply(alpha),
                        );
                        painter.galley(title_pos, title, title_color);
                    } else {
                        painter.galley(title_pos, title.clone(), title_color);
                        painter.galley_with_override_text_color(
                            title_pos + vec2(0.4, 0.0),
                            title,
                            title_color.gamma_multiply(0.25),
                        );
                    }
                }

                let count = match seg.action {
                    SegAction::Paste(_) => 1,
                    _ => seg
                        .items
                        .iter()
                        .filter(|item| !matches!(item.src, Src::Header(_)))
                        .count(),
                };
                let dim = colors.dim.gamma_multiply(alpha);
                painter.text(
                    c + vec2(0.0, 13.0),
                    Align2::CENTER_CENTER,
                    format!(
                        "{count} {}",
                        if count == 1 && !rounded_sectors {
                            "item"
                        } else {
                            "items"
                        }
                    ),
                    FontId::proportional(if rounded_sectors { 11.0 } else { 12.0 }),
                    dim,
                );

                let foot = if !at_root {
                    self.wheel_title()
                } else if pages > 1 {
                    format!("Page {}/{}", self.wheel.page.min(pages - 1) + 1, pages)
                } else {
                    String::new()
                };
                if !foot.is_empty() {
                    let g = elided(ui, &foot, FontId::proportional(10.0), dim, r_out * 1.45, 1);
                    painter.galley(
                        pos2(c.x - g.size().x / 2.0, c.y - r_out - g.size().y - 13.0),
                        g,
                        dim,
                    );
                }

                // ---- search bar + command cards beside the chosen piece ----
                let wheel_alpha = alpha;
                let alpha = card_alpha;
                let accent_soft = colors.wheel_selection(alpha);
                let single = !searching && matches!(segs[sel].action, SegAction::Paste(_));
                let content_height: f32 = items
                    .iter()
                    .map(|item| {
                        if matches!(item.src, Src::Header(_)) {
                            HEADER_ROW
                        } else {
                            ROW
                        }
                    })
                    .sum();
                let content_height =
                    content_height + items.len().saturating_sub(1) as f32 * ROW_GAP;
                let list_top = CARD_INSET + SEARCH_HEIGHT + 26.0;
                let wanted_height = if single {
                    card.height()
                } else {
                    (list_top + content_height + CARD_INSET).max(160.0)
                };
                let card = Rect::from_min_size(
                    card.min,
                    vec2(card.width(), wanted_height.min(card.height())),
                );
                if area.clicked() {
                    if let Some(h) = hover_idx {
                        clicked_seg = Some(h);
                    } else if in_center {
                        back = true;
                    } else if pointer.is_some_and(|p| !card.contains(p)) {
                        close = true;
                    }
                }
                let fruit_card = colors.list_pith.is_some();
                card_shadow(colors, &painter, card, CARD_RADIUS, alpha, 0.55);
                painter.rect_filled(
                    card,
                    CornerRadius::same(CARD_RADIUS),
                    with_alpha(colors.list_bg, alpha),
                );
                painter.rect_stroke(
                    card,
                    CornerRadius::same(CARD_RADIUS),
                    Stroke::new(
                        if fruit_card {
                            f32::from(CARD_PEEL_WIDTH)
                        } else {
                            1.0
                        },
                        with_alpha(colors.list_line, alpha),
                    ),
                    StrokeKind::Inside,
                );
                if let Some(pith) = colors.list_pith {
                    painter.rect_stroke(
                        card.shrink(f32::from(CARD_PEEL_WIDTH)),
                        CornerRadius::same(CARD_RADIUS - CARD_PEEL_WIDTH),
                        Stroke::new(2.0_f32, with_alpha(pith, alpha)),
                        StrokeKind::Inside,
                    );
                    if colors.skin == Skin::Mandarin {
                        paint_mandarin_card_pores(&painter, card, alpha);
                    }
                }
                paint_corner_screws(&painter, card, colors, alpha);

                let inner = card.shrink(CARD_INSET);
                let search_rect =
                    Rect::from_min_size(inner.min, vec2(inner.width(), SEARCH_HEIGHT));
                let search_id = super::wheel::search_id();
                let search_focused = ctx.memory(|m| m.has_focus(search_id));
                let copy_selected =
                    !prompt_open && super::wheel::take_wheel_copy(ctx, search_id, search_focused);
                let (search_edge, border_width) = if search_focused {
                    (colors.accent, 1.5_f32)
                } else if fruit_card || colors.skin == Skin::Neon {
                    (colors.accent, 1.0)
                } else {
                    (colors.list_line, 1.0)
                };
                painter.rect_filled(
                    search_rect,
                    CornerRadius::same(11),
                    with_alpha(colors.bg2, alpha),
                );
                painter.rect_stroke(
                    search_rect,
                    CornerRadius::same(11),
                    Stroke::new(border_width, with_alpha(search_edge, alpha)),
                    StrokeKind::Inside,
                );

                let (up, down, enter) = if !prompt_open && (searching || search_focused) {
                    ctx.input_mut(|i| {
                        (
                            i.consume_key(Modifiers::NONE, Key::ArrowUp),
                            i.consume_key(Modifiers::NONE, Key::ArrowDown),
                            i.consume_key(Modifiers::NONE, Key::Enter),
                        )
                    })
                } else {
                    (false, false, false)
                };
                let mut scroll_to_selection = reveal_row;
                ui.allocate_new_ui(
                    egui::UiBuilder::new().max_rect(search_rect.shrink2(vec2(10.0, 7.0))),
                    |ui| {
                        ui.set_opacity(alpha);
                        ui.horizontal(|ui| {
                            icon_label(
                                ui,
                                Icon::Search,
                                15.0,
                                if search_focused {
                                    colors.wheel_action_hover
                                } else {
                                    colors.dim
                                },
                            );
                            let pill_w = if cfg!(target_os = "macos") {
                                42.0
                            } else {
                                58.0
                            };
                            let w = (ui.available_width() - pill_w).max(60.0);
                            let r = ui.add(
                                TextEdit::singleline(&mut self.wheel_query)
                                    .id(search_id)
                                    .hint_text(
                                        RichText::new("Search commands or favorites…")
                                            .color(colors.dim),
                                    )
                                    .frame(false)
                                    .text_color(colors.text)
                                    .font(FontId::proportional(13.0))
                                    .desired_width(w),
                            );
                            if (r.clicked() || r.changed()) && !self.wheel.number_panel {
                                self.wheel.number_panel = true;
                                ctx.request_repaint();
                            }
                            if r.changed() {
                                ctx.request_repaint();
                                items = self.wheel_displayed_items(&segs[sel]);
                                searching = !self.wheel_query.trim().is_empty();
                                self.wheel.item = if searching {
                                    super::wheel::step_item(&items, None, 1)
                                } else {
                                    None
                                };
                                scroll_to_selection = searching;
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                Frame::NONE
                                    .fill(colors.list_bg)
                                    .stroke(Stroke::new(
                                        1.0_f32,
                                        if fruit_card {
                                            colors.row_line
                                        } else {
                                            colors.list_line
                                        },
                                    ))
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(Margin::symmetric(6, 2))
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new(key_label(Modifiers::COMMAND, "K"))
                                                .size(10.5)
                                                .color(colors.dim),
                                        );
                                    });
                            });
                        });
                    },
                );

                if searching {
                    if down || up {
                        let direction = if down { 1 } else { -1 };
                        self.wheel.item =
                            super::wheel::step_item(&items, self.wheel.item, direction);
                        scroll_to_selection = true;
                    }
                    if enter {
                        copy_row = self
                            .wheel
                            .item
                            .filter(|&row| row < items.len())
                            .or_else(|| super::wheel::step_item(&items, None, 1));
                    }
                }

                let header_y = search_rect.bottom() + 14.0;
                let single = !searching && matches!(segs[sel].action, SegAction::Paste(_));
                if copy_selected {
                    copy_row = self.wheel.item.filter(|&row| {
                        items
                            .get(row)
                            .is_some_and(|item| !matches!(item.src, Src::Header(_)))
                    });
                }
                let mut copy_single = single && (numbered_row == Some(0) || copy_selected);
                let command_count = items
                    .iter()
                    .filter(|item| !matches!(item.src, Src::Header(_)))
                    .count()
                    + usize::from(single);
                let count = if searching {
                    format!("{command_count} results")
                } else {
                    format!("{command_count} items")
                };
                let count = painter.layout_no_wrap(
                    count,
                    FontId::proportional(11.5),
                    with_alpha(colors.dim, alpha),
                );
                let count_x = inner.right() - count.size().x;
                let heading = if searching {
                    "Search results".to_owned()
                } else if single {
                    self.wheel_title()
                } else {
                    segs[sel].label.clone()
                };
                let heading = elided(
                    ui,
                    &heading,
                    FontId::proportional(15.0),
                    with_alpha(colors.text, alpha),
                    count_x - inner.left() - 10.0,
                    1,
                );
                let heading_color = with_alpha(colors.text, alpha);
                strong_galley(
                    &painter,
                    pos2(inner.left(), header_y - heading.size().y / 2.0),
                    heading,
                    heading_color,
                );
                painter.galley(
                    pos2(count_x, header_y - count.size().y / 2.0),
                    count,
                    with_alpha(colors.dim, alpha),
                );

                let list_rect =
                    Rect::from_min_max(pos2(inner.left(), card.top() + list_top), inner.max);
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(list_rect), |ui| {
                    ui.set_opacity(alpha);
                    if single {
                        let seg = &segs[sel];
                        Frame::NONE
                            .fill(colors.bg2)
                            .stroke(Stroke::new(
                                1.0_f32,
                                if fruit_card {
                                    colors.row_line
                                } else {
                                    colors.line
                                },
                            ))
                            .corner_radius(CornerRadius::same(12))
                            .inner_margin(Margin::same(12))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(&seg.label)
                                            .strong()
                                            .size(13.5)
                                            .color(colors.text),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let label = if show_panel_numbers {
                                            format!("{}  Copy", key_label(Modifiers::COMMAND, "1"))
                                        } else {
                                            "Copy".to_string()
                                        };
                                        if small_button(ui, &label).clicked() {
                                            copy_single = true;
                                        }
                                    });
                                });
                                ui.add_space(6.0);
                                Frame::NONE
                                    .fill(colors.command_bg)
                                    .corner_radius(CornerRadius::same(7))
                                    .inner_margin(Margin::same(8))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new(&seg.detail)
                                                .monospace()
                                                .size(11.5)
                                                .color(colors.command_text),
                                        );
                                    });
                            });
                    } else if items.is_empty() {
                        let empty = if searching {
                            "No matching items."
                        } else {
                            "No items yet."
                        };
                        let label_color = with_alpha(colors.dim, alpha);
                        let label = elided(
                            ui,
                            empty,
                            FontId::proportional(12.0),
                            label_color,
                            list_rect.width() - 20.0,
                            1,
                        );
                        painter.with_clip_rect(list_rect).galley(
                            list_rect.center() - label.size() / 2.0,
                            label,
                            label_color,
                        );
                    } else {
                        ui.set_clip_rect(ui.clip_rect().intersect(list_rect));
                        let mut scroll = ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .id_salt("wheel_cards");
                        if std::mem::take(&mut self.wheel.reset_card_scroll) {
                            scroll = scroll.vertical_scroll_offset(0.0);
                        }
                        scroll.show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            let mut visible_index = 0;
                            for (r, it) in items.iter().enumerate() {
                                if r > 0 {
                                    ui.add_space(ROW_GAP);
                                }
                                if let Src::Header(hgid) = it.src {
                                    let (hr, _) = ui.allocate_exact_size(
                                        vec2(ui.available_width(), HEADER_ROW),
                                        Sense::hover(),
                                    );
                                    let hp = ui.painter_at(hr);
                                    if drag_id.is_some()
                                        && pointer.is_some_and(|p| {
                                            hr.contains(p) && list_rect.contains(p)
                                        })
                                    {
                                        hp.rect_filled(
                                            hr,
                                            CornerRadius::same(6),
                                            with_alpha(colors.accent, 0.14 * alpha),
                                        );
                                        drop_to = Some((hgid, None));
                                    }
                                    let label_color = with_alpha(colors.wheel_action_hover, alpha);
                                    let g = elided(
                                        ui,
                                        &it.title,
                                        FontId::proportional(11.5),
                                        label_color,
                                        hr.width() - 8.0,
                                        1,
                                    );
                                    hp.galley(
                                        pos2(hr.left() + 4.0, hr.bottom() - g.size().y - 3.0),
                                        g,
                                        label_color,
                                    );
                                    hp.line_segment(
                                        [
                                            pos2(hr.left() + 4.0, hr.bottom() - 1.0),
                                            pos2(hr.right() - 4.0, hr.bottom() - 1.0),
                                        ],
                                        Stroke::new(1.0f32, with_alpha(colors.line, alpha)),
                                    );
                                    continue;
                                }
                                let (rr, resp) = ui.allocate_exact_size(
                                    vec2(ui.available_width(), ROW),
                                    Sense::click_and_drag(),
                                );
                                let visible = ui.clip_rect().contains_rect(rr);
                                let row_key = if visible && visible_index < SHORTCUT_NUMBERS.len() {
                                    let index = visible_index;
                                    visible_index += 1;
                                    Some(index)
                                } else {
                                    None
                                };
                                if row_key.is_some() && row_key == numbered_row {
                                    copy_row = Some(r);
                                }
                                if resp.drag_started() {
                                    self.wheel_drag = Some(it.src);
                                }
                                let hovered = pointer.is_some()
                                    && ui.rect_contains_pointer(rr)
                                    && drag_id.is_none();
                                if hovered
                                    && moved
                                    && !scroll_to_selection
                                    && !show_shortcuts
                                    && self.wheel.item != Some(r)
                                {
                                    self.wheel.item = Some(r);
                                    ctx.request_repaint();
                                }
                                let on = self.wheel.item == Some(r);
                                if on && scroll_to_selection && !visible {
                                    resp.scroll_to_me(None);
                                }
                                if resp.clicked() {
                                    paste_row = Some(r);
                                }
                                let p = ui.painter_at(rr);
                                if fruit_card || !on {
                                    let fill = if hovered {
                                        colors.row_hover
                                    } else {
                                        colors.row_bg
                                    };
                                    p.rect(
                                        rr,
                                        CornerRadius::same(10),
                                        with_alpha(fill, alpha),
                                        Stroke::new(1.0_f32, with_alpha(colors.row_line, alpha)),
                                        StrokeKind::Inside,
                                    );
                                }
                                if on {
                                    if !fruit_card {
                                        let face = rr.shrink2(vec2(0.0, 1.0));
                                        p.rect_filled(face, CornerRadius::same(7), accent_soft);
                                    }
                                    let bar = Rect::from_min_size(
                                        rr.min + vec2(2.0, 7.0),
                                        vec2(3.0, ROW - 14.0),
                                    );
                                    p.rect_filled(
                                        bar,
                                        CornerRadius::same(2),
                                        with_alpha(colors.accent, alpha),
                                    );
                                }
                                if let Src::Fav(fid) = it.src
                                    && drag_id.is_some()
                                    && drag_id != Some(it.src)
                                    && pointer
                                        .is_some_and(|p| rr.contains(p) && list_rect.contains(p))
                                    && let Some(favorite) =
                                        self.store.favorites.iter().find(|f| f.id == fid)
                                {
                                    drop_to = Some((favorite.group, Some(fid)));
                                    ui.painter().line_segment(
                                        [
                                            pos2(rr.left() + 6.0, rr.top() + 1.0),
                                            pos2(rr.right() - 6.0, rr.top() + 1.0),
                                        ],
                                        Stroke::new(2.5f32, with_alpha(colors.accent, alpha)),
                                    );
                                }

                                let mut text_right = rr.right() - 6.0;
                                let mut hovered_btn = false;
                                if on || hovered {
                                    let edit_tip = if matches!(it.src, Src::Clip(_)) {
                                        "Edit and add to favorites"
                                    } else {
                                        "Edit"
                                    };
                                    let armed = self.wheel_del_armed == Some(it.src);
                                    let delete_tip = if armed {
                                        "Click again to delete"
                                    } else {
                                        "Delete"
                                    };
                                    let danger = colors.danger;
                                    for (icon, tip, clicked, is_armed, tint) in [
                                        (
                                            Icon::Copy,
                                            "Copy",
                                            &mut copy_row,
                                            false,
                                            colors.wheel_action_hover,
                                        ),
                                        (
                                            Icon::Pencil,
                                            edit_tip,
                                            &mut edit_row,
                                            false,
                                            colors.wheel_action_hover,
                                        ),
                                        (Icon::Trash, delete_tip, &mut delete_row, armed, danger),
                                    ]
                                    .into_iter()
                                    .rev()
                                    {
                                        let rect = Rect::from_center_size(
                                            pos2(text_right - ROW_CONTROL / 2.0, rr.center().y),
                                            vec2(ROW_CONTROL, ROW_CONTROL),
                                        );
                                        let button = ui.interact(
                                            rect,
                                            resp.id.with(("action", icon)),
                                            Sense::click(),
                                        );
                                        if button.clicked() {
                                            *clicked = Some(r);
                                        }
                                        let color = if is_armed {
                                            p.rect_filled(
                                                rect,
                                                CornerRadius::same(7),
                                                with_alpha(danger, alpha),
                                            );
                                            Color32::WHITE
                                        } else if button.hovered() {
                                            p.rect_filled(
                                                rect,
                                                CornerRadius::same(7),
                                                with_alpha(colors.hover, alpha),
                                            );
                                            tint
                                        } else {
                                            colors.dim
                                        };
                                        paint_icon(
                                            &p,
                                            icon,
                                            Rect::from_center_size(rect.center(), vec2(14.0, 14.0)),
                                            with_alpha(color, alpha),
                                        );
                                        hovered_btn |= button.hovered();
                                        button.on_hover_text(tip);
                                        text_right = rect.left();
                                        if icon == Icon::Trash {
                                            text_right -= DELETE_ICON_GAP;
                                        }
                                    }
                                    text_right -= 4.0;
                                }

                                let row_digit =
                                    row_key.filter(|_| show_panel_numbers).map(shortcut_digit);
                                let inset = if let Some(digit) = row_digit {
                                    let badge = key_label(Modifiers::COMMAND, &digit.to_string());
                                    let w = shortcut_badge(
                                        colors,
                                        &p,
                                        rr.left() + 8.0,
                                        rr.center().y,
                                        &badge,
                                        alpha,
                                    );
                                    (w + 13.0).max(38.0)
                                } else {
                                    9.0
                                };
                                let command_left = rr.left() + inset;
                                let title_color = with_alpha(colors.dim, alpha);
                                let title_left = command_left + 6.0;
                                let title = elided(
                                    ui,
                                    &it.title,
                                    FontId::proportional(11.5),
                                    title_color,
                                    (text_right - title_left).max(1.0),
                                    1,
                                );
                                p.galley(pos2(title_left, rr.top() + 3.0), title, title_color);

                                let command = Rect::from_min_max(
                                    pos2(command_left, rr.top() + 19.0),
                                    pos2(text_right, rr.bottom() - 3.0),
                                );
                                if on {
                                    p.rect_filled(
                                        command,
                                        CornerRadius::same(5),
                                        with_alpha(colors.command_bg, alpha),
                                    );
                                }
                                let command_color = with_alpha(
                                    if on { colors.command_text } else { colors.text },
                                    alpha,
                                );
                                let cg = elided(
                                    ui,
                                    &it.detail,
                                    FontId::monospace(12.0),
                                    command_color,
                                    (command.width() - 12.0).max(1.0),
                                    1,
                                );
                                let command_y = command.center().y - cg.size().y / 2.0;
                                let truncated = cg.elided;
                                p.galley(pos2(command.left() + 6.0, command_y), cg, command_color);
                                // Keep short commands visible and reveal longer ones only from their preview.
                                if !hovered_btn
                                    && !resp.is_pointer_button_down_on()
                                    && drag_id.is_none()
                                    && !show_shortcuts
                                    && let Some(Content::Text { text }) =
                                        self.source_content(it.src)
                                    && (text != &it.detail || truncated)
                                {
                                    let preview = ui.interact(
                                        command,
                                        resp.id.with("command_preview"),
                                        Sense::hover(),
                                    );
                                    preview.on_hover_ui(|ui| {
                                        ui.set_max_width(480.0);
                                        ui.label(RichText::new(text).monospace().size(11.5));
                                    });
                                }
                            }
                        });
                    }
                });
                if copy_single && let SegAction::Paste(source) = segs[sel].action {
                    single_copy = Some(source);
                }

                // ---- key hints under the wheel ----
                let alpha = wheel_alpha;
                let cmd = key_label(Modifiers::COMMAND, "");
                let cmd_k = key_label(Modifiers::COMMAND, "K");
                let cmd_j = key_label(Modifiers::COMMAND, "J");
                let enter_copy = key_label(Modifiers::NONE, "↵");
                let enter_paste = key_label(Modifiers::NONE, "↩");
                let hint = if show_panel_numbers {
                    format!("{cmd} + number Copy   Esc Wheel")
                } else if show_ring_numbers && pages > 1 {
                    format!("{cmd} + number Segment   {cmd_j} Next page")
                } else if show_ring_numbers {
                    format!("{cmd} + number Segment")
                } else if searching {
                    format!("↑ ↓ Select  {enter_copy} Copy  Esc Clear")
                } else {
                    match (self.wheel.level, self.wheel.item.is_some()) {
                        (Level::Root, false) => {
                            format!("⬅ ➡ Select  {cmd_k} Search  1–9 Group  Esc Close")
                        }
                        (Level::Root, true) => {
                            format!("⬆ ⬇ Select  {enter_paste} Paste  {cmd_k} Search  Esc Back")
                        }
                        _ => format!("⬅ ➡ Select  {enter_paste} Paste  1–9 Quick select  Esc Back"),
                    }
                };
                let g = painter.layout_no_wrap(
                    hint,
                    FontId::proportional(10.5),
                    with_alpha(colors.dim, alpha),
                );
                let pr = Rect::from_center_size(
                    pos2(c.x, c.y + R_OUT + 26.0),
                    g.size() + vec2(22.0, 12.0),
                );
                card_shadow(colors, &painter, pr, 12, alpha, 0.25);
                painter.rect_filled(pr, CornerRadius::same(12), with_alpha(colors.bg2, alpha));
                painter.rect_stroke(
                    pr,
                    CornerRadius::same(12),
                    Stroke::new(1.0f32, with_alpha(colors.line, alpha)),
                    StrokeKind::Inside,
                );
                painter.galley(
                    pr.center() - g.size() / 2.0,
                    g,
                    with_alpha(colors.dim, alpha),
                );

                // Pin: keeps the wheel open when another app (screenshot tool, etc.) takes focus.
                let pin_rect = Rect::from_center_size(
                    pos2(pr.right() + 24.0, pr.center().y),
                    vec2(30.0, 30.0),
                );
                let pin_resp = ui.interact(pin_rect, Id::new("wheel_pin"), Sense::click());
                if pin_resp.clicked() {
                    self.pinned = !self.pinned;
                }
                let (pfill, pcol) = if self.pinned {
                    (colors.accent, colors.on_accent)
                } else if pin_resp.hovered() {
                    (colors.bg2, colors.text)
                } else {
                    (colors.bg2, colors.dim)
                };
                card_shadow(colors, &painter, pin_rect, 15, alpha, 0.25);
                painter.rect_filled(pin_rect, CornerRadius::same(15), with_alpha(pfill, alpha));
                painter.rect_stroke(
                    pin_rect,
                    CornerRadius::same(15),
                    Stroke::new(2.0_f32, with_alpha(colors.accent, alpha)),
                    StrokeKind::Inside,
                );
                paint_icon(
                    &painter,
                    Icon::Pin,
                    Rect::from_center_size(pin_rect.center(), vec2(15.0, 15.0)),
                    with_alpha(pcol, alpha),
                );
                pin_resp.on_hover_text("Pin the wheel to keep it open when switching apps");
            });

        if let Some(fav) = self.wheel_drag {
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
            if let Some(p) = ctx.input(|i| i.pointer.hover_pos()) {
                let title = match fav {
                    super::wheel::Src::Fav(id) => self
                        .store
                        .favorites
                        .iter()
                        .find(|f| f.id == id)
                        .map(|f| f.title.clone()),
                    super::wheel::Src::Clip(id) => self
                        .store
                        .history
                        .iter()
                        .find(|c| c.id == id)
                        .map(|c| c.content.preview(28)),
                    super::wheel::Src::Header(_) => None,
                }
                .unwrap_or_default();
                let lp = ctx.layer_painter(egui::LayerId::new(
                    egui::Order::Tooltip,
                    Id::new("wheel_drag_ghost"),
                ));
                let g = lp.layout_no_wrap(title, FontId::proportional(12.0), colors.on_accent);
                let r = Rect::from_min_size(p + vec2(12.0, 8.0), g.size() + vec2(18.0, 10.0));
                lp.rect_filled(r, CornerRadius::same(8), colors.accent);
                lp.galley(r.min + vec2(9.0, 5.0), g, colors.on_accent);
            }
            if released && let Some((group, before)) = drop_to.or(slice_drop.map(|g| (g, None))) {
                self.wheel_drop(fav, group, before);
            }
            if released || !ctx.input(|i| i.pointer.any_down()) {
                self.wheel_drag = None;
            }
        }

        if let Some(item) = copy_row.and_then(|r| items.get(r)) {
            self.copy_wheel(item.src);
        } else if let Some(source) = single_copy {
            self.copy_wheel(source);
        } else if let Some(item) = edit_row.and_then(|r| items.get(r)) {
            self.wheel_edit_row(ctx, item.src);
        } else if let Some(item) = delete_row.and_then(|r| items.get(r)) {
            self.wheel_delete_row(item.src, true);
        } else if let Some(r) = paste_row {
            if let Some(item) = items.get(r) {
                self.paste_wheel(item.src);
            }
        } else if let Some(i) = clicked_seg {
            self.wheel.sel = i;
            self.wheel_activate(ctx, i);
        } else if back {
            self.wheel_back(ctx);
        } else if close {
            self.hide();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn center_name_shrinks_before_eliding() {
        let ctx = egui::Context::default();
        setup_style(&ctx);
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let color = Color32::BLACK;
                let width = 0.8 * 2.0 * (R_IN - CENTER_WELL_WIDTH);
                let short = fit_center_name(ui, "Notes", color, width);
                assert_eq!(short.job.sections[0].format.font_id, bold(15.0));
                assert_eq!(short.text(), "NOTES");
                assert!(!short.elided);

                let name = "International project notes";
                let full_size = fit_center_name(ui, name, color, f32::INFINITY);
                let mut job = (*full_size.job).clone();
                job.sections[0].format.font_id = bold(14.0);
                let width_at_14 = ui.fonts(|fonts| fonts.layout_job(job).size().x);
                let shrunk = fit_center_name(ui, name, color, width_at_14);
                assert_eq!(shrunk.job.sections[0].format.font_id, bold(14.0));
                assert!(!shrunk.elided);

                let elided = fit_center_name(ui, name, color, width);
                assert_eq!(elided.job.sections[0].format.font_id, bold(11.0));
                assert!(elided.elided);
                assert!(elided.size().x <= width);
                assert_eq!(elided.rows[0].glyphs.last().unwrap().chr, '…');
            });
        });
    }
}
