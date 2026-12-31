pub const DISPLAY_WIDTH: usize = 128;
pub const DISPLAY_HEIGHT: usize = 64;

const ROW_BYTES: usize = DISPLAY_WIDTH / 8;
const BUFFER_BYTES: usize = ROW_BYTES * DISPLAY_HEIGHT;
const PIXEL_COUNT: usize = DISPLAY_WIDTH * DISPLAY_HEIGHT;

pub struct DisplayBuffer {
    bytes: [u8; BUFFER_BYTES],
    revision: u64,
    capture_vectors: bool,
    vector_frame: bool,
    commands: Vec<crate::renderer::DrawCommand>,
}

impl DisplayBuffer {
    pub fn new() -> Self {
        Self {
            bytes: [0; BUFFER_BYTES],
            revision: 0,
            capture_vectors: false,
            vector_frame: false,
            commands: Vec::new(),
        }
    }

    pub fn pixel(&self, x: i32, y: i32) -> Option<bool> {
        let index = Self::byte_index(x, y)?;
        let mask = 1 << (x as usize % 8);
        Some(self.bytes[index] & mask != 0)
    }

    pub fn set_pixel(&mut self, x: i32, y: i32, on: bool) -> bool {
        let Some(index) = Self::byte_index(x, y) else {
            return false;
        };

        let mask = 1 << (x as usize % 8);
        let was_on = self.bytes[index] & mask != 0;
        if was_on != on {
            if on {
                self.bytes[index] |= mask;
            } else {
                self.bytes[index] &= !mask;
            }
            self.revision = self.revision.wrapping_add(1);
        }
        true
    }

    pub fn clear(&mut self, on: bool) {
        self.commands.clear();
        if on {
            self.record(
                crate::renderer::Primitive::Rectangle {
                    x: 0.0,
                    y: 0.0,
                    width: DISPLAY_WIDTH as f32,
                    height: DISPLAY_HEIGHT as f32,
                },
                crate::deathstar::DISPLAY_CLIP_RECT,
            );
        }
        let value = if on { u8::MAX } else { 0 };
        if self.bytes.iter().any(|byte| *byte != value) {
            self.bytes.fill(value);
            self.revision = self.revision.wrapping_add(1);
        }
    }

    pub fn draw_xbm(
        &mut self,
        x: i32,
        y: i32,
        width: usize,
        height: usize,
        data: &[u8],
    ) -> Result<(), &'static str> {
        let stride = width.checked_add(7).ok_or("XBM width overflow")? / 8;
        let required = stride.checked_mul(height).ok_or("XBM size overflow")?;
        if data.len() < required {
            return Err("XBM data is shorter than its dimensions");
        }

        for screen_y in 0..DISPLAY_HEIGHT {
            let source_y = screen_y as i64 - i64::from(y);
            if source_y < 0 || source_y as u64 >= height as u64 {
                continue;
            }
            for screen_x in 0..DISPLAY_WIDTH {
                let source_x = screen_x as i64 - i64::from(x);
                if source_x < 0 || source_x as u64 >= width as u64 {
                    continue;
                }
                let source_x = source_x as usize;
                let index = source_y as usize * stride + source_x / 8;
                let on = data[index] & (1 << (source_x % 8)) != 0;
                self.set_pixel(screen_x as i32, screen_y as i32, on);
            }
        }
        self.trace_pixel_outline();
        Ok(())
    }

    fn trace_pixel_outline(&mut self) {
        if !self.vector_frame {
            return;
        }
        self.commands.clear();
        for vertical in [false, true] {
            let (boundary_count, run_length) = if vertical {
                (DISPLAY_WIDTH as i32, DISPLAY_HEIGHT as i32)
            } else {
                (DISPLAY_HEIGHT as i32, DISPLAY_WIDTH as i32)
            };
            for boundary in 0..=boundary_count {
                let mut start = None;
                for along in 0..=run_length {
                    let edge = along < run_length
                        && if vertical {
                            (self.pixel(boundary - 1, along) == Some(true))
                                != (self.pixel(boundary, along) == Some(true))
                        } else {
                            (self.pixel(along, boundary - 1) == Some(true))
                                != (self.pixel(along, boundary) == Some(true))
                        };
                    if edge {
                        start.get_or_insert(along);
                    } else if let Some(first) = start.take() {
                        // Line coordinates are pixel centers; contours lie on pixel boundaries.
                        let position = |along: i32| {
                            let (x, y) = if vertical {
                                (boundary, along)
                            } else {
                                (along, boundary)
                            };
                            eframe::egui::pos2(x as f32 - 0.5, y as f32 - 0.5)
                        };
                        self.record(
                            crate::renderer::Primitive::Line(position(first), position(along)),
                            crate::deathstar::DISPLAY_CLIP_RECT,
                        );
                    }
                }
            }
        }
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn enable_vector_capture(&mut self) {
        self.capture_vectors = true;
    }

    pub fn begin_vector_frame(&mut self, active: bool) {
        self.vector_frame = self.capture_vectors && active;
        if !self.vector_frame {
            self.commands.clear();
        }
    }

    pub fn record(
        &mut self,
        primitive: crate::renderer::Primitive,
        clip: crate::deathstar::ClipRect,
    ) {
        if self.vector_frame {
            self.commands
                .push(crate::renderer::DrawCommand { primitive, clip });
        }
    }

    pub fn vector_commands(&self) -> Option<&[crate::renderer::DrawCommand]> {
        self.vector_frame.then_some(self.commands.as_slice())
    }

    pub fn to_color_image(&self) -> eframe::egui::ColorImage {
        let mut pixels = Vec::with_capacity(PIXEL_COUNT);
        for y in 0..DISPLAY_HEIGHT {
            for x in 0..DISPLAY_WIDTH {
                let byte = self.bytes[y * ROW_BYTES + x / 8];
                let mask = 1 << (x % 8);
                pixels.push(if byte & mask != 0 {
                    eframe::egui::Color32::WHITE
                } else {
                    eframe::egui::Color32::BLACK
                });
            }
        }
        eframe::egui::ColorImage::new([DISPLAY_WIDTH, DISPLAY_HEIGHT], pixels)
    }

    fn byte_index(x: i32, y: i32) -> Option<usize> {
        if !(0..DISPLAY_WIDTH as i32).contains(&x) || !(0..DISPLAY_HEIGHT as i32).contains(&y) {
            return None;
        }

        Some(y as usize * ROW_BYTES + x as usize / 8)
    }
}

impl Default for DisplayBuffer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitmap_outlines_trace_outer_edges_and_holes_without_internal_edges() {
        let mut display = DisplayBuffer::new();
        display.enable_vector_capture();
        display.begin_vector_frame(true);
        display
            .draw_xbm(32, 5, 3, 3, &[0b111, 0b101, 0b111])
            .unwrap();
        let commands = display.vector_commands().unwrap();
        assert_eq!(commands.len(), 8);
        for (start, end) in [
            ((31.5, 4.5), (34.5, 4.5)),
            ((31.5, 7.5), (34.5, 7.5)),
            ((31.5, 4.5), (31.5, 7.5)),
            ((34.5, 4.5), (34.5, 7.5)),
            ((32.5, 5.5), (33.5, 5.5)),
            ((32.5, 6.5), (33.5, 6.5)),
            ((32.5, 5.5), (32.5, 6.5)),
            ((33.5, 5.5), (33.5, 6.5)),
        ] {
            assert!(commands.iter().any(|command| command.primitive
                == crate::renderer::Primitive::Line(
                    eframe::egui::pos2(start.0, start.1),
                    eframe::egui::pos2(end.0, end.1),
                )));
        }
        assert_eq!(display.pixel(33, 6), Some(false));
        assert_eq!(display.pixel(32, 6), Some(true));
    }

    #[test]
    fn clipped_and_empty_bitmap_frames_keep_vector_rendering_active() {
        let mut display = DisplayBuffer::new();
        display.enable_vector_capture();
        display.begin_vector_frame(true);
        display.draw_xbm(-1, 63, 3, 2, &[0b111, 0b111]).unwrap();
        assert_eq!(display.vector_commands().unwrap().len(), 4);
        assert_eq!(display.pixel(0, 63), Some(true));
        assert_eq!(display.pixel(1, 63), Some(true));
        display.clear(false);
        display.draw_xbm(0, 0, 1, 1, &[0]).unwrap();
        assert_eq!(display.vector_commands(), Some([].as_slice()));
    }

    #[test]
    fn new_buffer_is_black() {
        let buffer = DisplayBuffer::new();

        assert_eq!(buffer.pixel(0, 0), Some(false));
        assert_eq!(buffer.pixel(127, 63), Some(false));
    }

    #[test]
    fn pixels_are_packed_lsb_first_and_can_be_cleared() {
        let mut buffer = DisplayBuffer::new();

        assert!(buffer.set_pixel(7, 0, true));
        assert!(buffer.set_pixel(8, 0, true));
        assert_eq!(buffer.pixel(7, 0), Some(true));
        assert_eq!(buffer.pixel(8, 0), Some(true));
        assert!(buffer.set_pixel(7, 0, false));
        assert_eq!(buffer.pixel(7, 0), Some(false));
        assert_eq!(buffer.pixel(8, 0), Some(true));
    }

    #[test]
    fn clearing_updates_all_pixels_and_revision_only_on_change() {
        let mut buffer = DisplayBuffer::new();

        buffer.clear(true);
        assert_eq!(buffer.pixel(0, 0), Some(true));
        assert_eq!(buffer.pixel(127, 63), Some(true));
        assert_eq!(buffer.revision(), 1);

        buffer.clear(true);
        assert_eq!(buffer.revision(), 1);
        buffer.clear(false);
        assert_eq!(buffer.pixel(0, 0), Some(false));
        assert_eq!(buffer.revision(), 2);
    }

    #[test]
    fn rejects_pixels_outside_display_bounds() {
        let mut buffer = DisplayBuffer::new();

        assert!(!buffer.set_pixel(-1, 0, true));
        assert!(!buffer.set_pixel(128, 0, true));
        assert!(!buffer.set_pixel(0, 64, true));
        assert_eq!(buffer.pixel(-1, 0), None);
        assert_eq!(buffer.pixel(128, 0), None);
        assert_eq!(buffer.pixel(0, 64), None);
    }

    #[test]
    fn xbm_draws_lsb_first_with_padded_rows_and_clips_at_display_edges() {
        let mut buffer = DisplayBuffer::new();
        buffer.clear(true);

        buffer
            .draw_xbm(126, 62, 3, 2, &[0b0000_0101, 0b0000_0010])
            .unwrap();
        assert_eq!(buffer.pixel(126, 62), Some(true));
        assert_eq!(buffer.pixel(127, 62), Some(false));
        assert_eq!(buffer.pixel(126, 63), Some(false));
        assert_eq!(buffer.pixel(127, 63), Some(true));
        assert_eq!(buffer.pixel(125, 62), Some(true));
    }

    #[test]
    fn xbm_rejects_truncated_data_without_changing_the_buffer() {
        let mut buffer = DisplayBuffer::new();

        assert!(buffer.draw_xbm(0, 0, 9, 2, &[0xff, 0xff, 0xff]).is_err());
        assert_eq!(buffer.revision(), 0);
    }
}
