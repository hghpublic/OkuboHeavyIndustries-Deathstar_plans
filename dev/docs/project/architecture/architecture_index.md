# Architecture Implementation Guide

This index describes the current Arduino source behavior for the planned Rust
port. The Rust target does not exist yet. This index is not the full contract.
Do not implement from this file alone; follow the artifact paths below.

## Global artifacts

- `unit_graph.yaml`
  - Who reads: all implementation workers.
  - Use for: source entrypoint and runtime-triggered unit boundary.
  - How to consume: assigned unit is `display-animation-loop`; source anchors are
    read-only references, not rewrite targets.
- `migration_boundary.yaml`
  - Who reads: all implementation workers.
  - Use for: target path and immutable-source scope.
  - How to consume: add the Rust implementation only under
    `dev/src/rs/Deathstar_plans`; leave the original sketch and headers unchanged.
- `wire_contracts.yaml`
  - Who reads: workers assessing external contracts.
  - Use for: outward-facing service/API contracts.
  - How to consume: no network or service contracts were found.
- `shared_modules.yaml`
  - Who reads: workers assessing cross-unit shared code.
  - Use for: modules used by multiple runtime units.
  - How to consume: no cross-unit shared modules were found.
- `cross_unit_state.yaml`
  - Who reads: workers assessing implicit state between runtime units.
  - Use for: state flows crossing unit boundaries.
  - How to consume: no cross-unit state flows were found.
- `project-structure.md`
  - Who reads: planning and implementation workers.
  - Use for: entrypoint, source inventory, and functional areas.
- `tech-stack.md`
  - Who reads: target setup and planning workers.
  - Use for: existing Arduino, board, display, and asset-storage facts. It does
    not select the Rust target stack.

## Unit: `display-animation-loop`

- Source trigger: Arduino runtime calls `setup()` once and `loop()` repeatedly.
- Target trigger: native desktop application and egui update/repaint loop.
- Must read:
  - `units/display-animation-loop/behavior.yaml` for scene order, frame ranges,
    drawing effects, repetition, and synchronous execution.
  - `units/display-animation-loop/bindings.yaml` for display and runtime
    requirements; the target uses a desktop egui window.
  - `units/display-animation-loop/unit_decomposition.yaml` for advisory module
    split candidates only (`commit: false`).
- Relevant global rows: no wire contracts, shared modules, cross-unit state, or
  seams were found.
- Before DONE report: architecture artifacts read, all source-preservation and
  behavior requirements implemented, selected dependency versions, and host
  tests/build plus desktop-window evidence.
