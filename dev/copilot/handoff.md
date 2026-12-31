# Copilot Handoff

## Current state

- The Rust port is in `../src/rs/Deathstar_plans/`, using eframe/egui and a
  128x64 monochrome framebuffer. Desktop and WebAssembly share the animation.
- All scenes now default to smooth egui vector drawing. Startup uses vector
  shapes; explosion, trench, and boom frames trace bitmap silhouettes and holes
  as thin outlines. Blank scenes remain in vector mode.
  Uncheck `Smooth wireframe` for all-pixel rendering.
- Wireframe projection retains fractional coordinates, uses thin display-sized
  lines and markers, and fits the available window without integer scaling.
  Pixel fallback retains the original 128x64 projection and integer scaling.
- The staged plan is in `../docs/project/plan.md`. Tasks T001-T014 are marked
  complete; desktop verification T015 remains.
- Static bitmap assets and the 210 Death Star vertices have been ported.
  Startup, geometry, grid, bitmap phases, and the five-second ending pause run
  through a nonblocking state machine that restarts the full sequence.
- The original Arduino sketch and headers are read-only references. Do not
  modify inherited upstream files. Do not change files outside the repository
  workspace without explicit authorization.
- Rust review agents are in `.github/agents/`; repository instructions are in
  `.github/copilot-instructions.md`.

## Validation

- The latest implementation passed formatting, all 31 Rust tests,
  and `cargo build` using a workspace-local offline Cargo cache. Host tests
  exercise two full cycles. Native-window visual inspection remains pending;
  computer-use again could not arm its Escape stop handler on 2027-01-01.
- Source inspection found 143,552 bytes of static bitmap frames, borrowed during
  playback, and a 1,024-byte monochrome framebuffer. Texture updates allocate
  an 8,192-pixel color image; runtime memory use has not been measured.
- The source-preservation check found no changes to the five original Arduino
  source files. See `../docs/project/batch-report-B05.yaml` for batch evidence.
- The sphere clip now ends at x=99, and line rasterization retains the original
  raster positions when clipped. Regression tests cover the observed U8g2 tie
  rule, clipping, and extreme coordinates. The original U8g2 version is unknown.
- The WebAssembly build and browser startup, animation changes, resize, and
  startup-error recovery were checked. Full browser scene and two-cycle
  acceptance remains unverified. See the Rust crate README for browser setup.
- The latest wireframe build was visually inspected in the browser with no
  startup errors, including an outlined bitmap frame. Tests verify unchanged
  pixel output and timing, grid-pause retention, all-scene vector selection,
  silhouette boundaries and holes, and clipped or empty bitmap frames.
- The crate pins a Rust toolchain in `rust-toolchain.toml`. A previous rustup
  command unexpectedly installed that toolchain outside the workspace; this
  was disclosed. Avoid commands that might install or update external tools
  without authorization.
- The prior implementation appeared in commit `b6d744a` without a commit
  command from the assistant; do not amend or revert it. Check the current
  worktree before making changes.

## Suggested next step

Continue with T015: perform desktop and visual acceptance checks. Consult the
plan, checkpoint, and batch reports before changing code.
