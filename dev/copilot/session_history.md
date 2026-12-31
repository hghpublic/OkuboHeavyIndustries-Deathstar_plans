# Copilot Session History

Conversation records for the agent-setup and handoff work in this repository.

## 2026-12-31

1. Added a C++26 code-review agent at `.github/agents/cpp26-code-review.agent.md`. It is review-only and emphasizes actionable correctness, safety, portability, target constraints, and toolchain-qualified C++26 findings.
2. Added a C++26 test-review agent at `.github/agents/cpp26-test-review.agent.md`. It is review-only and emphasizes meaningful coverage, assertion quality, test reliability, and target/toolchain constraints.
3. Recommended placing a persistent project handoff at the repository root, while keeping agent behavior in `.github/agents/`.
4. The user specified `dev/copilot/` for the handoff, session history, and prompt history. These records were created in that directory.

## Validation

The two agent files were checked for Git visibility and ignore status during their creation. No tests were run because the changes were Markdown agent instructions and documentation.
