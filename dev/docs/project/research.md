# Planning Research

## Desktop target and UI

- **Decision**: The first target is a native desktop application using egui.
  Browser WebAssembly was subsequently added. Both present the animation in a
  scaled, logical monochrome 128x64 canvas.
- **Native window integration**: Use eframe 0.38.1; it requires Rust 1.95 or
  newer. The installed Rust 1.99.1 toolchain meets that minimum. eframe exposes
  egui and supplies the native window integration. A minimal `cargo run` proof
  remains part of setup verification.
- **Rationale**: The user specified desktop as the first target, selected egui,
  and clarified that hardware support is desktop-only for now. The original
  QtPy/SSD1306 files remain a read-only visual/behavior reference, not a target
  for this port.
- **Scope boundary**: Browser WebAssembly was subsequently requested; it shares
  the animation and does not replace desktop acceptance. Do not add an embedded
  HAL, I2C driver, board flashing flow, or hardware acceptance phase unless
  requested later.
- **Selection criteria**: Native desktop window on the development host, faithful
  monochrome pixels at 128x64 logical resolution, stable animation timing without
  blocking the UI event loop, and a straightforward Cargo build/run workflow.

## Build and test baseline

- The desktop crate has a Cargo manifest and lockfile with eframe 0.38.1.
  `rust-toolchain.toml` pins Rust 1.99.1, and the manifest declares the eframe
  minimum supported Rust version of 1.95.
- The crate's canonical commands are `cargo test`, `cargo build`, and `cargo run`.
- `cargo test` passes all four framebuffer tests, and `cargo build` succeeds.
  Under the pinned toolchain, `cargo run` remained active for an 8-second
  smoke-test without startup errors. Native window visual confirmation is
  pending because the desktop inspection tool could not initialize.
- `arduino-cli` is not available in the current workspace and is not required
  for the desktop application.

## Migration guideline lookup

No matching installed C++/Arduino-to-Rust transformation guideline was found.
The plan therefore uses source-anchored requirements and the user-selected egui
desktop target; no embedded target APIs are in scope.
