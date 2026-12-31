# Project Structure

## Project type

Embedded Arduino sketch with a single device runtime, not a library, CLI, or
multi-service application.

## Entry point and functional areas

- `QtPy_Death_Star_Plans.ino`: Arduino `setup()` initializes the display;
  `loop()` executes the complete repeating animation. The sketch also contains
  rotation/projection, wireframe drawing, clipping, timing, and frame sequencing.
- `deathstar.h`: 210-vertex Death Star geometry.
- `zoom.h`: 96-entry explosion bitmap sequence.
- `trench.h`: 100-entry trench bitmap sequence.
- `boom.h`: 100-entry boom bitmap sequence.

The animation has two broad functional areas: wireframe/geometry scenes and
pre-rendered bitmap scenes. There is no separate model, service, or persistence
layer.

## Source inventory

The tracked application source consists of one `.ino` file and four included
headers. The repository has no Cargo manifest, dedicated Arduino build
configuration, or tracked test suite. The README documents the QtPy ESP32 and
SSD1306 128x64 display.

## Rust migration context

The requested Rust target directory `dev/src/rs/Deathstar_plans` is currently
empty. The target is a desktop egui application with a scaled 128x64 monochrome
display surface. It does not replace or alter the original Arduino source.
