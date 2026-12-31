use std::time::Duration;

use crate::assets::{boom, explosion, trench};
use crate::deathstar::{
    DISPLAY_CLIP_RECT, Point2, RenderOptions, SPHERE_CLIP_RECT, draw_filled_rectangle,
    draw_frame_outline, draw_line_clipped, render_deathstar,
};
use crate::display::DisplayBuffer;

const CLEAR_DELAY: Duration = Duration::from_millis(2000);
const FULL_FLASH_DELAY: Duration = Duration::from_millis(100);
const FLASH_PAUSE: Duration = Duration::from_millis(500);
const CURSOR_DELAY: Duration = Duration::from_millis(300);
const GRID_DELAY: Duration = Duration::from_millis(100);
const FRAME_DELAY: Duration = Duration::from_millis(16);
const ENDING_PAUSE: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationPhase {
    InitialClearDelay,
    ClearedDelay,
    FullScreenFlash,
    FlashPause,
    CursorOn(u8),
    CursorOff(u8),
    ZoomIn,
    Turn,
    Up,
    Down,
    CloseZoom,
    Grid(u8),
    GridPause,
    Explosion(usize),
    Trench(usize),
    Boom(usize),
    EndingPause,
}

impl AnimationPhase {
    fn duration(self) -> Option<Duration> {
        match self {
            Self::InitialClearDelay | Self::ClearedDelay => Some(CLEAR_DELAY),
            Self::FullScreenFlash => Some(FULL_FLASH_DELAY),
            Self::FlashPause => Some(FLASH_PAUSE),
            Self::CursorOn(_) | Self::CursorOff(_) => Some(CURSOR_DELAY),
            Self::EndingPause => Some(ENDING_PAUSE),
            Self::Grid(_)
            | Self::GridPause
            | Self::Explosion(_)
            | Self::Trench(_)
            | Self::Boom(_) => Some(GRID_DELAY),
            Self::ZoomIn | Self::Turn | Self::Up | Self::Down | Self::CloseZoom => None,
        }
    }
}

pub struct Animation {
    phase: AnimationPhase,
    phase_started_at: Duration,
    scale: f32,
    angle: i32,
}

impl Animation {
    pub fn new() -> Self {
        Self {
            phase: AnimationPhase::InitialClearDelay,
            phase_started_at: Duration::ZERO,
            scale: 0.0,
            angle: 90,
        }
    }

    pub fn phase(&self) -> AnimationPhase {
        self.phase
    }

    pub fn update(&mut self, now: Duration, display: &mut DisplayBuffer) -> Duration {
        self.advance_timed_phases(now);
        display.begin_vector_frame(true);

        match self.phase {
            AnimationPhase::InitialClearDelay
            | AnimationPhase::ClearedDelay
            | AnimationPhase::FullScreenFlash
            | AnimationPhase::FlashPause
            | AnimationPhase::CursorOn(_)
            | AnimationPhase::CursorOff(_) => self.render_startup(display),
            AnimationPhase::ZoomIn
            | AnimationPhase::Turn
            | AnimationPhase::Up
            | AnimationPhase::Down
            | AnimationPhase::CloseZoom => self.render_geometry(display, now),
            AnimationPhase::Grid(step) => draw_grid(display, step),
            AnimationPhase::Explosion(index) => {
                display.clear(false);
                display
                    .draw_xbm(32, 0, 62, 64, &explosion::FRAMES[index])
                    .expect("static explosion frame dimensions must be valid");
            }
            AnimationPhase::Trench(index) => {
                display.clear(false);
                display
                    .draw_xbm(32, 0, 62, 64, &trench::FRAMES[index])
                    .expect("static trench frame dimensions must be valid");
            }
            AnimationPhase::Boom(index) => {
                display.clear(false);
                display
                    .draw_xbm(32, 5, 64, 54, &boom::FRAMES[index])
                    .expect("static boom frame dimensions must be valid");
            }
            AnimationPhase::EndingPause => display.clear(false),
            AnimationPhase::GridPause => {}
        }

        self.next_repaint_after(now)
    }

    fn advance_timed_phases(&mut self, now: Duration) {
        loop {
            let Some(duration) = self.phase.duration() else {
                break;
            };
            if now.saturating_sub(self.phase_started_at) < duration {
                break;
            }

            let previous_phase = self.phase;
            self.phase_started_at = self.phase_started_at.saturating_add(duration);
            self.phase = match previous_phase {
                AnimationPhase::InitialClearDelay => AnimationPhase::ClearedDelay,
                AnimationPhase::ClearedDelay => AnimationPhase::FullScreenFlash,
                AnimationPhase::FullScreenFlash => AnimationPhase::FlashPause,
                AnimationPhase::FlashPause => AnimationPhase::CursorOn(0),
                AnimationPhase::CursorOn(cursor) => AnimationPhase::CursorOff(cursor),
                AnimationPhase::CursorOff(cursor) if cursor < 2 => {
                    AnimationPhase::CursorOn(cursor + 1)
                }
                AnimationPhase::CursorOff(_) => AnimationPhase::ZoomIn,
                AnimationPhase::Grid(step) if step < 15 => AnimationPhase::Grid(step + 1),
                AnimationPhase::Grid(_) => AnimationPhase::GridPause,
                AnimationPhase::GridPause => AnimationPhase::Explosion(1),
                AnimationPhase::Explosion(index) if index + 1 < explosion::FRAME_COUNT => {
                    AnimationPhase::Explosion(index + 1)
                }
                AnimationPhase::Explosion(_) => AnimationPhase::Trench(1),
                AnimationPhase::Trench(index) if index + 1 < trench::FRAME_COUNT => {
                    AnimationPhase::Trench(index + 1)
                }
                AnimationPhase::Trench(_) => AnimationPhase::Boom(1),
                AnimationPhase::Boom(index) if index + 1 < boom::FRAME_COUNT => {
                    AnimationPhase::Boom(index + 1)
                }
                AnimationPhase::Boom(_) => AnimationPhase::EndingPause,
                AnimationPhase::EndingPause => {
                    self.scale = 0.0;
                    self.angle = 90;
                    AnimationPhase::InitialClearDelay
                }
                _ => break,
            };
            if matches!(
                previous_phase,
                AnimationPhase::GridPause
                    | AnimationPhase::Explosion(_)
                    | AnimationPhase::Trench(_)
                    | AnimationPhase::Boom(_)
                    | AnimationPhase::EndingPause
            ) {
                self.phase_started_at = now;
                break;
            }
        }
    }

    fn render_startup(&self, display: &mut DisplayBuffer) {
        match self.phase {
            AnimationPhase::FullScreenFlash => display.clear(true),
            AnimationPhase::CursorOn(_) => {
                display.clear(false);
                draw_filled_rectangle(display, 1, 1, 3, 5, DISPLAY_CLIP_RECT);
            }
            _ => display.clear(false),
        }
    }

    fn render_geometry(&mut self, display: &mut DisplayBuffer, now: Duration) {
        let (y_degrees, x_degrees, z_degrees, options) = match self.phase {
            AnimationPhase::ZoomIn => (
                self.angle as f32,
                self.angle as f32,
                self.angle as f32,
                RenderOptions {
                    draw_frame: true,
                    draw_wireframe: true,
                    draw_secondary_wireframe: false,
                    clamp_vertices: false,
                    fill_superlaser: false,
                    source_up_y_rotation: false,
                },
            ),
            AnimationPhase::Turn => (
                90.0,
                self.angle as f32,
                90.0,
                RenderOptions {
                    draw_frame: true,
                    draw_wireframe: true,
                    draw_secondary_wireframe: false,
                    clamp_vertices: false,
                    fill_superlaser: false,
                    source_up_y_rotation: false,
                },
            ),
            AnimationPhase::Up | AnimationPhase::Down => (
                90.0,
                self.angle as f32,
                180.0,
                RenderOptions {
                    draw_frame: true,
                    draw_wireframe: true,
                    draw_secondary_wireframe: self.phase == AnimationPhase::Down,
                    clamp_vertices: false,
                    fill_superlaser: self.phase == AnimationPhase::Down,
                    source_up_y_rotation: true,
                },
            ),
            AnimationPhase::CloseZoom => (
                90.0,
                120.0,
                180.0,
                RenderOptions {
                    draw_frame: true,
                    draw_wireframe: true,
                    draw_secondary_wireframe: true,
                    clamp_vertices: true,
                    fill_superlaser: true,
                    source_up_y_rotation: true,
                },
            ),
            _ => return,
        };

        display.clear(false);
        render_deathstar(
            display,
            y_degrees,
            x_degrees,
            z_degrees,
            self.scale,
            Point2 { x: 64, y: 32 },
            options,
        );

        match self.phase {
            AnimationPhase::ZoomIn => {
                if self.scale < 0.7 {
                    self.scale += 0.02;
                    if self.scale >= 0.7 {
                        self.enter_phase(AnimationPhase::Turn, now);
                        self.angle = 90;
                    }
                }
            }
            AnimationPhase::Turn if self.angle < 450 => self.angle += 1,
            AnimationPhase::Turn => {
                self.enter_phase(AnimationPhase::Up, now);
                self.angle = 90;
            }
            AnimationPhase::Up if self.angle < 180 => self.angle += 1,
            AnimationPhase::Up => {
                self.enter_phase(AnimationPhase::Down, now);
                self.angle = 180;
            }
            AnimationPhase::Down if self.angle > 130 => self.angle -= 1,
            AnimationPhase::Down => {
                self.enter_phase(AnimationPhase::CloseZoom, now);
                self.angle = 120;
            }
            AnimationPhase::CloseZoom if self.scale < 7.0 => {
                self.scale += 0.5;
                if self.scale >= 7.0 {
                    self.enter_phase(AnimationPhase::Grid(0), now);
                    draw_grid(display, 0);
                }
            }
            _ => {}
        }
    }

    fn enter_phase(&mut self, phase: AnimationPhase, now: Duration) {
        self.phase = phase;
        self.phase_started_at = now;
    }

    fn next_repaint_after(&self, now: Duration) -> Duration {
        match self.phase.duration() {
            Some(duration) => duration
                .saturating_sub(now.saturating_sub(self.phase_started_at))
                .max(Duration::from_millis(1)),
            None => FRAME_DELAY,
        }
    }
}

impl Default for Animation {
    fn default() -> Self {
        Self::new()
    }
}

fn draw_grid(display: &mut DisplayBuffer, step: u8) {
    display.clear(false);
    if step == 0 {
        draw_filled_rectangle(display, 28, 0, 72, 64, DISPLAY_CLIP_RECT);
    }
    draw_frame_outline(display);

    let j = 1 + i32::from(step) * 2;
    let mut i = j;
    while i < 32 {
        draw_line_clipped(
            display,
            Point2 { x: 64, y: 0 },
            Point2 { x: 64, y: 32 },
            SPHERE_CLIP_RECT,
        );
        draw_line_clipped(
            display,
            Point2 { x: 28, y: 31 + i },
            Point2 { x: 99, y: 31 + i },
            SPHERE_CLIP_RECT,
        );
        draw_line_clipped(
            display,
            Point2 { x: 28, y: 33 - i },
            Point2 { x: 99, y: 33 - i },
            SPHERE_CLIP_RECT,
        );
        draw_line_clipped(
            display,
            Point2 { x: 63 + i, y: 0 },
            Point2 { x: 63 + i, y: 64 },
            SPHERE_CLIP_RECT,
        );
        draw_line_clipped(
            display,
            Point2 { x: 65 - i, y: 0 },
            Point2 { x: 65 - i, y: 64 },
            SPHERE_CLIP_RECT,
        );
        i += 2 * j;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_flash_and_cursor_delays_follow_the_source_timeline() {
        let mut animation = Animation::new();
        let mut display = DisplayBuffer::new();

        animation.update(Duration::ZERO, &mut display);
        assert_eq!(animation.phase(), AnimationPhase::InitialClearDelay);
        assert_eq!(
            animation.update(Duration::from_millis(1999), &mut display),
            Duration::from_millis(1)
        );

        animation.update(Duration::from_secs(2), &mut display);
        assert_eq!(animation.phase(), AnimationPhase::ClearedDelay);
        animation.update(Duration::from_secs(4), &mut display);
        assert_eq!(animation.phase(), AnimationPhase::FullScreenFlash);
        assert_eq!(display.pixel(0, 0), Some(true));

        animation.update(Duration::from_millis(4100), &mut display);
        assert_eq!(animation.phase(), AnimationPhase::FlashPause);
        assert_eq!(display.pixel(0, 0), Some(false));
        animation.update(Duration::from_millis(4600), &mut display);
        assert_eq!(animation.phase(), AnimationPhase::CursorOn(0));
        assert_eq!(display.pixel(1, 1), Some(true));
        assert_eq!(display.pixel(0, 0), Some(false));
        animation.update(Duration::from_millis(4900), &mut display);
        assert_eq!(animation.phase(), AnimationPhase::CursorOff(0));
        assert_eq!(display.pixel(1, 1), Some(false));

        animation.update(Duration::from_millis(6400), &mut display);
        assert_eq!(animation.phase(), AnimationPhase::ZoomIn);
    }

    #[test]
    fn geometry_uses_bounded_source_angle_ranges_and_grid_delays() {
        let mut animation = Animation::new();
        let mut display = DisplayBuffer::new();

        animation.update(Duration::from_millis(6400), &mut display);
        assert_eq!(animation.phase(), AnimationPhase::ZoomIn);

        let mut frames = 1;
        while animation.phase() == AnimationPhase::ZoomIn {
            animation.update(Duration::from_millis(6400), &mut display);
            frames += 1;
        }
        assert_eq!(frames, 36);
        assert_eq!(animation.phase(), AnimationPhase::Turn);
        assert_eq!(animation.angle, 90);

        let mut frames = 0;
        while animation.phase() == AnimationPhase::Turn {
            animation.update(Duration::from_millis(6400), &mut display);
            frames += 1;
        }
        assert_eq!(frames, 361);
        assert_eq!(animation.phase(), AnimationPhase::Up);
        assert_eq!(animation.angle, 90);

        let mut frames = 0;
        while animation.phase() == AnimationPhase::Up {
            animation.update(Duration::from_millis(6400), &mut display);
            frames += 1;
        }
        assert_eq!(frames, 91);
        assert_eq!(animation.phase(), AnimationPhase::Down);
        assert_eq!(animation.angle, 180);

        let mut frames = 0;
        while animation.phase() == AnimationPhase::Down {
            animation.update(Duration::from_millis(6400), &mut display);
            frames += 1;
        }
        assert_eq!(frames, 51);
        assert_eq!(animation.phase(), AnimationPhase::CloseZoom);

        let mut frames = 0;
        while animation.phase() == AnimationPhase::CloseZoom {
            animation.update(Duration::from_millis(6400), &mut display);
            frames += 1;
        }
        assert_eq!(frames, 13);
        assert_eq!(animation.phase(), AnimationPhase::Grid(0));
        assert_eq!(display.pixel(28, 0), Some(true));
        assert_eq!(display.pixel(27, 0), Some(false));

        animation.update(Duration::from_millis(6500), &mut display);
        assert_eq!(animation.phase(), AnimationPhase::Grid(1));
        assert_eq!(display.pixel(29, 1), Some(false));
        assert_eq!(display.pixel(64, 1), Some(true));
        animation.update(Duration::from_millis(8000), &mut display);
        assert_eq!(animation.phase(), AnimationPhase::GridPause);
        animation.update(Duration::from_millis(8100), &mut display);
        assert_eq!(animation.phase(), AnimationPhase::Explosion(1));
    }

    #[test]
    fn bitmap_scenes_advance_through_source_indices_and_placements() {
        let mut animation = Animation::new();
        let mut display = DisplayBuffer::new();
        animation.phase = AnimationPhase::GridPause;
        animation.phase_started_at = Duration::ZERO;

        animation.update(Duration::from_millis(100), &mut display);
        assert_eq!(animation.phase(), AnimationPhase::Explosion(1));
        assert_eq!(display.pixel(31, 0), Some(false));
        for y in 0..64 {
            for x in 0..62 {
                let bit = crate::assets::explosion::FRAMES[1][y * 8 + x / 8] >> (x % 8) & 1;
                assert_eq!(display.pixel(32 + x as i32, y as i32), Some(bit != 0));
            }
        }
        assert_eq!(display.pixel(94, 0), Some(false));

        let mut now = Duration::from_millis(100);
        for index in 1..explosion::FRAME_COUNT {
            assert_eq!(animation.phase(), AnimationPhase::Explosion(index));
            now += Duration::from_millis(100);
            animation.update(now, &mut display);
        }
        assert_eq!(animation.phase(), AnimationPhase::Trench(1));
        for y in 0..64 {
            for x in 0..62 {
                let bit = trench::FRAMES[1][y * 8 + x / 8] >> (x % 8) & 1;
                assert_eq!(display.pixel(32 + x as i32, y as i32), Some(bit != 0));
            }
        }
        for index in 1..trench::FRAME_COUNT {
            assert_eq!(animation.phase(), AnimationPhase::Trench(index));
            now += Duration::from_millis(100);
            animation.update(now, &mut display);
        }
        assert_eq!(animation.phase(), AnimationPhase::Boom(1));
        assert_eq!(display.pixel(32, 4), Some(false));
        for y in 0..54 {
            for x in 0..64 {
                let bit = crate::assets::boom::FRAMES[1][y * 8 + x / 8] >> (x % 8) & 1;
                assert_eq!(display.pixel(32 + x as i32, 5 + y as i32), Some(bit != 0));
            }
        }
        assert_eq!(display.pixel(32, 59), Some(false));
        for index in 1..boom::FRAME_COUNT {
            assert_eq!(animation.phase(), AnimationPhase::Boom(index));
            now += Duration::from_millis(100);
            animation.update(now, &mut display);
        }
        assert_eq!(animation.phase(), AnimationPhase::EndingPause);
    }

    #[test]
    fn late_repaints_do_not_skip_bitmap_frames() {
        let mut animation = Animation::new();
        let mut display = DisplayBuffer::new();
        animation.phase = AnimationPhase::GridPause;

        assert_eq!(
            animation.update(Duration::from_secs(10), &mut display),
            Duration::from_millis(100)
        );
        assert_eq!(animation.phase(), AnimationPhase::Explosion(1));
        animation.update(Duration::from_millis(10_099), &mut display);
        assert_eq!(animation.phase(), AnimationPhase::Explosion(1));
        animation.update(Duration::from_secs(11), &mut display);
        assert_eq!(animation.phase(), AnimationPhase::Explosion(2));
    }

    #[test]
    fn ending_pause_clears_display_and_restarts_startup_with_reset_geometry() {
        let mut animation = Animation::new();
        let mut display = DisplayBuffer::new();
        animation.phase = AnimationPhase::Boom(99);
        animation.scale = 7.2;
        animation.angle = 120;
        animation.update(Duration::ZERO, &mut display);

        assert_eq!(
            animation.update(Duration::from_millis(100), &mut display),
            Duration::from_secs(5)
        );
        assert_eq!(animation.phase(), AnimationPhase::EndingPause);
        assert!((0..64).all(|y| (0..128).all(|x| display.pixel(x, y) == Some(false))));

        animation.update(Duration::from_millis(5099), &mut display);
        assert_eq!(animation.phase(), AnimationPhase::EndingPause);
        assert_eq!(
            animation.update(Duration::from_millis(5100), &mut display),
            Duration::from_secs(2)
        );
        assert_eq!(animation.phase(), AnimationPhase::InitialClearDelay);
        assert_eq!(animation.scale, 0.0);
        assert_eq!(animation.angle, 90);

        animation.update(Duration::from_millis(9100), &mut display);
        assert_eq!(animation.phase(), AnimationPhase::FullScreenFlash);
        assert_eq!(display.pixel(0, 0), Some(true));
        animation.update(Duration::from_millis(11_500), &mut display);
        assert_eq!(animation.phase(), AnimationPhase::ZoomIn);
        assert!((animation.scale - 0.02).abs() < f32::EPSILON);
    }

    #[test]
    fn complete_animation_reaches_two_ending_pauses_in_scene_order() {
        let mut animation = Animation::new();
        let mut display = DisplayBuffer::new();
        let mut now = Duration::ZERO;
        let mut scenes = Vec::new();

        for _ in 0..4000 {
            let delay = animation.update(now, &mut display);
            let scene = match animation.phase() {
                AnimationPhase::InitialClearDelay => "startup",
                AnimationPhase::ZoomIn => "geometry",
                AnimationPhase::Grid(_) => "grid",
                AnimationPhase::Explosion(_) => "explosion",
                AnimationPhase::Trench(_) => "trench",
                AnimationPhase::Boom(_) => "boom",
                AnimationPhase::EndingPause => "ending",
                _ => "",
            };
            if !scene.is_empty() && scenes.last().copied() != Some(scene) {
                scenes.push(scene);
            }
            if scenes.iter().filter(|scene| **scene == "ending").count() == 2 {
                break;
            }
            now += delay;
        }

        assert_eq!(
            scenes,
            [
                "startup",
                "geometry",
                "grid",
                "explosion",
                "trench",
                "boom",
                "ending",
                "startup",
                "geometry",
                "grid",
                "explosion",
                "trench",
                "boom",
                "ending"
            ]
        );
    }

    #[test]
    fn vector_capture_preserves_pixel_output_and_scene_timing() {
        for phase in [
            AnimationPhase::ZoomIn,
            AnimationPhase::Turn,
            AnimationPhase::Up,
            AnimationPhase::Down,
            AnimationPhase::CloseZoom,
            AnimationPhase::Grid(3),
            AnimationPhase::Explosion(1),
            AnimationPhase::Trench(1),
            AnimationPhase::Boom(1),
        ] {
            let make_animation = || Animation {
                phase,
                phase_started_at: Duration::ZERO,
                scale: 0.5,
                angle: 130,
            };
            let mut pixel_animation = make_animation();
            let mut vector_animation = make_animation();
            let mut pixels = DisplayBuffer::new();
            let mut vectors = DisplayBuffer::new();
            vectors.enable_vector_capture();
            assert_eq!(
                pixel_animation.update(Duration::ZERO, &mut pixels),
                vector_animation.update(Duration::ZERO, &mut vectors),
            );
            assert_eq!(pixel_animation.phase(), vector_animation.phase());
            assert!(
                vectors
                    .vector_commands()
                    .unwrap()
                    .iter()
                    .any(|command| matches!(
                        command.primitive,
                        crate::renderer::Primitive::Line(_, _)
                    ))
            );
            for y in 0..64 {
                for x in 0..128 {
                    assert_eq!(pixels.pixel(x, y), vectors.pixel(x, y));
                }
            }
        }
    }

    #[test]
    fn vector_grid_is_retained_during_pause_and_all_scenes_use_vectors() {
        let mut animation = Animation::new();
        let mut display = DisplayBuffer::new();
        display.enable_vector_capture();
        animation.phase = AnimationPhase::Grid(15);
        animation.update(Duration::ZERO, &mut display);
        let grid = display.vector_commands().unwrap().to_vec();
        animation.update(Duration::from_millis(100), &mut display);
        assert_eq!(animation.phase(), AnimationPhase::GridPause);
        assert_eq!(display.vector_commands(), Some(grid.as_slice()));
        animation.update(Duration::from_millis(200), &mut display);
        assert_eq!(animation.phase(), AnimationPhase::Explosion(1));
        assert!(!display.vector_commands().unwrap().is_empty());

        for phase in [
            AnimationPhase::InitialClearDelay,
            AnimationPhase::FullScreenFlash,
            AnimationPhase::CursorOn(0),
            AnimationPhase::Trench(1),
            AnimationPhase::Boom(1),
            AnimationPhase::EndingPause,
        ] {
            animation.phase = phase;
            animation.phase_started_at = Duration::from_millis(200);
            animation.update(Duration::from_millis(200), &mut display);
            let commands = display.vector_commands().unwrap();
            if matches!(
                phase,
                AnimationPhase::InitialClearDelay | AnimationPhase::EndingPause
            ) {
                assert!(commands.is_empty());
            } else {
                assert!(!commands.is_empty());
            }
        }
    }

    #[test]
    fn late_ending_pause_repaint_starts_a_full_new_startup() {
        let mut animation = Animation::new();
        let mut display = DisplayBuffer::new();
        animation.phase = AnimationPhase::EndingPause;
        animation.scale = 7.2;
        animation.angle = 120;

        assert_eq!(
            animation.update(Duration::from_secs(30), &mut display),
            Duration::from_secs(2)
        );
        assert_eq!(animation.phase(), AnimationPhase::InitialClearDelay);
        assert_eq!(animation.scale, 0.0);
        assert_eq!(animation.angle, 90);
    }
}
