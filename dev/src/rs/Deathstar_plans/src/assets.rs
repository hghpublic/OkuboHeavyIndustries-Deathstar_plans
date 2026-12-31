pub mod boom;
pub mod explosion;
pub mod trench;

#[cfg(test)]
mod tests {
    use super::{boom, explosion, trench};

    #[test]
    fn frame_sets_preserve_source_counts_dimensions_and_order() {
        assert_eq!(explosion::FRAME_COUNT, 96);
        assert_eq!((explosion::FRAME_WIDTH, explosion::FRAME_HEIGHT), (64, 64));
        assert_eq!(explosion::FRAME_NAMES[0], "zoom_1");
        assert_eq!(explosion::FRAME_NAMES[3], "zoom_5");
        assert_eq!(explosion::FRAME_NAMES[95], "zoom_99");

        assert_eq!(trench::FRAME_COUNT, 100);
        assert_eq!((trench::FRAME_WIDTH, trench::FRAME_HEIGHT), (64, 64));
        assert_eq!(trench::FRAME_NAMES[0], "trench_00");
        assert_eq!(trench::FRAME_NAMES[99], "trench_99");

        assert_eq!(boom::FRAME_COUNT, 100);
        assert_eq!((boom::FRAME_WIDTH, boom::FRAME_HEIGHT), (64, 54));
        assert_eq!(boom::FRAME_NAMES[0], "boom_00");
        assert_eq!(boom::FRAME_NAMES[99], "boom_99");
    }

    #[test]
    fn source_bitmap_bytes_are_retained() {
        assert_eq!(explosion::FRAMES[0][16], 0xfc);
        assert_eq!(trench::FRAMES[0][16], 0xfc);
        assert_eq!(boom::FRAMES[0][0], 0xfd);
    }
}
