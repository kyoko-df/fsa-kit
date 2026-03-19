---
description: Automatically run the full analyze -> plan flow with minimal interaction
scripts:
  sh: scripts/check-prerequisites.sh --json --require-project-info
---

## User Input

```text
$ARGUMENTS
```

## Goal

Execute the full workflow from requirement input to detailed plan generation with minimal user interaction. This command uses sensible defaults and runs:

1. **Analyze**: Run requirement enrichment and analysis as defined by the `analyze` template.
2. **Plan**: Run plan generation as defined by the `plan` template for the selected paradigm.

## Execution Steps

### 1. Run Analyze Automatically

- Treat `$ARGUMENTS` as input to `/fsa.analyze`:
  - If non-empty: equivalent to `/fsa.analyze $ARGUMENTS`
  - If empty: equivalent to `/fsa.analyze` in current directory
- Unless the `analyze` template explicitly requires interaction:
  - Use its default strategy
  - Skip non-critical clarification
  - Use reasonable defaults for low/medium-priority uncertainty and document assumptions

### 2. Run Plan Automatically

- After Analyze is complete and core outputs exist (such as `.fsa/analysis/analysis-report.md`):
  - Run the full `plan` workflow for the current paradigm (`none` or custom)
  - Reuse analysis results and `requirements.md` without re-asking resolved questions
- The output should match running `/fsa.plan` directly, but completed in one pass.

### 3. Summary Report

Output an execution summary:

```markdown
# Automated Planning Complete

✅ **Analyze**: Requirement and analysis documents generated
✅ **Plan**: [Paradigm] planning document generated (`.fsa/paradigm/xxx.md`)

## Next Steps
Start implementation directly, or review generated documents first.
```

## Behavior Rules

- **⚡ Speed First**: Do not pause for non-critical questions.
- **🤖 Smart Defaults**: Prefer options aligned with best practices and existing code style.
- **📝 Document Assumptions**: Record automatic decisions in assumptions or decisions sections.
- **🚫 Zero Hallucination**: Reference only real files, code, and paths.

## Context

{ARGS}
