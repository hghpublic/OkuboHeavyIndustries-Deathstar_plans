use eframe::egui::{Color32, Painter, Pos2, Rect, Stroke, Vec2};

use crate::deathstar::ClipRect;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Primitive {
    Point(Pos2),
    Line(Pos2, Pos2),
    Rectangle {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawCommand {
    pub primitive: Primitive,
    pub clip: ClipRect,
}

pub fn paint_wireframe(painter: &Painter, canvas: Rect, scale: f32, commands: &[DrawCommand]) {
    let position = |x: f32, y: f32| canvas.min + Vec2::new(x, y) * scale;
    painter.rect_filled(canvas, 0.0, Color32::BLACK);
    for command in commands {
        let clip = command.clip;
        if clip.left > clip.right || clip.top > clip.bottom {
            continue;
        }

        let painter = painter.with_clip_rect(canvas.intersect(Rect::from_min_max(
            position(clip.left as f32, clip.top as f32),
            position(clip.right as f32 + 1.0, clip.bottom as f32 + 1.0),
        )));
        let point = |point: Pos2| -> Pos2 { position(point.x + 0.5, point.y + 0.5) };
        match command.primitive {
            Primitive::Point(p) => {
                painter.circle_filled(point(p), 0.75, Color32::WHITE);
            }
            Primitive::Line(start, end) => {
                painter.line_segment([point(start), point(end)], Stroke::new(1.0, Color32::WHITE));
            }
            Primitive::Rectangle {
                x,
                y,
                width,
                height,
            } => {
                if width > 0.0 && height > 0.0 {
                    painter.rect_filled(
                        Rect::from_min_size(position(x, y), Vec2::new(width, height) * scale),
                        0.0,
                        Color32::WHITE,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaled_lines_keep_fractional_positions_and_display_sized_strokes() {
        for scale in [2.5, 10.0] {
            let context = eframe::egui::Context::default();
            let canvas = Rect::from_min_size(Pos2::ZERO, Vec2::new(128.0, 64.0) * scale);
            let mut output = context.run_ui(eframe::egui::RawInput::default(), |ui| {
                paint_wireframe(
                    ui.painter(),
                    canvas,
                    scale,
                    &[DrawCommand {
                        primitive: Primitive::Line(Pos2::new(30.25, 10.5), Pos2::new(60.75, 20.25)),
                        clip: crate::deathstar::SPHERE_CLIP_RECT,
                    }],
                );
            });
            output.textures_delta.clear();
            let (points, stroke) = output
                .shapes
                .iter()
                .find_map(|shape| {
                    if let eframe::egui::Shape::LineSegment { points, stroke } = shape.shape {
                        Some((points, stroke))
                    } else {
                        None
                    }
                })
                .expect("wireframe line must be painted");
            assert_eq!(points[0], Pos2::new(30.75 * scale, 11.0 * scale));
            assert_eq!(points[1], Pos2::new(61.25 * scale, 20.75 * scale));
            assert_eq!(stroke.width, 1.0);
        }
    }
}
