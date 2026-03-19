---
description: Generate paradigm documents from analysis artifacts, reading code only when necessary
scripts:
  sh: scripts/check-prerequisites.sh --json --require-project-info --require-analysis
---

## User Input

```text
$ARGUMENTS
```

Before continuing, you **must** consider user input (if provided).

## Goal

Generate paradigm-specific documents from analysis artifacts (`plan.md` for `none`, or custom paradigm outputs).

**⚠️ Required output location**
- ✅ Generate paradigm documents **only** in `.fsa/paradigm/`
- ❌ Do not generate temporary markdown files in any other location
- ❌ Do not create temporary docs in project root or unrelated folders

## Execution Steps

### 1. Initialize Context

Run `{SCRIPT}` from repository root and parse JSON:
- `project_type` (`frontend`/`backend`)
- `project_name`
- `paradigm` (`none` or custom)
- `local_path` (current repository path)
- `frontend_paths` (related frontend project paths)
- `backend_paths` (related backend project paths)
- `spec_file` (`requirements.md` path)
- `analysis_file` (`analysis-report.md` path)

### 2. Load Required Documents

**Load analysis report**:
- Read `.fsa/analysis/analysis-report.md`
- Extract paradigm-relevant findings
- Extract requirement breakdown, architecture, and dependency analysis

**Load requirements**:
- Read `.fsa/analysis/requirements.md`
- Extract user stories and acceptance criteria
- Extract functional/non-functional requirements, data models, and flows

**Load paradigm guide**:
- Read `.fsa/templates/paradigm-guide.md`
- Resolve template structure and required sections

**Load related project documents** (based on `frontend_paths` and `backend_paths`):

For each related project path:
1. **Check whether analysis docs exist**:
   - `{project_path}/.fsa/analysis/`
   - `{project_path}/.fsa/analysis/analysis-report.md`

2. **If analysis docs exist**:
   - Read `{project_path}/.fsa/analysis/analysis-report.md`
   - Read `{project_path}/.fsa/paradigm/` docs if present
   - Extract API contracts, data models, and interface definitions

3. **If analysis docs are missing**:
   - Do not directly scan entire repositories by default
   - Mark missing prerequisites in current plan document
   - Recommend running `/fsa.analyze` and `/fsa.plan` in that project first
   - If a critical fact is needed and unavailable in docs, minimally inspect only specific code with clear source/risk notes

### 3. Optional Fallback: Read Code When Docs Are Insufficient

Default behavior is document-first. Enter fallback mode only if all are true:
- Required fields cannot be completed from analysis/requirements/paradigm docs
- Those fields are mandatory and cannot be postponed as clarifications
- User has not explicitly forbidden code reading during planning

In fallback mode, perform **limited** code reading:

**Frontend focus**:
- Component architecture and patterns
- State management approach
- Routing setup
- API client patterns
- Styling approach
- Testing patterns

**Backend focus**:
- Service-layer architecture
- Data access patterns
- API endpoint structure
- Authentication/authorization patterns
- Error handling strategy
- Testing patterns

Extract reusable knowledge:
- Existing utility functions
- Common conventions and patterns
- Reusable components/services
- Configuration/deployment patterns

Use MCP knowledge sources for:
- Internal component documentation
- Tech stack best practices
- Architecture standards
- Domain knowledge
- Team conventions

### 4. Generate Paradigm Documents

Generate output according to selected paradigm.

**⚠️ Stability-first principle for existing code**

At the top of generated paradigm documents, include constraints:

```markdown
## ⚠️ Development Constraints

**Existing Code Protection**:
- ❌ Do not modify existing business logic
- ❌ Do not refactor existing code in this phase
- ✅ Implement new features in new files/modules
- ✅ Reuse existing utilities/components/services by reference
- ✅ Keep integration changes minimal
- ✅ Preserve backward compatibility

**Code Reuse Strategy**:
- ✅ Directly call existing utilities/clients/services
- ✅ Reuse existing UI/business components
- ✅ Extend through inheritance where appropriate
- ✅ Use dependency injection to consume existing services
- ❌ Avoid copy-paste duplication of existing logic

**Rationale**:
- Minimize project risk
- Prioritize system stability over optimization
- Reduce unintended side effects
- Improve maintainability through reuse
```

For `none` paradigm:
- Generate `.fsa/paradigm/plan.md` from base plan template

For custom paradigms:
- Read config from `templates/paradigms.json`
- Load `templates/${template_path}/paradigm.md`
- Replace variables:
  - `{{project_name}}`
  - `{{project_type}}`
  - `{{paradigm}}`
  - `{{date}}`
  - `{{ai_agent}}`
- Save files listed in `output_files` under `.fsa/paradigm/`

## 5. Completion Report

Output a summary:

```markdown
# Plan Generation Summary

**Date**: [DATE]
**Repository Type**: [frontend/backend]
**Paradigm**: [none or custom]

## Generated Documents
- [x] [Document Name]: [Path]

## Document Metrics
- Total sections: [N]
- Covered requirements: [N]
- User stories: [N]
- Technical designs: [N]
- Implementation patterns: [N]

## Knowledge Integration
- Existing patterns found: [N]
- Reusable components/services: [N]
- External references used: [N]

## Cross-Stack Coordination
[If full-stack]
- [x] Counterpart docs aligned
- [x] API contract alignment checked
- [x] Data model consistency checked

## Validation
- [x] Template compliance checked
- [x] Content completeness checked

## Next Steps
1. Review generated documents
2. Validate technical direction
3. Start implementation from plan
```

## Behavior Rules

- **🎯 Paradigm-specific**: Generate correct docs for selected paradigm
- **📝 Template-driven**: Follow template structure strictly
- **🔧 Knowledge-enhanced**: Prefer existing docs; use limited code reading only when required
- **📋 Comprehensive**: Cover all requirements and user stories
- **⚒️ Actionable**: Provide clear implementation guidance
- **🔄 Cross-stack aware**: Coordinate with related repositories when needed
- **✅ Validated**: Ensure correctness and completeness

## Context

{ARGS}
