# Copilot instructions

## Project

- This is an Arduino project for an Adafruit QtPy ESP32 and a 128x64 SSD1306 OLED.
- The main sketch is `QtPy_Death_Star_Plans.ino`; it uses the U8g2 library.
- `deathstar.h`, `zoom.h`, `trench.h`, and `boom.h` hold geometry and animation data included by the sketch.
- Preserve the existing OLED animation behavior and hardware configuration unless the request explicitly calls for a behavior change.

## Making changes

- Keep changes focused and consistent with the existing Arduino/C++ code and naming.
- Treat original files inherited from the upstream project as read-only. Do not modify them; if a request cannot be completed without changing one, ask the user before proceeding.
- Account for the ESP32's embedded environment: avoid unnecessary dynamic allocation, large temporary objects, and extra copies of animation data.
- Treat the large arrays in the data headers as assets. Do not reformat, regenerate, or move them unless required; verify array dimensions and indexes when changing related code.
- Keep U8g2 page-buffer drawing calls and buffer lifecycle consistent. Validate display changes against the 128x64 dimensions and existing clipping.
- Do not add dependencies or alter board/display configuration without a clear need.

## Validation

- Check the repository for an available build configuration or documented workflow before selecting a build or test command.
- If no suitable local build/test workflow is available, state that clearly rather than claiming the change was validated.
- For hardware-dependent behavior, describe any on-device verification that remains necessary.
