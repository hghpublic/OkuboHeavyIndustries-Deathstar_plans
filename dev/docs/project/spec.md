# Feature Specification: Rust Port of Deathstar Plans

> Governed by: `./constitution.md`

**Feature Branch**: `rust-deathstar-port`
**Created**: 2026-12-31
**Status**: Draft
**Input**: User request to create a Rust port under `dev/src/rs/Deathstar_plans`.

## Scope Baseline

- **Discovery method**: Repository inventory and source review of the Arduino
  sketch and its included geometry and bitmap headers.
- **Total items discovered**: 5 original application source files: one sketch and
  four headers.
- **Items in scope**: The complete animation behavior and data consumed by
  `QtPy_Death_Star_Plans.ino`.
- **Source constraint**: All five original files are read-only references. The
  Rust implementation is additive and lives under the requested target path.

## User Scenarios & Testing

### User Story 1 - Start the desktop animation (Priority: P1)

As a viewer, I want the Rust desktop application to open a window and reproduce
the startup sequence so that I can see the port running on my desktop.

**Why this priority**: The desktop display surface is the prerequisite for all
subsequent scenes and verifies the selected target.

**Independent Test**: Run the startup slice and observe the clear/flash and
cursor sequence in the scaled 128x64 canvas.

**Acceptance Scenarios**:

1. **Given** the desktop application starts, **When** its window opens, **Then**
   it displays a monochrome 128x64 canvas.
2. **Given** the canvas is visible, **When** the startup sequence runs, **Then**
   the full-screen flash and three cursor flashes appear in order.

### User Story 2 - View the Death Star and grid animation (Priority: P1)

As a viewer, I want to see the animated wireframe Death Star zoom and rotate into
the grid so that the port preserves the main visual sequence.

**Why this priority**: The 3D model and its movement are the core of the existing
animation.

**Independent Test**: Run the geometry and scene progression in the desktop
window and compare order, framing, clipping, and visible wireframe against the
original sketch.

**Acceptance Scenarios**:

1. **Given** the startup sequence has completed, **When** the sphere scene runs,
   **Then** the 210-vertex geometry is rotated, clipped, and drawn with its
   wireframe and superlaser details.
2. **Given** the zoom and orientation sequence has completed, **When** the grid
   scene runs, **Then** the grid appears before the bitmap animation begins.

### User Story 3 - View the bitmap animation scenes (Priority: P2)

As a viewer, I want the explosion, trench, and boom sequences to play in order
so that the Rust port retains the existing ending.

**Why this priority**: These authored bitmap sequences complete the visual
experience after the geometry scenes.

**Independent Test**: Verify each sequence's frame order, source dimensions,
visible output, and transition to the next sequence in the desktop window.

**Acceptance Scenarios**:

1. **Given** the grid scene has completed, **When** bitmap playback begins,
   **Then** explosion frames are followed by trench frames and then boom frames.
2. **Given** each bitmap source array, **When** the Rust port displays its
   frames, **Then** frame order, bit orientation, and display placement match
   the source.

### User Story 4 - Repeat the full animation (Priority: P2)

As a viewer, I want the sequence to restart after its ending pause so that the
desktop application continues to show the animation without manual input.

**Why this priority**: The Arduino runtime repeatedly invokes `loop()`, making
continuous playback part of the current behavior.

**Independent Test**: Observe two consecutive full sequences in the desktop
window, including the final pause and restart.

**Acceptance Scenarios**:

1. **Given** the boom animation has ended, **When** the final pause expires,
   **Then** the startup and main animation sequence begins again.

### User Story 5 - View the animation in a browser

As a viewer, I want to run the same animation in a browser so its rendering can
also be inspected through the WebAssembly target.

1. **Given** the WebAssembly assets are served, **When** the page opens in a
   WebGL-capable browser, **Then** the shared animation renders in a canvas.
2. **Given** browser playback succeeds, **Then** native-window acceptance
   remains a separate requirement.

### Edge Cases

- Asset sequence bounds must remain within the source counts: 96 explosion
  entries and 100 entries each for trench and boom.
- The current playback loops begin at index 1; preserve that selection unless
  the user approves an intentional change.
- Geometry and bitmap coordinates must remain within the logical 128x64 canvas
  and its current clip window.
- Static assets must not be copied into large temporary buffers at runtime.
- The egui window must remain responsive while scene timing is preserved.

## Requirements

### Functional Requirements

- **REQ-001**: The Rust project MUST be created under
  `dev/src/rs/Deathstar_plans` without modifying, moving, or deleting the
  original Arduino sketch or headers.
- **REQ-002**: The desktop application MUST display a monochrome 128x64 canvas
  in a native window, then reproduce the full-screen and three-cursor-flash
  startup sequence.
- **REQ-003**: The program MUST render the source Death Star geometry, including
  its visible-vertex behavior, wireframe, superlaser details, clipping, rotation,
  zoom, and grid transition.
- **REQ-004**: The program MUST play the explosion, trench, and boom bitmap
  sequences in the existing order and preserve source frame selection,
  dimensions, bit orientation, and placement.
- **REQ-005**: The program MUST repeat the complete sequence after the existing
  end pause, preserving programmed scene and delay order.
- **REQ-006**: The port MUST store large geometry and bitmap assets in suitable
  static target storage and avoid unnecessary runtime copies.
- **REQ-007**: The Rust desktop application MUST use egui, build for the
  development desktop, and open a native window containing the 128x64 canvas.
- **REQ-008**: The completed port MUST be verifiable through host checks for
  deterministic geometry/sequence logic and desktop-window checks for visual
  behavior.
- **REQ-009**: The shared animation MUST also build for browser WebAssembly and
  run in a browser canvas. Browser checks supplement, not replace, native
  desktop acceptance.

### Key Entities

- **Death Star geometry**: 210 3D vertices and the indexed wireframe relationships
  used by the sketch.
- **Bitmap animation frames**: Static XBM-style image data in explosion, trench,
  and boom sequences.
- **Animation sequence**: Ordered startup, geometry, grid, bitmap, pause, and
  repeat phases.

## Success Criteria

### Measurable Outcomes

- **SC-001**: The Rust desktop target builds and opens a native window without
  modifying any original Arduino source file.
- **SC-002**: The egui window displays every scene in the source order on a
  monochrome 128x64 canvas,
  including the startup cursor, Death Star, grid, explosion, trench, and boom.
- **SC-003**: Playback uses the same source ranges: explosion indices 1-95,
  trench indices 1-99, and boom indices 1-99, with no out-of-bounds access.
- **SC-004**: Programmed delay values and full-sequence restart behavior match
  the source sketch unless an approved deviation is documented.
- **SC-005**: Geometry and bitmap data use static asset storage; no full asset
  sequence is copied into a per-frame runtime buffer.
- **SC-006**: Host-side checks cover geometry transforms, clip bounds, frame
  counts, and sequence ordering; a desktop run verifies the actual egui window
  and pixel presentation.
- **SC-007**: The browser WebAssembly target builds and renders the shared
  animation in a WebGL-capable browser.

## Assumptions

- The desktop canvas reproduces the dimensions and monochrome output of the
  Adafruit QtPy ESP32 / SSD1306 display described in the README.
- The requested port is additive; there is no requirement to remove or replace
  the original Arduino implementation.
- The current target scope is desktop only; physical QtPy/SSD1306 support is not
  included unless requested later.
- The user selected egui; eframe is the planned native window integration.
