# Implementation Plan: Rust Port of Deathstar Plans

**Date**: 2026-12-31 | **Spec**: [spec.md](./spec.md)

## Summary

Create a new Rust desktop application under `dev/src/rs/Deathstar_plans` that
reproduces the existing 128x64 monochrome animation in an egui window. Use eframe
for the native window integration. The existing Arduino sketch and headers remain
read-only. Port static assets and pure geometry, implement each scene, integrate
the repeating sequence, and verify the desktop presentation. A browser
WebAssembly target shares the same animation and framebuffer.

## Technical Context

**Language/Version**: Rust 1.99.1, pinned with `rust-toolchain.toml`; minimum
supported version is Rust 1.95.
**Primary Dependencies**: eframe 0.38.1, which includes egui and provides the
native desktop window.
**Storage**: No persistent data. Geometry and bitmap assets must use target
static storage rather than large runtime copies.
**Testing**: Host `cargo test`, desktop `cargo build` and `cargo run`, visual
validation of the egui window, and browser WebAssembly checks.
**Target Platform**: Desktop host and browser WebAssembly, each with a scaled,
monochrome 128x64 canvas.
Physical QtPy/SSD1306 support is not in scope.
**Performance Goals**: Preserve source scene order and programmed delays,
including the 100 ms bitmap frame delay and 5,000 ms final pause.
**Constraints**: Do not modify, move, reformat, or delete original forked files.
Keep all Rust implementation files under `dev/src/rs/Deathstar_plans`.

## Constitution Check

| Principle | Plan alignment |
|-----------|----------------|
| Preserve Original Sources | Pass: all implementation tasks write only under the Rust target directory. |
| Preserve Observable Behavior | Pass: requirements cover scene order, frame ranges, placement, and delays. |
| Keep Rendering Data Efficient | Pass: assets are planned as static data and animation updates do not block the UI event loop. |
| Validate Incrementally | Pass: host checks, desktop build/run, and window validation are separate gates. |
| Keep the Port Focused | Pass: no unrelated features or source cleanup are planned. |

The constitution is a draft; its ratification date remains to be confirmed.

## Applied Guidelines

- No matching installed C++/Arduino-to-Rust migration guideline was found.
- The plan is grounded in the existing source behavior and uses egui for the
  user-selected desktop target.

## Implementation Steps

### Phase 1: Setup

#### Step 1.1: Establish the egui desktop application
- **Requirements**: REQ-001, REQ-007
- **Design inputs**: `research.md`, `architecture/tech-stack.md`,
  `architecture/migration_boundary.yaml`
- **Description**: Confirm the development desktop target and native window
  integration. Use egui with eframe, record compatible dependency versions in
  `research.md`, and prove a minimal native app can be built and run. Do not add
  embedded HAL or hardware support.

#### Step 1.2: Scaffold the Rust application and prove the 128x64 canvas
- **Requirements**: REQ-001, REQ-002, REQ-007
- **Design inputs**: `constitution.md`, `spec.md`,
  `architecture/units/display-animation-loop/bindings.yaml`
- **Description**: Create the Cargo project at the requested path, add egui and
  eframe, and display a scaled monochrome 128x64 canvas in the native window.

Tasks:

- [x] T001 [Plan:1.1] Record the desktop target and compatible egui/eframe dependency choice in `dev/docs/project/research.md`; exclude embedded HAL and device-flashing support.
- [x] T002 [Plan:1.2] Create `dev/src/rs/Deathstar_plans/Cargo.toml` and `src/main.rs` for the native desktop application; keep all new source within the Rust target directory.
- [x] T003 [Plan:1.2] Implement an egui window containing a scaled monochrome 128x64 canvas in `dev/src/rs/Deathstar_plans/src/display.rs`, then verify it with `cargo run` [Source: QtPy_Death_Star_Plans.ino#setup].

Setup verification: four framebuffer tests pass and the desktop binary builds.
Under the pinned toolchain, `cargo run` stayed active for an 8-second smoke-test
without startup errors, but native-window visual confirmation remains pending.

### Phase 2: Foundational

#### Step 2.1: Port geometry and bitmap data into static Rust assets
- **Requirements**: REQ-003, REQ-004, REQ-006
- **Design inputs**: `architecture/units/display-animation-loop/behavior.yaml`,
  `architecture/migration_boundary.yaml`
- **Description**: Translate the source vertex and bitmap data into Rust static
  assets. Keep the original headers unchanged; preserve image dimensions, frame
  order, bit orientation, and flash-backed/static storage.

#### Step 2.2: Implement and validate pure geometry and sequence primitives
- **Requirements**: REQ-003, REQ-004, REQ-008
- **Design inputs**: `spec.md`,
  `architecture/units/display-animation-loop/unit_decomposition.yaml`
- **Description**: Implement testable rotation, projection, clipping, and frame
  range logic independently of the egui window.

Tasks:

- [x] T004 [P] [Plan:2.1] Translate explosion frames into static data in `dev/src/rs/Deathstar_plans/src/assets/explosion.rs` [Source: zoom.h].
- [x] T005 [P] [Plan:2.1] Translate trench frames into static data in `dev/src/rs/Deathstar_plans/src/assets/trench.rs` [Source: trench.h].
- [x] T006 [P] [Plan:2.1] Translate boom frames into static data in `dev/src/rs/Deathstar_plans/src/assets/boom.rs` [Source: boom.h].
- [x] T007 [Plan:2.1] Add the asset module declarations in `dev/src/rs/Deathstar_plans/src/assets.rs` and port the 210 source vertices into `dev/src/rs/Deathstar_plans/src/deathstar.rs` [Source: deathstar.h].
- [x] T008 [Plan:2.2] Implement rotation, projection, clipping, and bounds-safe frame-range helpers in `dev/src/rs/Deathstar_plans/src/deathstar.rs`, with host tests for the source vertex count and display bounds [Source: QtPy_Death_Star_Plans.ino#loop].

### Phase 3: User Story 1 - Start the desktop animation (Priority: P1)

**Goal**: Reproduce the startup and cursor sequence in the egui window.

**Independent Test**: Run the startup slice and observe the canvas clear,
full-screen flash, and three cursor flashes.

#### Step 3.1: Implement startup behavior
- **Requirements**: REQ-002
- **Design inputs**: `architecture/units/display-animation-loop/behavior.yaml`
- **Description**: Reproduce the initial display reset/clear, flash sequence,
  cursor flashes, and source delay constants.

Tasks:

- [x] T009 [US1] [Plan:3.1] Implement the startup and cursor sequence in `dev/src/rs/Deathstar_plans/src/animation.rs`, preserving source draw order and delays [Source: QtPy_Death_Star_Plans.ino#loop].

### Phase 4: User Story 2 - View the Death Star and grid animation (Priority: P1)

**Goal**: Reproduce the 3D wireframe scene, motion, zoom, and grid transition.

**Independent Test**: Render the scene in the egui window and inspect
orientation, clipping, superlaser details, and grid transition.

#### Step 4.1: Render the Death Star geometry
- **Requirements**: REQ-003
- **Design inputs**: `architecture/units/display-animation-loop/behavior.yaml`,
  `architecture/units/display-animation-loop/bindings.yaml`
- **Description**: Draw visible vertices and the indexed wireframe, including
  the equator, superlaser rings, and spokes, using the 128x64 software canvas.

#### Step 4.2: Reproduce orientation, zoom, and grid phases
- **Requirements**: REQ-003
- **Design inputs**: `spec.md`, `architecture/units/display-animation-loop/behavior.yaml`
- **Description**: Apply the original rotation and scale progression, clip to
  the source clip window, draw the superlaser close-up, and transition to the grid.

Tasks:

- [x] T010 [US2] [Plan:4.1] Implement visible-vertex and wireframe drawing, including superlaser rings/spokes, in `dev/src/rs/Deathstar_plans/src/deathstar.rs` [Source: QtPy_Death_Star_Plans.ino#draw_vertices,draw_wireframe,draw_wireframe2].
- [x] T011 [US2] [Plan:4.2] Implement the source orientation, zoom, clipping, superlaser close-up, and grid progression in `dev/src/rs/Deathstar_plans/src/animation.rs` [Source: QtPy_Death_Star_Plans.ino#loop].

### Phase 5: User Story 3 - View the bitmap animation scenes (Priority: P2)

**Goal**: Play the explosion, trench, and boom frame data in source order.

**Independent Test**: Inspect each bitmap transition in the desktop window and verify
frame bounds and placement.

#### Step 5.1: Implement bitmap rendering and ordered playback
- **Requirements**: REQ-004, REQ-006, REQ-008
- **Design inputs**: `spec.md`,
  `architecture/units/display-animation-loop/behavior.yaml`
- **Description**: Render XBM-compatible data at source coordinates and
  dimensions; preserve the exclusive end bounds and initial skipped frame for
  each sequence.

Tasks:

- [x] T012 [US3] [Plan:5.1] Implement bitmap drawing with source dimensions and placement in `dev/src/rs/Deathstar_plans/src/display.rs` [Source: QtPy_Death_Star_Plans.ino#loop] [Source: zoom.h] [Source: trench.h] [Source: boom.h].
- [x] T013 [US3] [Plan:5.1] Implement and host-test frame iteration for explosion 1-95, trench 1-99, and boom 1-99 in `dev/src/rs/Deathstar_plans/src/animation.rs` [Source: QtPy_Death_Star_Plans.ino#loop].

### Phase 6: User Story 4 - Repeat the full animation (Priority: P2)

**Goal**: Integrate all scenes and restart after the original ending pause.

**Independent Test**: Observe two full consecutive sequences in the desktop
window, including all transitions and the ending pause.

#### Step 6.1: Integrate the repeating sequence
- **Requirements**: REQ-005
- **Design inputs**: `architecture/units/display-animation-loop/behavior.yaml`
- **Description**: Connect startup, geometry, grid, bitmap, and pause phases in
  the original order and repeat them using the desktop event loop without
  blocking egui updates.

Tasks:

- [x] T014 [US4] [Plan:6.1] Integrate the complete scene sequence and restart behavior in `dev/src/rs/Deathstar_plans/src/animation.rs`, preserving source delays [Source: QtPy_Death_Star_Plans.ino#loop].

### Phase 7: Polish and desktop verification

#### Step 7.1: Verify resource use and complete desktop acceptance
- **Requirements**: REQ-001, REQ-006, REQ-007, REQ-008
- **Design inputs**: `constitution.md`, `spec.md`, `research.md`
- **Description**: Run the crate's host checks and desktop build, inspect memory
  use, validate a complete repeated animation in the desktop window, document results,
  and confirm the original source files remain unchanged.

Tasks:

- [ ] T015 [Plan:7.1] Run host tests, `cargo build`, and `cargo run`; verify full repeated playback and desktop-window responsiveness, then record evidence in `dev/docs/project/plan.md` without editing original source files.

**Verification status (2026-12-31)**: The preceding batch passed 22 host tests
and a desktop build, including a simulated two-cycle sequence. A fresh desktop
inspection attempt could not start: computer-use reported `escape unavailable`
because it could not arm its stop handler. Native-window rendering,
responsiveness, and actual two-cycle playback remain unverified.

The geometry fixes restrict the sphere clip to x=27..99 and preserve line
rasterization across the clip boundary, including the U8g2 tie-breaking
observed for short lines. Formatting, all 25 host tests, and the desktop build
pass offline. The original project's exact U8g2 version is not pinned, and
native-window visual acceptance remains pending.

**Resource inspection (2027-01-01)**: Bitmap frames occupy 143,552 bytes of
static arrays and playback borrows each frame. The monochrome framebuffer is
1,024 bytes; texture updates construct an 8,192-pixel color image when its
revision changes. This is a source inspection, not a runtime memory measurement.
A further native inspection attempt again failed with `escape unavailable`;
T015 remains incomplete.

### Browser WebAssembly target

The browser target uses eframe's WebGL renderer and shares the animation with
the desktop app. The WebAssembly build and native build pass, as do all 25 host
tests. Browser checks verified startup, changing rendered frames, canvas resize,
and visible startup errors with recovery after a failed module request. A
geometry frame was visually inspected. Browser scene-by-scene and two-cycle
acceptance, and native-window acceptance, remain incomplete.

### Smooth wireframe renderer

At the user's request, all scenes default to direct egui vector
drawing. The existing projection, edge selection, clipping, and timing are
shared with the pixel renderer. Startup flashes and cursors use vector shapes;
bitmap frames trace silhouettes and holes as thin vector outlines, merging
adjacent collinear boundary segments. Blank frames remain in vector mode.
The `Smooth wireframe` checkbox selects the pixel renderer for all
scenes without restarting playback. Antialiased lines intentionally differ
from the original pixel rasterization. The wireframe now retains fractional
projected coordinates and continuously fits the available window while keeping
the 2:1 aspect ratio. Lines use a one-point stroke independent of canvas scale,
and vertex markers are display-sized. Bitmap outlines are an approved visual
change; original assets and pixel output remain unchanged. All 31 host tests and both target builds
pass. Browser geometry was inspected at 1280x720, and resizing to 1920x1080
updated the canvas backing resolution. An outlined bitmap frame was also
inspected in the browser with no startup errors. Pixel fallback remains unchanged.
Full-cycle visual and native acceptance remain pending.

## Project Structure

```text
dev/src/rs/Deathstar_plans/
├── .gitignore
├── Cargo.lock
├── Cargo.toml
├── rust-toolchain.toml
├── web/index.html
└── src/
    ├── lib.rs
    ├── main.rs
    ├── display.rs
    ├── animation.rs
    ├── deathstar.rs
    ├── assets.rs
    └── assets/
        ├── explosion.rs
        ├── trench.rs
        └── boom.rs
```

The exact eframe configuration is selected in Step 1.1. The project structure
is a proposed starting point, not a constraint to refactor the original Arduino
files.

## Testing Strategy

- **appType**: Native desktop GUI and browser WebAssembly application.
- **Critical user journeys**:
  1. Launch the app and see the canvas clear, full-screen flash, and three cursor flashes.
  2. View the Death Star rotation/zoom, superlaser close-up, and grid transition.
  3. View the explosion, trench, and boom sequences with correct frame order,
     orientation, coordinates, and dimensions.
  4. Observe the ending pause and a second complete animation cycle.
- **primaryValidationStack**: Host `cargo test` for pure geometry and sequence
  logic; desktop `cargo build` and `cargo run` for the egui/eframe app; build
  and inspect the WebAssembly app in a browser; visually verify the scaled
  128x64 canvas and complete animation on each target.
- **fallbackMatrix**:
  - `desktop-ui-tier`: Run the native egui window for final acceptance. If a
    graphical session is unavailable, use a recording/in-memory canvas for
    host-level checks; known gap: native window presentation is unverified.
  - `infra-tier`: Not applicable; the application has no database, broker, or
    service infrastructure.
  - `browser-tier`: Run the WebAssembly app in a WebGL-capable browser; if
    unavailable, report browser rendering and interaction as unverified.
- **Environment requirements**: Cargo/rustc 1.99.1, the WebAssembly target,
  a matching wasm-bindgen CLI, and a WebGL-capable browser; a graphical desktop
  session is required for native window validation.
- **knownGaps**: Host or browser tests cannot verify native window composition.
  Browser playback has not yet been observed for two full cycles. No
  physical-display validation is required or planned.
- **Test data strategy**: Use the immutable source vertex and bitmap assets as
  reference inputs. Assert source counts, valid frame indices, transformation
  bounds, and scene order; avoid invented asset checksums.
- **Legacy test assets**: None found in the repository.
- **Acceptance criteria**: Pass when host checks pass, the desktop app builds
  and opens its native window, all scenes render in the specified order, two
  cycles complete, and the window remains responsive.
- **External dependency strategy**: Use eframe for the native egui window and a
  software 128x64 canvas for animation output. Host tests use a recording canvas
  backend; no physical display or external services are used.
- **Test infrastructure**: Keep focused Rust tests alongside geometry and
  sequence modules; use shared host helpers only where they reduce duplication.
  Every implementation task must run relevant host checks and report pass/fail.
- **Validation review expectations**: Confirm source preservation, exact frame
  ranges and order, Cargo build/run evidence, and visual desktop-window
  evidence. Report headless-only checks as incomplete GUI acceptance.

## Requirement Mapping

| REQ ID | Description | Plan Items | Implementation Evidence |
|--------|-------------|------------|--------------------------|
| REQ-001 | Add a Rust project at the requested path while preserving original sources | 1.1, 1.2, 7.1 | `dev/src/rs/Deathstar_plans/Cargo.toml`, `src/main.rs`; source-preservation check |
| REQ-002 | Render the desktop canvas and reproduce startup | 1.2, 3.1 | `src/display.rs`, `src/animation.rs` |
| REQ-003 | Reproduce Death Star geometry and grid progression | 2.1, 2.2, 4.1, 4.2 | `src/deathstar.rs`, `src/animation.rs` |
| REQ-004 | Preserve bitmap sequence data, order, and rendering | 2.1, 5.1 | `src/assets/*.rs`, `src/display.rs`, `src/animation.rs` |
| REQ-005 | Repeat the full sequence after the ending pause | 6.1 | `src/animation.rs`, desktop playback evidence |
| REQ-006 | Store large assets statically without per-frame copies | 2.1, 5.1, 7.1 | `src/assets/*.rs`, host resource inspection |
| REQ-007 | Build and run the egui desktop application | 1.1, 1.2, 7.1 | `dev/docs/project/research.md`, Cargo manifest, desktop window |
| REQ-008 | Validate logic and desktop presentation | 2.2, 5.1, 7.1 | Host test results, desktop build/run, visual check |
| REQ-009 | Build and run the shared animation in a browser | Browser WebAssembly target | `src/lib.rs`, `web/index.html`, browser checks |
