//! Drawing primitives for the wheel and its card.

use super::theme::Palette;
use super::*;
use egui::emath::GuiRounding;

pub(super) const SECTOR_GAP: f32 = 10.0;
const ARC_SAMPLE_LENGTH: f32 = 2.0;

pub(super) fn arc_points(
    center: Pos2,
    radius: f32,
    angles: std::ops::RangeInclusive<f32>,
) -> Vec<Pos2> {
    let samples =
        (((angles.end() - angles.start()) * radius / ARC_SAMPLE_LENGTH).ceil() as usize).max(1);
    (0..=samples)
        .map(|i| {
            center
                + egui::Vec2::angled(egui::lerp(angles.clone(), i as f32 / samples as f32)) * radius
        })
        .collect()
}

pub(super) struct Sector {
    outer: Vec<Pos2>,
    inner: Vec<Pos2>,
}

impl Sector {
    pub(super) fn new(
        center: Pos2,
        inner: f32,
        outer: f32,
        angles: std::ops::RangeInclusive<f32>,
        gap: f32,
    ) -> Self {
        // Intersect both circles with the same offset lines. Each neighbor owns half the gap.
        let (start, end) = angles.into_inner();
        let offset = |radius: f32| (gap / (2.0 * radius)).asin();
        let inside = offset(inner);
        let outside = offset(outer);
        let outer = arc_points(center, outer, start + outside..=end - outside);
        let samples = outer.len() - 1;
        let inner = (0..=samples)
            .map(|i| {
                let angle = egui::lerp(start + inside..=end - inside, i as f32 / samples as f32);
                center + egui::Vec2::angled(angle) * inner
            })
            .collect();
        Self { outer, inner }
    }

    pub(super) fn fill(&self, painter: &egui::Painter, color: Color32) {
        self.fill_with(painter, |_| color);
    }

    pub(super) fn rounded(
        center: Pos2,
        inner: f32,
        outer: f32,
        angles: std::ops::RangeInclusive<f32>,
        gap: f32,
        corner: f32,
    ) -> Self {
        let inset = gap / 2.0;
        let inner = inner + inset;
        let outer = outer - inset;
        let (start, end) = angles.into_inner();
        let half_span = (end - start) / 2.0;
        let half_width = inner * half_span.min(PI / 2.0).sin() - inset;
        let corner = corner.min((outer - inner) / 2.0).min(half_width);
        let samples = ((end - start) * outer / ARC_SAMPLE_LENGTH).ceil() as usize;

        // Each fillet center is tangent to an inset side and an inset circle.
        let edge = |radius: f32, sign: f32| {
            let center_radius = radius - sign * corner;
            let turn = ((inset + corner) / center_radius).asin();
            let tangent = start + turn;
            let fillet_center = center + egui::Vec2::angled(tangent) * center_radius;
            let circle_normal = if sign > 0.0 { tangent } else { tangent - PI };
            let first = (0..=10).map(|i| {
                let angle = egui::lerp(start - PI / 2.0..=circle_normal, i as f32 / 10.0);
                fillet_center + egui::Vec2::angled(angle) * corner
            });
            let axis = egui::Vec2::angled(start + half_span);
            let last = first.clone().rev().map(|point| {
                let delta = point - center;
                center + (2.0 * delta.dot(axis) * axis - delta)
            });
            let arc = (1..samples).map(|i| {
                let angle = egui::lerp(tangent..=end - turn, i as f32 / samples as f32);
                center + egui::Vec2::angled(angle) * radius
            });
            first.chain(arc).chain(last).collect()
        };
        Self {
            outer: edge(outer, 1.0),
            inner: edge(inner, -1.0),
        }
    }

    pub(super) fn fill_vertical(&self, painter: &egui::Painter, top: Color32, bottom: Color32) {
        let (min, max) = self
            .outer
            .iter()
            .chain(&self.inner)
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(min, max), point| {
                (min.min(point.y), max.max(point.y))
            });
        self.fill_with(painter, |point| {
            mix(top, bottom, (point.y - min) / (max - min))
        });
    }

    fn fill_with(&self, painter: &egui::Painter, color_at: impl Fn(Pos2) -> Color32) {
        // The annular sector is concave. Tessellate it as a strip of quads.
        let mut mesh = egui::Mesh::default();
        for (&outer, &inner) in self.outer.iter().zip(&self.inner) {
            mesh.colored_vertex(outer, color_at(outer));
            mesh.colored_vertex(inner, color_at(inner));
        }
        for i in (0..mesh.vertices.len() as u32 - 2).step_by(2) {
            mesh.add_triangle(i, i + 2, i + 1);
            mesh.add_triangle(i + 1, i + 2, i + 3);
        }
        painter.add(egui::Shape::mesh(mesh));
    }

    fn outline(&self) -> Vec<Pos2> {
        self.outer
            .iter()
            .chain(self.inner.iter().rev())
            .copied()
            .collect()
    }

    pub(super) fn stroke(&self, painter: &egui::Painter, stroke: Stroke) {
        painter.add(egui::Shape::closed_line(self.outline(), stroke));
    }

    pub(super) fn highlight(&self, painter: &egui::Painter, center: Pos2, color: Color32) {
        let points = self.outer[3..self.outer.len() - 3]
            .iter()
            .map(|&point| point - (point - center).normalized())
            .collect();
        painter.add(egui::Shape::line(points, Stroke::new(1.0_f32, color)));
    }

    pub(super) fn highlight_top(&self, painter: &egui::Painter, opacity: f32) {
        let outline = self.outline();
        let count = outline.len();
        let mut mesh = egui::Mesh::default();
        for (i, &point) in outline.iter().enumerate() {
            let prev = outline[(i + count - 1) % count];
            let next = outline[(i + 1) % count];
            let tangent = ((point - prev).normalized() + (next - point).normalized()).normalized();
            let outward = vec2(tangent.y, -tangent.x);
            let white = Color32::WHITE.gamma_multiply((-outward.y).max(0.0) * opacity);
            mesh.colored_vertex(point - outward * 0.5, white);
            mesh.colored_vertex(point - outward * 1.5, white);
            let a = 2 * i as u32;
            let b = 2 * ((i + 1) % count) as u32;
            mesh.add_triangle(a, b, a + 1);
            mesh.add_triangle(a + 1, b, b + 1);
        }
        painter.add(egui::Shape::mesh(mesh));
    }

    pub(super) fn soft_edge(
        &self,
        painter: &egui::Painter,
        offset: egui::Vec2,
        width: f32,
        color: Color32,
    ) {
        let outline = self
            .outline()
            .into_iter()
            .map(|point| point + offset)
            .collect::<Vec<_>>();
        let mut path = egui::epaint::tessellator::Path::default();
        path.add_line_loop(&outline);
        let mut mesh = egui::Mesh::default();
        path.stroke_closed(width, &Stroke::new(width, color).into(), &mut mesh);
        painter.add(egui::Shape::mesh(mesh));
    }

    pub(super) fn glow(&self, painter: &egui::Painter, accent: Color32, opacity: f32, neon: bool) {
        let outline = self.outline();
        let mut path = egui::epaint::tessellator::Path::default();
        path.add_line_loop(&outline);

        // Feather the two halo strokes into their surroundings before painting the crisp edge.
        let mut halo = egui::Mesh::default();
        let alphas = if neon { [55, 120] } else { [30, 70] };
        for (width, alpha) in [12.0_f32, 6.0].into_iter().zip(alphas) {
            let color = accent.gamma_multiply_u8(alpha).gamma_multiply(opacity);
            path.stroke_closed(width / 2.0, &Stroke::new(width, color).into(), &mut halo);
        }
        painter.add(egui::Shape::mesh(halo));
        painter.add(egui::Shape::closed_line(
            outline,
            Stroke::new(
                if neon { 2.0 } else { 2.5_f32 },
                accent.gamma_multiply(opacity),
            ),
        ));
    }
}

/// Limit a centered, horizontal label to the arcs and straight sides around it.
pub(super) fn sector_label_width(
    offset: egui::Vec2,
    half_height: f32,
    inner: f32,
    outer: f32,
    mid: f32,
    step: f32,
    gap: f32,
) -> f32 {
    let x_at = |radius: f32, y: f32| (radius.powi(2) - y.powi(2)).max(0.0).sqrt();
    let edge = x_at(outer, offset.y.abs() + half_height);
    let hole = x_at(inner, (offset.y.abs() - half_height).max(0.0));
    let mut half_width = edge - offset.x.abs();
    if hole > 0.0 {
        half_width = half_width.min(offset.x.abs() - hole);
    }
    if step <= PI {
        let first = mid - step / 2.0;
        let last = mid + step / 2.0;
        for normal in [
            vec2(-first.sin(), first.cos()),
            vec2(last.sin(), -last.cos()),
        ] {
            if normal.x.abs() > 0.001 {
                let room = normal.dot(offset) - normal.y.abs() * half_height - gap / 2.0;
                half_width = half_width.min(room / normal.x.abs());
            }
        }
    }
    2.0 * half_width
}

pub(super) fn paint_screw(painter: &egui::Painter, center: Pos2, radius: f32, colors: &Palette) {
    painter.circle(
        center,
        radius,
        colors.command_bg,
        Stroke::new(0.8_f32, mix(colors.line, colors.dim, 0.35)),
    );
    let slot = vec2(1.0, 1.0) * (radius * 0.4);
    painter.line_segment(
        [center - slot, center + slot],
        Stroke::new(0.9_f32, colors.dim),
    );
}

pub(super) fn paint_corner_screws(
    painter: &egui::Painter,
    card: Rect,
    colors: &Palette,
    alpha: f32,
) {
    if colors.corner_screws {
        let mut painter = painter.clone();
        painter.multiply_opacity(alpha);
        let corners = card.shrink(9.5);
        for center in [
            corners.left_top(),
            corners.right_top(),
            corners.left_bottom(),
            corners.right_bottom(),
        ] {
            paint_screw(&painter, center, 3.0, colors);
        }
    }
}

/// A soft drop shadow under a rounded card.
pub(super) fn card_shadow(
    colors: &Palette,
    p: &egui::Painter,
    r: Rect,
    radius: u8,
    alpha: f32,
    light_strength: f32,
) {
    let shadow = egui::epaint::Shadow {
        offset: [0, 8],
        blur: 28,
        spread: 0,
        color: with_alpha(
            colors.card_shadow,
            if colors.dark_mode {
                alpha
            } else {
                alpha * light_strength
            },
        ),
    };
    let mut shape = shadow.as_shape(r, CornerRadius::same(radius));
    // epaint's inward feather nearly collapses the fill when the blur reaches the
    // short side. Leave room for the inner contour after pixel rounding.
    let short_side = shape
        .rect
        .round_to_pixels(p.pixels_per_point())
        .size()
        .min_elem();
    shape.blur_width = shape.blur_width.min((short_side - 2.0).max(0.0));
    p.add(shape);
}

/// Text drawn twice, a hair apart, so it reads as semi-bold.
pub(super) fn strong_galley(p: &egui::Painter, pos: Pos2, g: Arc<egui::Galley>, color: Color32) {
    p.galley(pos, g.clone(), color);
    p.galley(pos + vec2(0.55, 0.0), g, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sector_sides_keep_the_skin_gap_at_both_radii() {
        let center = pos2(0.0, 0.0);
        for gap in [0.0, 5.0, 6.0, SECTOR_GAP] {
            for n in 1..=PER_PAGE {
                let step = TAU / n as f32;
                let left = Sector::new(center, 78.0, 137.0, -step..=0.0, gap);
                let right = Sector::new(center, 78.0, 137.0, 0.0..=step, gap);
                for (a, b) in [
                    (left.outer.last().unwrap(), &right.outer[0]),
                    (left.inner.last().unwrap(), &right.inner[0]),
                ] {
                    assert!((a.x - b.x).abs() < 0.001);
                    assert!((b.y - a.y - gap).abs() < 0.001);
                }
            }
        }
    }

    #[test]
    fn rounded_pad_outline_stays_inside_its_sector() {
        let center = pos2(71.0, 115.0);
        let inner = 54.0;
        let outer = 139.0;
        for (gap, corner) in [(3.0, 10.0), (5.0, 10.0), (7.0, 10.0), (10.0, 20.0)] {
            for count in 1..=PER_PAGE {
                let step = TAU / count as f32;
                let start = -PI / 2.0 - step / 2.0;
                let pad = Sector::rounded(center, inner, outer, start..=start + step, gap, corner);
                let outline = pad.outline();
                for (&a, &b) in outline.iter().zip(outline.iter().cycle().skip(1)) {
                    for p in [a, a.lerp(b, 0.5)] {
                        let delta = p - center;
                        let radius = delta.length();
                        let angle = (delta.angle() - start).rem_euclid(TAU);
                        assert!(radius > inner && radius < outer, "radius {radius}");
                        assert!(angle > 0.0 && angle < step, "angle {angle}, step {step}");
                    }
                }
            }
        }
    }
}
