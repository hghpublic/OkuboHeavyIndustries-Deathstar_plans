# Copilot Handoff

## Current context

This repository contains an Arduino/ESP32 Death Star plans project and experimental development code under `dev/src/`. The current Copilot work added two repository-scoped agent definitions:

- `.github/agents/cpp26-code-review.agent.md` — review-only C++ code review instructions.
- `.github/agents/cpp26-test-review.agent.md` — review-only C++ test review instructions.

Both agents are instructed to account for the actual compiler, target, and embedded constraints, and to report actionable findings with precise file references. The test-review agent focuses on test quality and meaningful coverage.

## Validation and status

- Confirmed both agent definition files are visible to Git and not ignored.
- No automated tests were run; the agent definitions are Markdown instructions.
- The repository had no existing handoff, session-history, or prompt-history files under `dev/copilot/` when these records were created.

## Next step

Use this directory for future Copilot handoff and conversation records. Update the history files when additional session activity should be recorded.
