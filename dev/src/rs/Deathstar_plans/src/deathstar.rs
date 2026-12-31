#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vertex3 {
    pub x: i16,
    pub y: i16,
    pub z: i16,
}

// Vertex coordinates are transcribed from the immutable deathstar.h source.
#[rustfmt::skip]
pub const VERTICES: [Vertex3; 210] = [
    Vertex3 { x: 9, y: 0, z: 30 },
    Vertex3 { x: 18, y: 0, z: 25 },
    Vertex3 { x: 25, y: 0, z: 18 },
    Vertex3 { x: 30, y: 0, z: 9 },
    Vertex3 { x: 32, y: 0, z: 0 },
    Vertex3 { x: 30, y: 0, z: -9 },
    Vertex3 { x: 25, y: 0, z: -18 },
    Vertex3 { x: 18, y: 0, z: -25 },
    Vertex3 { x: 9, y: 0, z: -30 },
    Vertex3 { x: 9, y: 3, z: 30 },
    Vertex3 { x: 17, y: 5, z: 25 },
    Vertex3 { x: 24, y: 7, z: 18 },
    Vertex3 { x: 28, y: 9, z: 9 },
    Vertex3 { x: 30, y: 9, z: 0 },
    Vertex3 { x: 28, y: 9, z: -9 },
    Vertex3 { x: 24, y: 8, z: -18 },
    Vertex3 { x: 17, y: 5, z: -25 },
    Vertex3 { x: 9, y: 3, z: -30 },
    Vertex3 { x: 7, y: 5, z: 30 },
    Vertex3 { x: 15, y: 11, z: 25 },
    Vertex3 { x: 20, y: 15, z: 18 },
    Vertex3 { x: 24, y: 17, z: 9 },
    Vertex3 { x: 25, y: 18, z: 0 },
    Vertex3 { x: 24, y: 17, z: -9 },
    Vertex3 { x: 20, y: 15, z: -18 },
    Vertex3 { x: 15, y: 11, z: -25 },
    Vertex3 { x: 8, y: 5, z: -30 },
    Vertex3 { x: 5, y: 7, z: 30 },
    Vertex3 { x: 11, y: 15, z: 25 },
    Vertex3 { x: 15, y: 20, z: 18 },
    Vertex3 { x: 17, y: 24, z: 9 },
    Vertex3 { x: 18, y: 25, z: 0 },
    Vertex3 { x: 17, y: 24, z: -9 },
    Vertex3 { x: 15, y: 20, z: -18 },
    Vertex3 { x: 11, y: 15, z: -25 },
    Vertex3 { x: 5, y: 8, z: -30 },
    Vertex3 { x: 3, y: 9, z: 30 },
    Vertex3 { x: 5, y: 17, z: 25 },
    Vertex3 { x: 8, y: 24, z: 18 },
    Vertex3 { x: 9, y: 28, z: 9 },
    Vertex3 { x: 15, y: 28, z: 0 },
    Vertex3 { x: 9, y: 28, z: -9 },
    Vertex3 { x: 8, y: 24, z: -18 },
    Vertex3 { x: 5, y: 17, z: -25 },
    Vertex3 { x: 3, y: 9, z: -30 },
    Vertex3 { x: 0, y: 9, z: 30 },
    Vertex3 { x: 0, y: 18, z: 25 },
    Vertex3 { x: 0, y: 25, z: 18 },
    Vertex3 { x: 0, y: 30, z: 9 },
    Vertex3 { x: 9, y: 30, z: 0 },
    Vertex3 { x: 0, y: 30, z: -9 },
    Vertex3 { x: 0, y: 25, z: -18 },
    Vertex3 { x: 0, y: 18, z: -25 },
    Vertex3 { x: 0, y: 9, z: -30 },
    Vertex3 { x: -3, y: 9, z: 30 },
    Vertex3 { x: -5, y: 17, z: 25 },
    Vertex3 { x: -7, y: 24, z: 18 },
    Vertex3 { x: -9, y: 28, z: 9 },
    Vertex3 { x: -15, y: 28, z: 0 },
    Vertex3 { x: -9, y: 28, z: -9 },
    Vertex3 { x: -7, y: 24, z: -18 },
    Vertex3 { x: -5, y: 17, z: -25 },
    Vertex3 { x: -3, y: 9, z: -30 },
    Vertex3 { x: -5, y: 8, z: 30 },
    Vertex3 { x: -11, y: 15, z: 25 },
    Vertex3 { x: -15, y: 20, z: 18 },
    Vertex3 { x: -17, y: 24, z: 9 },
    Vertex3 { x: -18, y: 25, z: 0 },
    Vertex3 { x: -17, y: 24, z: -9 },
    Vertex3 { x: -15, y: 20, z: -18 },
    Vertex3 { x: -11, y: 15, z: -25 },
    Vertex3 { x: -5, y: 8, z: -30 },
    Vertex3 { x: -7, y: 5, z: 30 },
    Vertex3 { x: -15, y: 11, z: 25 },
    Vertex3 { x: -20, y: 15, z: 18 },
    Vertex3 { x: -24, y: 17, z: 9 },
    Vertex3 { x: -25, y: 18, z: 0 },
    Vertex3 { x: -24, y: 17, z: -9 },
    Vertex3 { x: -20, y: 15, z: -18 },
    Vertex3 { x: -15, y: 11, z: -25 },
    Vertex3 { x: -8, y: 5, z: -30 },
    Vertex3 { x: -9, y: 3, z: 30 },
    Vertex3 { x: -17, y: 5, z: 25 },
    Vertex3 { x: -24, y: 8, z: 18 },
    Vertex3 { x: -28, y: 9, z: 9 },
    Vertex3 { x: -30, y: 9, z: 0 },
    Vertex3 { x: -28, y: 9, z: -9 },
    Vertex3 { x: -24, y: 8, z: -18 },
    Vertex3 { x: -17, y: 5, z: -25 },
    Vertex3 { x: -9, y: 3, z: -30 },
    Vertex3 { x: -9, y: 0, z: 30 },
    Vertex3 { x: -18, y: 0, z: 25 },
    Vertex3 { x: -25, y: 0, z: 18 },
    Vertex3 { x: -30, y: 0, z: 9 },
    Vertex3 { x: -32, y: 0, z: 0 },
    Vertex3 { x: -30, y: 0, z: -9 },
    Vertex3 { x: -25, y: 0, z: -18 },
    Vertex3 { x: -18, y: 0, z: -25 },
    Vertex3 { x: -9, y: 0, z: -30 },
    Vertex3 { x: -9, y: -3, z: 30 },
    Vertex3 { x: -17, y: -5, z: 25 },
    Vertex3 { x: -24, y: -7, z: 18 },
    Vertex3 { x: -28, y: -9, z: 9 },
    Vertex3 { x: -30, y: -9, z: 0 },
    Vertex3 { x: -28, y: -9, z: -9 },
    Vertex3 { x: -24, y: -7, z: -18 },
    Vertex3 { x: -17, y: -5, z: -25 },
    Vertex3 { x: -9, y: -3, z: -30 },
    Vertex3 { x: -8, y: -5, z: 30 },
    Vertex3 { x: -15, y: -11, z: 25 },
    Vertex3 { x: -20, y: -15, z: 18 },
    Vertex3 { x: -24, y: -17, z: 9 },
    Vertex3 { x: -25, y: -18, z: 0 },
    Vertex3 { x: -24, y: -17, z: -9 },
    Vertex3 { x: -20, y: -15, z: -18 },
    Vertex3 { x: -15, y: -11, z: -25 },
    Vertex3 { x: -8, y: -5, z: -30 },
    Vertex3 { x: -5, y: -7, z: 30 },
    Vertex3 { x: -11, y: -15, z: 25 },
    Vertex3 { x: -15, y: -20, z: 18 },
    Vertex3 { x: -17, y: -24, z: 9 },
    Vertex3 { x: -18, y: -25, z: 0 },
    Vertex3 { x: -17, y: -24, z: -9 },
    Vertex3 { x: -15, y: -20, z: -18 },
    Vertex3 { x: -11, y: -15, z: -25 },
    Vertex3 { x: -5, y: -8, z: -30 },
    Vertex3 { x: -3, y: -9, z: 30 },
    Vertex3 { x: -5, y: -17, z: 25 },
    Vertex3 { x: -8, y: -24, z: 18 },
    Vertex3 { x: -9, y: -28, z: 9 },
    Vertex3 { x: -9, y: -30, z: 0 },
    Vertex3 { x: -9, y: -28, z: -9 },
    Vertex3 { x: -8, y: -24, z: -18 },
    Vertex3 { x: -5, y: -17, z: -25 },
    Vertex3 { x: -3, y: -9, z: -30 },
    Vertex3 { x: 0, y: -9, z: 30 },
    Vertex3 { x: 0, y: -18, z: 25 },
    Vertex3 { x: 0, y: -25, z: 18 },
    Vertex3 { x: 0, y: -30, z: 9 },
    Vertex3 { x: 0, y: -32, z: 0 },
    Vertex3 { x: 0, y: -30, z: -9 },
    Vertex3 { x: 0, y: -25, z: -18 },
    Vertex3 { x: 0, y: -18, z: -25 },
    Vertex3 { x: 0, y: -9, z: -30 },
    Vertex3 { x: 3, y: -9, z: 30 },
    Vertex3 { x: 5, y: -17, z: 25 },
    Vertex3 { x: 7, y: -24, z: 18 },
    Vertex3 { x: 9, y: -28, z: 9 },
    Vertex3 { x: 9, y: -30, z: 0 },
    Vertex3 { x: 9, y: -28, z: -9 },
    Vertex3 { x: 7, y: -24, z: -18 },
    Vertex3 { x: 5, y: -17, z: -25 },
    Vertex3 { x: 3, y: -9, z: -30 },
    Vertex3 { x: 5, y: -8, z: 30 },
    Vertex3 { x: 11, y: -15, z: 25 },
    Vertex3 { x: 15, y: -20, z: 18 },
    Vertex3 { x: 17, y: -24, z: 9 },
    Vertex3 { x: 18, y: -25, z: 0 },
    Vertex3 { x: 17, y: -24, z: -9 },
    Vertex3 { x: 15, y: -20, z: -18 },
    Vertex3 { x: 11, y: -15, z: -25 },
    Vertex3 { x: 5, y: -8, z: -30 },
    Vertex3 { x: 7, y: -5, z: 30 },
    Vertex3 { x: 15, y: -11, z: 25 },
    Vertex3 { x: 20, y: -15, z: 18 },
    Vertex3 { x: 24, y: -17, z: 9 },
    Vertex3 { x: 25, y: -18, z: 0 },
    Vertex3 { x: 24, y: -17, z: -9 },
    Vertex3 { x: 20, y: -15, z: -18 },
    Vertex3 { x: 15, y: -11, z: -25 },
    Vertex3 { x: 8, y: -5, z: -30 },
    Vertex3 { x: 9, y: -3, z: 30 },
    Vertex3 { x: 17, y: -5, z: 25 },
    Vertex3 { x: 24, y: -8, z: 18 },
    Vertex3 { x: 28, y: -9, z: 9 },
    Vertex3 { x: 30, y: -9, z: 0 },
    Vertex3 { x: 28, y: -9, z: -9 },
    Vertex3 { x: 24, y: -8, z: -18 },
    Vertex3 { x: 17, y: -5, z: -25 },
    Vertex3 { x: 9, y: -3, z: -30 },
    Vertex3 { x: 9, y: 25, z: 0 },
    Vertex3 { x: 8, y: 25, z: 3 },
    Vertex3 { x: 6, y: 25, z: 6 },
    Vertex3 { x: 2, y: 25, z: 8 },
    Vertex3 { x: 0, y: 25, z: 8 },
    Vertex3 { x: -4, y: 25, z: 7 },
    Vertex3 { x: -7, y: 25, z: 5 },
    Vertex3 { x: -8, y: 25, z: 1 },
    Vertex3 { x: -8, y: 25, z: -1 },
    Vertex3 { x: -7, y: 25, z: -5 },
    Vertex3 { x: -4, y: 25, z: -7 },
    Vertex3 { x: 0, y: 25, z: -8 },
    Vertex3 { x: 2, y: 25, z: -8 },
    Vertex3 { x: 6, y: 25, z: -6 },
    Vertex3 { x: 8, y: 25, z: -3 },
    Vertex3 { x: 15, y: 29, z: 0 },
    Vertex3 { x: 13, y: 29, z: 6 },
    Vertex3 { x: 10, y: 29, z: 11 },
    Vertex3 { x: 4, y: 29, z: 14 },
    Vertex3 { x: -1, y: 29, z: 14 },
    Vertex3 { x: -7, y: 29, z: 12 },
    Vertex3 { x: -12, y: 29, z: 8 },
    Vertex3 { x: -14, y: 29, z: 3 },
    Vertex3 { x: -14, y: 29, z: -3 },
    Vertex3 { x: -12, y: 29, z: -8 },
    Vertex3 { x: -7, y: 29, z: -12 },
    Vertex3 { x: -1, y: 29, z: -14 },
    Vertex3 { x: 4, y: 29, z: -14 },
    Vertex3 { x: 10, y: 29, z: -11 },
    Vertex3 { x: 13, y: 29, z: -6 },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point2 {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

pub const SPHERE_CLIP_RECT: ClipRect = ClipRect {
    left: 27,
    top: 0,
    right: 99,
    bottom: 63,
};

pub const DISPLAY_CLIP_RECT: ClipRect = ClipRect {
    left: 0,
    top: 0,
    right: 127,
    bottom: 63,
};

const EQUATOR_EDGES: [(usize, usize); 18] = [
    (4, 13),
    (13, 22),
    (22, 31),
    (31, 40),
    (58, 67),
    (67, 76),
    (76, 85),
    (85, 94),
    (94, 103),
    (103, 112),
    (112, 121),
    (121, 130),
    (130, 139),
    (139, 148),
    (148, 157),
    (157, 166),
    (166, 175),
    (175, 4),
];

const SECONDARY_EDGES: [(usize, usize); 20] = [
    (6, 7),
    (7, 8),
    (24, 25),
    (25, 26),
    (36, 37),
    (37, 38),
    (51, 52),
    (52, 53),
    (69, 70),
    (70, 71),
    (87, 88),
    (88, 89),
    (105, 106),
    (106, 107),
    (123, 124),
    (124, 125),
    (141, 142),
    (142, 143),
    (159, 160),
    (160, 161),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderOptions {
    pub draw_frame: bool,
    pub draw_wireframe: bool,
    pub draw_secondary_wireframe: bool,
    pub clamp_vertices: bool,
    pub fill_superlaser: bool,
    pub source_up_y_rotation: bool,
}

pub fn render_deathstar(
    display: &mut crate::display::DisplayBuffer,
    y_degrees: f32,
    x_degrees: f32,
    z_degrees: f32,
    scale: f32,
    origin: Point2,
    options: RenderOptions,
) {
    let mut points = [Point2 { x: 0, y: 0 }; VERTICES.len()];
    let mut vector_points = [eframe::egui::Pos2::ZERO; VERTICES.len()];
    let mut depths = [0.0; VERTICES.len()];

    for (index, vertex) in VERTICES.iter().copied().enumerate() {
        let rotated = if options.source_up_y_rotation {
            rotate_yxz_source_up(vertex, y_degrees, x_degrees, z_degrees)
        } else {
            rotate_yxz(vertex, y_degrees, x_degrees, z_degrees)
        };
        depths[index] = rotated.z;
        let mut point = project_orthographic(rotated, scale, origin);
        let mut vector_point = eframe::egui::pos2(
            rotated.x * scale + origin.x as f32,
            rotated.y * scale + origin.y as f32,
        );
        if options.clamp_vertices {
            point.x = point.x.clamp(28, 100);
            point.y = point.y.clamp(0, 64);
            vector_point.x = vector_point.x.clamp(28.0, 100.0);
            vector_point.y = vector_point.y.clamp(0.0, 64.0);
        }
        points[index] = point;
        vector_points[index] = vector_point;
    }

    if options.draw_frame {
        draw_frame_outline(display);
    }

    for (index, point) in points.iter().copied().enumerate() {
        if depths[index] > 0.0 && clip_point(point, SPHERE_CLIP_RECT).is_some() {
            display.record(
                crate::renderer::Primitive::Point(vector_points[index]),
                SPHERE_CLIP_RECT,
            );
            display.set_pixel(point.x, point.y, true);
        }
    }

    if options.draw_wireframe {
        for (start, end) in EQUATOR_EDGES {
            draw_indexed_edge(display, &points, &vector_points, start, end);
        }

        for start in 180..194 {
            draw_indexed_edge(display, &points, &vector_points, start, start + 1);
            draw_indexed_edge(display, &points, &vector_points, start + 15, start + 16);
            draw_indexed_edge(display, &points, &vector_points, start, start + 15);
        }
        draw_indexed_edge(display, &points, &vector_points, 194, 180);
        draw_indexed_edge(display, &points, &vector_points, 209, 195);
        draw_indexed_edge(display, &points, &vector_points, 194, 209);
    }

    if options.draw_secondary_wireframe {
        for (start, end) in SECONDARY_EDGES {
            draw_indexed_edge(display, &points, &vector_points, start, end);
        }
    }

    if options.fill_superlaser {
        let center = points[51];
        let left = (center.x as f32 - scale * 5.0).trunc() as i32;
        let top = (center.y as f32 - scale * 5.0).trunc() as i32;
        let extent = (scale * 15.0).trunc() as i32;
        raster_filled_rectangle(display, left, top, extent, extent, SPHERE_CLIP_RECT);
        let center = vector_points[51];
        display.record(
            crate::renderer::Primitive::Rectangle {
                x: center.x - scale * 5.0,
                y: center.y - scale * 5.0,
                width: scale * 15.0,
                height: scale * 15.0,
            },
            SPHERE_CLIP_RECT,
        );
    }
}

fn draw_indexed_edge(
    display: &mut crate::display::DisplayBuffer,
    points: &[Point2; 210],
    vector_points: &[eframe::egui::Pos2; 210],
    start: usize,
    end: usize,
) {
    display.record(
        crate::renderer::Primitive::Line(vector_points[start], vector_points[end]),
        SPHERE_CLIP_RECT,
    );
    raster_line_clipped(display, points[start], points[end], SPHERE_CLIP_RECT);
}

pub fn draw_line_clipped(
    display: &mut crate::display::DisplayBuffer,
    start: Point2,
    end: Point2,
    clip: ClipRect,
) -> bool {
    display.record(
        crate::renderer::Primitive::Line(
            eframe::egui::pos2(start.x as f32, start.y as f32),
            eframe::egui::pos2(end.x as f32, end.y as f32),
        ),
        clip,
    );
    raster_line_clipped(display, start, end, clip)
}

fn raster_line_clipped(
    display: &mut crate::display::DisplayBuffer,
    start: Point2,
    end: Point2,
    clip: ClipRect,
) -> bool {
    let left = clip.left.max(0);
    let right = clip.right.min(crate::display::DISPLAY_WIDTH as i32 - 1);
    let top = clip.top.max(0);
    let bottom = clip.bottom.min(crate::display::DISPLAY_HEIGHT as i32 - 1);
    if left > right || top > bottom {
        return false;
    }

    let steep = (i64::from(end.y) - i64::from(start.y)).abs()
        > (i64::from(end.x) - i64::from(start.x)).abs();
    let (mut major_start, mut minor_start, mut major_end, mut minor_end) = if steep {
        (start.y, start.x, end.y, end.x)
    } else {
        (start.x, start.y, end.x, end.y)
    };
    if major_start > major_end {
        std::mem::swap(&mut major_start, &mut major_end);
        std::mem::swap(&mut minor_start, &mut minor_end);
    }

    let (major_min, major_max, minor_min, minor_max) = if steep {
        (top, bottom, left, right)
    } else {
        (left, right, top, bottom)
    };
    let major_start = i64::from(major_start);
    let minor_start = i64::from(minor_start);
    let major_length = i64::from(major_end) - major_start;
    let minor_delta = i64::from(minor_end) - minor_start;
    let first = major_start.max(i64::from(major_min));
    let last = i64::from(major_end).min(i64::from(major_max));
    let mut drawn = false;

    for major in first..=last {
        // Compute the original raster position before clipping, with ties toward the start.
        let offset = if major_length == 0 {
            0
        } else {
            let distance = (major - major_start) as u64;
            let length = major_length as u64;
            ((distance * minor_delta.unsigned_abs() + (length - 1) / 2) / length) as i64
        };
        let minor = minor_start + minor_delta.signum() * offset;
        if (i64::from(minor_min)..=i64::from(minor_max)).contains(&minor) {
            let (x, y) = if steep {
                (minor, major)
            } else {
                (major, minor)
            };
            display.set_pixel(x as i32, y as i32, true);
            drawn = true;
        }
    }
    drawn
}

pub fn draw_frame_outline(display: &mut crate::display::DisplayBuffer) {
    let top_left = Point2 { x: 28, y: 0 };
    let top_right = Point2 { x: 99, y: 0 };
    let bottom_left = Point2 { x: 28, y: 63 };
    let bottom_right = Point2 { x: 99, y: 63 };
    for (start, end) in [
        (top_left, top_right),
        (top_right, bottom_right),
        (bottom_right, bottom_left),
        (bottom_left, top_left),
    ] {
        draw_line_clipped(display, start, end, SPHERE_CLIP_RECT);
    }
}

pub fn draw_filled_rectangle(
    display: &mut crate::display::DisplayBuffer,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    clip: ClipRect,
) {
    if width > 0 && height > 0 {
        display.record(
            crate::renderer::Primitive::Rectangle {
                x: x as f32,
                y: y as f32,
                width: width as f32,
                height: height as f32,
            },
            clip,
        );
    }
    raster_filled_rectangle(display, x, y, width, height, clip);
}

fn raster_filled_rectangle(
    display: &mut crate::display::DisplayBuffer,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    clip: ClipRect,
) {
    if width <= 0 || height <= 0 || clip.left > clip.right || clip.top > clip.bottom {
        return;
    }
    let left = x.max(clip.left);
    let top = y.max(clip.top);
    let right = x.saturating_add(width - 1).min(clip.right);
    let bottom = y.saturating_add(height - 1).min(clip.bottom);

    for row in top..=bottom {
        for column in left..=right {
            display.set_pixel(column, row, true);
        }
    }
}

pub fn rotate_yxz(vertex: Vertex3, y_degrees: f32, x_degrees: f32, z_degrees: f32) -> Vec3 {
    let x = f32::from(vertex.x);
    let y = f32::from(vertex.y);
    let z = f32::from(vertex.z);

    let (sin_y, cos_y) = (y_degrees * 0.017_453_2).sin_cos();
    let x_after_y = z * sin_y + x * cos_y;
    let z_after_y = z * cos_y - x * sin_y;
    rotate_xz(x_after_y, y, z_after_y, x_degrees, z_degrees)
}

pub fn rotate_yxz_source_up(
    vertex: Vertex3,
    y_degrees: f32,
    x_degrees: f32,
    z_degrees: f32,
) -> Vec3 {
    let x = f32::from(vertex.x);
    let y = f32::from(vertex.y);
    let z = f32::from(vertex.z);

    let (sin_y, cos_y) = (y_degrees * 0.017_453_2).sin_cos();
    let x_after_y = z * cos_y + x * sin_y;
    let z_after_y = z * sin_y - x * cos_y;
    rotate_xz(x_after_y, y, z_after_y, x_degrees, z_degrees)
}

fn rotate_xz(x_after_y: f32, y: f32, z_after_y: f32, x_degrees: f32, z_degrees: f32) -> Vec3 {
    let (sin_x, cos_x) = (x_degrees * 0.017_453_2).sin_cos();
    let (sin_z, cos_z) = (z_degrees * 0.017_453_2).sin_cos();
    let y_after_x = y * cos_x - z_after_y * sin_x;
    let z_after_x = y * sin_x + z_after_y * cos_x;

    Vec3 {
        x: x_after_y * cos_z - y_after_x * sin_z,
        y: x_after_y * sin_z + y_after_x * cos_z,
        z: z_after_x,
    }
}

pub fn project_orthographic(point: Vec3, scale: f32, origin: Point2) -> Point2 {
    Point2 {
        x: (point.x * scale + origin.x as f32).trunc() as i32,
        y: (point.y * scale + origin.y as f32).trunc() as i32,
    }
}

pub fn clip_point(point: Point2, clip: ClipRect) -> Option<Point2> {
    (point.x >= clip.left && point.x <= clip.right && point.y >= clip.top && point.y <= clip.bottom)
        .then_some(point)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameRange {
    start: usize,
    end_exclusive: usize,
}

impl FrameRange {
    pub const fn new(start: usize, end_exclusive: usize) -> Option<Self> {
        if start <= end_exclusive {
            Some(Self {
                start,
                end_exclusive,
            })
        } else {
            None
        }
    }

    pub const fn len(self) -> usize {
        self.end_exclusive - self.start
    }

    pub const fn start(self) -> usize {
        self.start
    }

    pub const fn end_exclusive(self) -> usize {
        self.end_exclusive
    }

    pub fn slice<T>(self, frames: &[T]) -> Option<&[T]> {
        frames.get(self.start..self.end_exclusive)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_geometry_keeps_fractional_projection_without_changing_pixel_projection() {
        let mut display = crate::display::DisplayBuffer::new();
        display.enable_vector_capture();
        display.begin_vector_frame(true);
        render_deathstar(
            &mut display,
            0.0,
            0.0,
            0.0,
            0.5,
            Point2 { x: 64, y: 32 },
            RenderOptions {
                draw_frame: false,
                draw_wireframe: true,
                draw_secondary_wireframe: false,
                clamp_vertices: false,
                fill_superlaser: false,
                source_up_y_rotation: false,
            },
        );
        assert_eq!(display.pixel(68, 32), Some(true));
        let commands = display.vector_commands().unwrap();
        assert!(commands.iter().any(|command| command.primitive
            == crate::renderer::Primitive::Point(eframe::egui::pos2(68.5, 32.0))));
        assert!(commands.iter().any(|command| {
            match command.primitive {
                crate::renderer::Primitive::Line(start, end) => [start.x, start.y, end.x, end.y]
                    .iter()
                    .any(|value| value.fract() != 0.0),
                _ => false,
            }
        }));
    }

    #[test]
    #[rustfmt::skip]
    fn source_vertex_count_and_superlaser_vertices_are_preserved() {
        assert_eq!(VERTICES.len(), 210);
        assert_eq!(VERTICES[0], Vertex3 { x: 9, y: 0, z: 30 });
        assert_eq!(VERTICES[49], Vertex3 { x: 9, y: 30, z: 0 });
        assert_eq!(VERTICES[180], Vertex3 { x: 9, y: 25, z: 0 });
        assert_eq!(VERTICES[209], Vertex3 { x: 13, y: 29, z: -6 });
    }

    #[test]
    fn rotation_applies_y_then_x_then_z() {
        let point = Vertex3 { x: 1, y: 0, z: 0 };

        let around_y = rotate_yxz(point, 90.0, 0.0, 0.0);
        assert!((around_y.x).abs() < 1e-4);
        assert!((around_y.y).abs() < 1e-4);
        assert!((around_y.z + 1.0).abs() < 1e-4);

        let around_z = rotate_yxz(point, 0.0, 0.0, 90.0);
        assert!((around_z.x).abs() < 1e-4);
        assert!((around_z.y - 1.0).abs() < 1e-4);
        assert!((around_z.z).abs() < 1e-4);

        let combined = rotate_yxz(Vertex3 { x: 1, y: 2, z: 3 }, 90.0, 90.0, 0.0);
        assert!((combined.x - 3.0).abs() < 1e-4);
        assert!((combined.y - 1.0).abs() < 1e-4);
        assert!((combined.z - 2.0).abs() < 1e-4);
    }

    #[test]
    fn source_up_rotation_preserves_its_alternate_y_transform() {
        let point = Vertex3 { x: 1, y: 0, z: 0 };

        let rotated = rotate_yxz_source_up(point, 90.0, 0.0, 0.0);
        assert!((rotated.x - 1.0).abs() < 1e-4);
        assert!(rotated.y.abs() < 1e-4);
        assert!(rotated.z.abs() < 1e-4);
    }

    #[test]
    fn orthographic_projection_truncates_to_source_integer_coordinates() {
        let projected = project_orthographic(
            Vec3 {
                x: 2.0,
                y: -3.5,
                z: 12.0,
            },
            2.0,
            Point2 { x: 64, y: 32 },
        );

        assert_eq!(projected, Point2 { x: 68, y: 25 });
    }

    #[test]
    fn clipping_and_frame_ranges_reject_out_of_bounds_values() {
        assert_eq!(
            clip_point(Point2 { x: 27, y: 63 }, SPHERE_CLIP_RECT,),
            Some(Point2 { x: 27, y: 63 })
        );
        assert_eq!(
            clip_point(Point2 { x: 99, y: 63 }, SPHERE_CLIP_RECT,),
            Some(Point2 { x: 99, y: 63 })
        );
        assert_eq!(
            clip_point(Point2 { x: 100, y: 63 }, SPHERE_CLIP_RECT,),
            None
        );
        assert_eq!(clip_point(Point2 { x: 100, y: 64 }, SPHERE_CLIP_RECT), None);

        let frames = [10, 20, 30, 40];
        let range = FrameRange::new(1, 4).unwrap();
        assert_eq!(range.start(), 1);
        assert_eq!(range.end_exclusive(), 4);
        assert_eq!(range.len(), 3);
        assert_eq!(range.slice(&frames), Some(&frames[1..4]));
        assert_eq!(FrameRange::new(4, 2), None);
        assert_eq!(FrameRange::new(1, 5).unwrap().slice(&frames), None);
    }

    #[test]
    fn front_vertices_and_wireframe_are_rendered_with_different_visibility_rules() {
        let mut display = crate::display::DisplayBuffer::new();
        let options = RenderOptions {
            draw_frame: false,
            draw_wireframe: false,
            draw_secondary_wireframe: false,
            clamp_vertices: false,
            fill_superlaser: false,
            source_up_y_rotation: false,
        };

        render_deathstar(
            &mut display,
            0.0,
            0.0,
            0.0,
            1.0,
            Point2 { x: 64, y: 32 },
            options,
        );
        assert_eq!(display.pixel(73, 32), Some(true));
        assert_eq!(display.pixel(96, 32), Some(false));

        let options = RenderOptions {
            draw_wireframe: true,
            ..options
        };
        render_deathstar(
            &mut display,
            0.0,
            0.0,
            0.0,
            1.0,
            Point2 { x: 64, y: 32 },
            options,
        );
        assert_eq!(display.pixel(95, 36), Some(true));
    }

    #[test]
    fn clipped_line_only_changes_pixels_inside_the_clip_window() {
        let mut display = crate::display::DisplayBuffer::new();

        assert!(draw_line_clipped(
            &mut display,
            Point2 { x: 10, y: 5 },
            Point2 { x: 35, y: 5 },
            SPHERE_CLIP_RECT,
        ));
        assert_eq!(display.pixel(26, 5), Some(false));
        assert_eq!(display.pixel(27, 5), Some(true));
        assert_eq!(display.pixel(35, 5), Some(true));
        assert_eq!(display.pixel(36, 5), Some(false));
    }

    #[test]
    fn line_rasterization_matches_u8g2_ties_in_both_directions() {
        let cases = [
            (
                Point2 { x: 40, y: 20 },
                Point2 { x: 42, y: 21 },
                [(40, 20), (41, 20), (42, 21)],
            ),
            (
                Point2 { x: 40, y: 21 },
                Point2 { x: 42, y: 20 },
                [(40, 21), (41, 21), (42, 20)],
            ),
            (
                Point2 { x: 40, y: 20 },
                Point2 { x: 41, y: 22 },
                [(40, 20), (40, 21), (41, 22)],
            ),
            (
                Point2 { x: 41, y: 20 },
                Point2 { x: 40, y: 22 },
                [(41, 20), (41, 21), (40, 22)],
            ),
        ];
        for (start, end, expected) in cases {
            for (start, end) in [(start, end), (end, start)] {
                let mut display = crate::display::DisplayBuffer::new();
                assert!(draw_line_clipped(
                    &mut display,
                    start,
                    end,
                    SPHERE_CLIP_RECT
                ));
                for y in 19..=22 {
                    for x in 39..=43 {
                        assert_eq!(
                            display.pixel(x, y),
                            Some(expected.contains(&(x, y))),
                            "line {start:?} to {end:?}, pixel ({x}, {y})"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn clipping_keeps_the_original_line_rasterization_and_excludes_x_100() {
        let mut display = crate::display::DisplayBuffer::new();
        assert!(draw_line_clipped(
            &mut display,
            Point2 { x: 25, y: 0 },
            Point2 { x: 29, y: 2 },
            SPHERE_CLIP_RECT,
        ));
        assert_eq!(display.pixel(27, 1), Some(true));
        assert_eq!(display.pixel(28, 1), Some(true));
        assert_eq!(display.pixel(28, 2), Some(false));
        assert_eq!(display.pixel(29, 2), Some(true));

        assert!(draw_line_clipped(
            &mut display,
            Point2 { x: 98, y: 5 },
            Point2 { x: 102, y: 5 },
            SPHERE_CLIP_RECT,
        ));
        draw_filled_rectangle(&mut display, 98, 6, 5, 1, SPHERE_CLIP_RECT);
        for y in [5, 6] {
            assert_eq!(display.pixel(99, y), Some(true));
            assert_eq!(display.pixel(100, y), Some(false));
        }

        assert!(!draw_line_clipped(
            &mut display,
            Point2 { x: 100, y: 10 },
            Point2 { x: 100, y: 20 },
            SPHERE_CLIP_RECT,
        ));
        assert!(draw_line_clipped(
            &mut display,
            Point2 { x: 99, y: 63 },
            Point2 { x: 99, y: 63 },
            SPHERE_CLIP_RECT,
        ));
        assert_eq!(display.pixel(99, 63), Some(true));
    }

    #[test]
    fn extreme_line_coordinates_are_clipped_without_overflow() {
        let mut display = crate::display::DisplayBuffer::new();
        assert!(draw_line_clipped(
            &mut display,
            Point2 {
                x: i32::MIN,
                y: i32::MIN,
            },
            Point2 {
                x: i32::MAX,
                y: i32::MAX,
            },
            SPHERE_CLIP_RECT,
        ));
        assert_eq!(display.pixel(27, 27), Some(true));
        assert_eq!(display.pixel(63, 63), Some(true));
        assert_eq!(display.pixel(64, 63), Some(false));
    }
}
