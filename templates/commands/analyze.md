---
description: Analyze requirements and determine frontend/backend implementation scope with layered analysis documents
scripts:
  sh: scripts/check-fullstack-prerequisites.sh --json --require-backend-first
---

## User Input

```text
$ARGUMENTS
```

Before continuing, you **must** consider user input (if provided).

## Goal

Use a **focused and efficient** analysis workflow to identify key requirements, locate reference code, clarify terminology, and generate concise analysis documents.

This is a **read-only** command: it does not modify source code files; it only generates analysis documents.

**⚠️ Output location constraint**
- ✅ Generate analysis documents only in `.fsa/analysis/`
- ❌ Do not generate temporary markdown files elsewhere

## Core Principles

### 3-Layer Lean Analysis

1. Requirement split + terminology confirmation
2. Reference code discovery
3. Implementation summary (high-level, no low-level coding detail)

### Acceleration Strategy

- **Parallelize** independent requirement analysis
- **Focus on critical points** and avoid low-value detail
- **Prefer references** to existing implementations
- **Clarify terms early** to reduce rework

### Strict Validation Rules

Every step must satisfy:
1. **Evidence-based**: cite real files and code
2. **Verifiable**: provide paths and concrete references
3. **Zero hallucination**: no guessing or invented facts
4. **Cross-consistent**: ensure consistency across generated docs
5. **Explicit uncertainty**: mark unknowns as `[Need Clarification: ...]`

If repository evidence is insufficient:
- Use local code/docs first
- Treat MCP output as best-practice guidance, not proof that code already exists

## Execution Steps

### Step 0: Requirement Enrichment and Spec Generation (Optional)

#### Input Types

- Direct text
- Markdown/text files
- Multiple file paths
- URLs (must be fetched and parsed using available URL/MCP tools)
- Mixed input

If both `$ARGUMENTS` and `.fsa/analysis/requirements.md` are missing, report insufficient input.

#### Enrichment Flow

When user input is provided through `$ARGUMENTS`:
1. Parse each token as file, URL, or plain text
2. Merge content in input order with source trace
3. Generate structured requirements including:
   - Overview and scope
   - User stories and acceptance criteria
   - Functional and non-functional requirements
   - Data model (if applicable)
   - User flow, assumptions, and constraints
4. Mark unresolved items with `[Need Clarification: ...]` (max 3)
5. Save to `.fsa/analysis/requirements.md` with timestamp/source/version notes
6. Tag impacts by frontend/backend/shared when multiple projects are involved

### Step 1: Initialize Context

Run `{SCRIPT}` and parse:
- `project_type`, `project_name`, `local_path`
- `frontend_paths`, `backend_paths`

Load base docs from current repository:
- `.fsa/analysis/requirements.md` (or user-provided requirements)
- `.fsa/memory/constitution.md` if present
- `.fsa/templates/paradigm-guide.md` if present

For each related project path:
- If analysis docs exist, read relevant files in `.fsa/analysis/`
- Otherwise, perform targeted code scanning for API contracts, data models, interfaces, shared types, components/services, and config files

### Step 2: Layer 1 - Requirement Split and Terminology Confirmation

Generate `.fsa/analysis/01-requirement-split.md` with:
- Original requirement summary
- Critical term confirmation table
- Frontend requirements
- Backend requirements
- Shared requirements requiring coordination
- Open clarification checklist

### Step 3: Layer 2 - Reference Code Discovery

Generate `.fsa/analysis/02-reference-code.md` with:
- Similar existing features
- Reusable modules/components/services
- API and schema references
- Conventions and patterns worth following
- Gaps and risks

### Step 4: Layer 3 - Implementation Summary

Generate `.fsa/analysis/03-implementation-summary.md` with:
- Recommended implementation direction
- Integration boundaries and dependencies
- Validation/testing strategy
- Delivery sequencing and rollout notes

### Step 5: Final Consolidation

Generate `.fsa/analysis/analysis-report.md` including:
- Requirement summary
- Cross-layer findings
- Key risks and assumptions
- Required clarifications
- Recommended next step: `/fsa.plan`

## Quality Checks

Before finishing, verify:
- All generated files exist in `.fsa/analysis/`
- Each major requirement maps to frontend/backend/shared ownership
- References point to real files or explicit external sources
- Clarifications are explicit and minimal
- No source code files were modified

## Behavior Rules

- **Read-only**: do not modify source code
- **Document-first**: prefer existing docs before code scanning
- **Evidence-first**: never claim without verifiable reference
- **Cross-stack aware**: include impacts on related projects
- **Actionable output**: analysis must directly support planning

## Context

{ARGS}
