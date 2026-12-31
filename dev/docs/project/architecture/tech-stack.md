# Existing Technology Stack

- **Language/runtime**: Arduino C++ sketch; the exact Arduino core version is
  not recorded.
- **Board**: Adafruit QtPy ESP32, as documented in `README.md`; exact MCU
  variant and revision are not recorded.
- **Display**: SSD1306 128x64 OLED over hardware I2C.
- **Display library**: U8g2, included as `<U8g2lib.h>`; dependency version is
  not recorded.
- **Display constructor**: `U8G2_SSD1306_128X64_NONAME_F_HW_I2C` with rotation
  `U8G2_R0` and no reset pin.
- **Assets**: C++ headers contain vertex data and bitmap arrays. Comments identify
  bitmap arrays as stored in `PROGMEM`.
- **Build configuration**: No Cargo manifest, PlatformIO configuration, or
  tracked Arduino CLI/build configuration was found.
- **Tests**: No tracked automated test files or canonical test command were found.

This document records the existing stack only. The planned target is a desktop
Rust application using egui; see `dev/docs/project/research.md` for target
decisions.
