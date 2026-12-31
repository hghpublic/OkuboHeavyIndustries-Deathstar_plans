<!--
Sync Impact Report
Version change: 1.1.0 -> 1.2.0 (user requested a WebAssembly target)
Modified principles: III. Keep Rendering Data Efficient (desktop and browser);
IV. Validate Incrementally (browser checks supplement native checks)
Added target: browser WebAssembly sharing the desktop animation
Follow-up: TODO(RATIFICATION_DATE) must be confirmed before formal adoption.
-->
# Deathstar Plans Rust Port Constitution

## Migration Mode

**Mode**: REWRITE

**Justification**: The Rust implementation is a new project at
`dev/src/rs/Deathstar_plans`. The original Arduino implementation remains in place
as a read-only behavioral reference; no replacement or cleanup was requested.

## Core Principles

### I. Preserve Original Sources

The original forked Arduino sketch and asset headers MUST remain unchanged. New
implementation code and translated assets MUST be added under the Rust target
directory. If completing a request would require editing an original file, work
MUST pause for user approval.

### II. Preserve Observable Behavior

The Rust port MUST preserve the source animation's scene order, geometry, frame
selection, screen layout, and programmed delays unless the user approves a
behavior change. Any unavoidable difference MUST be identified and justified.

### III. Keep Rendering Data Efficient

Large image and geometry assets MUST use static storage appropriate to the
target, avoiding unnecessary copies and unbounded runtime allocation.
The implementation MUST avoid blocking or excessive work in the UI event loop.

### IV. Validate Incrementally

Each stage MUST have explicit completion evidence. Host checks may validate pure
geometry and sequence logic; a desktop build and egui window check MUST verify
the actual desktop presentation. Browser checks do not replace native checks.

### V. Keep the Port Focused

The Rust project MUST reproduce the requested animation without unrelated
features, broad refactoring of the original project, or unnecessary dependencies.
Technical choices MUST be recorded with their evidence and rationale.

## Target Technology Stack

| Component | Target | Notes |
|-----------|--------|-------|
| Language | Rust | Use the available desktop Rust toolchain. |
| Platform | Desktop and browser WebAssembly | Native desktop acceptance remains required. |
| UI | egui | Use eframe for native windows and the browser canvas. |
| Display surface | 128x64 monochrome canvas | Scale the source display pixels on both targets. |
| Build | Cargo | Establish build, test, and run commands in project setup. |

## Scope and Source Constraints

All new Rust application files MUST stay under `dev/src/rs/Deathstar_plans`.
Project planning and analysis artifacts MUST stay under `dev/docs/project`.
Original Arduino source files are reference-only and MUST NOT be moved, rewritten,
reformatted, or deleted.

## Development Workflow

Implementation MUST proceed in stages: establish the egui desktop window, port
assets and pure rendering logic, port each scene, integrate the sequence, then
verify the desktop presentation. Build, formatting, lint, and test commands MUST
be based on the selected toolchain; do not claim validation beyond the evidence
collected.

## Governance

Amendments MUST be recorded here with a version/date change and a rationale.
Changes that relax source preservation or behavior-fidelity principles require
explicit user approval. Reviews MUST check that original files remain unchanged,
requirements are traceable to the plan, and validation evidence distinguishes
host checks from desktop-window checks. This constitution supplements
`.github/copilot-instructions.md`; the more restrictive source-preservation rule
applies when guidance differs.

**Version**: 1.2.0 | **Ratified**: TODO(RATIFICATION_DATE) | **Last Amended**: 2027-01-01
