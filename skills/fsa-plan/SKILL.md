---
name: fsa-plan
description: |
  Generate paradigm-specific implementation documents without CLI.
  Use when users need detailed design and delivery planning.
  Builds output from analysis documents directly.
  Creates documents under `.fsa/paradigm/`.
---

# FSA Plan - Implementation Planning

Generate implementation documents from completed analysis outputs.

## Triggers

- "generate implementation plan"
- "create design document"
- "fsa plan" or "/fsa.plan"
- "create requirement docs"
- "generate technical design"
- "plan this feature"

## Quick Checks

```bash
# Check analysis report
ls .claude/.fsa/analysis/analysis-report.md 2>/dev/null || ls .codex/.fsa/analysis/analysis-report.md 2>/dev/null || echo "Analysis not found - run analyze first"

# Check paradigm from project info
cat .claude/.fsa/project-info.json 2>/dev/null | grep paradigm || cat .codex/.fsa/project-info.json 2>/dev/null | grep paradigm
```

## Prerequisites

- FSA is initialized (`.claude/.fsa/` or `.codex/.fsa/`)
- Analysis is complete (`analysis-report.md` exists)
- Paradigm is set in `project-info.json`

## Workflow

### Step 1: Initialize context

Detect assistant directory:

```bash
if [ -d ".claude/.fsa" ]; then
  AGENT_DIR=".claude"
elif [ -d ".codex/.fsa" ]; then
  AGENT_DIR=".codex"
else
  echo "Error: FSA is not initialized"
  exit 1
fi
```

Read project info:

```bash
PROJECT_INFO=$(cat ${AGENT_DIR}/.fsa/project-info.json 2>/dev/null || echo "{}")
PROJECT_NAME=$(echo $PROJECT_INFO | grep -o '"name"[^,]*' | cut -d'"' -f4)
PROJECT_TYPE=$(echo $PROJECT_INFO | grep -o '"project_type"[^,]*' | cut -d'"' -f4)
PARADIGM=$(echo $PROJECT_INFO | grep -o '"paradigm"[^,]*' | cut -d'"' -f4)
```

Ensure paradigm directory:

```bash
mkdir -p ${AGENT_DIR}/.fsa/paradigm
```

### Step 2: Load analysis inputs

```bash
ANALYSIS_REPORT="${AGENT_DIR}/.fsa/analysis/analysis-report.md"
REQUIREMENTS="${AGENT_DIR}/.fsa/analysis/requirements.md"
REQ_SPLIT="${AGENT_DIR}/.fsa/analysis/01-requirement-split.md"
REF_CODE="${AGENT_DIR}/.fsa/analysis/02-reference-code.md"
IMPL_SUMMARY="${AGENT_DIR}/.fsa/analysis/03-implementation-summary.md"

if [ ! -f "$ANALYSIS_REPORT" ]; then
  echo "Error: analysis report not found. Run analyze first."
  exit 1
fi
```

Load constitution if present:

```bash
CONSTITUTION="${AGENT_DIR}/.fsa/memory/constitution.md"
if [ -f "$CONSTITUTION" ]; then
  echo "Loading constitution..."
fi
```

### Step 3: Resolve output by paradigm

| Paradigm | Output | Template |
|------|----------|------|
| `none` | generic plan | built-in template |
| custom | files in `paradigms.json` | custom template |

Read custom paradigm config:

```bash
PARADIGMS_CONFIG="templates/paradigms.json"
if [ -f "$PARADIGMS_CONFIG" ]; then
  PARADIGM_CONFIG=$(jq ".paradigms[\"$PARADIGM\"]" "$PARADIGMS_CONFIG")
  OUTPUT_FILES=$(echo "$PARADIGM_CONFIG" | jq -r '.output_files[]')
  TEMPLATE_PATH=$(echo "$PARADIGM_CONFIG" | jq -r '.template_path')
fi
```

### Step 4: Generate documents

#### `none` paradigm

Create `.fsa/paradigm/plan.md`:

```markdown
# Implementation Plan

**Project**: [name]
**Date**: [date]
**Paradigm**: None

## ⚠️ Development Constraints

**Existing-code protection**:
- ❌ Do not change existing business logic
- ❌ Do not broadly refactor existing code
- ✅ Implement new features in new files/modules
- ✅ Reuse existing tools, components, and services
- ✅ Minimize intrusive changes

## Overview

### System Description
[from analysis]

### Key Features
[from requirements]

## Task List

- [ ] [task 1]
- [ ] [task 2]
- [ ] [task 3]

## Implementation Notes

**Tech stack**: [from analysis]

**Existing patterns**:
- [pattern 1]: [location]
- [pattern 2]: [location]

**Reuse**:
- Components: [list]
- Utilities: [list]
- Services: [list]
```

#### Custom paradigms

Based on `templates/paradigms.json`:

1. Read template:

```bash
TEMPLATE_FILE="templates/${TEMPLATE_PATH}/paradigm.md"
if [ -f "$TEMPLATE_FILE" ]; then
  TEMPLATE_CONTENT=$(cat "$TEMPLATE_FILE")
fi
```

2. Fill template variables:
- `{{project_name}}` → project name
- `{{project_type}}` → project type
- `{{paradigm}}` → current paradigm
- `{{date}}` → current date
- `{{ai_agent}}` → selected assistant

3. Generate output files listed in `output_files`.

### Step 5: Collect code context when needed

If some template fields cannot be filled from analysis, collect from source:

```bash
find ./src -type f \( -name "*.ts" -o -name "*.tsx" -o -name "*.js" -o -name "*.java" -o -name "*.rs" \) | head -20
cat ./src/utils/api.ts 2>/dev/null
cat ./src/components/common/Button.tsx 2>/dev/null
```

Extract patterns:
- State management style
- API client style
- Component structure
- Error-handling pattern

### Step 6: Cross-project coordination

For full-stack with related repositories:

1. Read related plans:

```bash
for path in ${frontend_paths[@]}; do
  cat "$path/${AGENT_DIR}/.fsa/paradigm/plan.md" 2>/dev/null
done
```

2. Align API contracts:
- Ensure frontend calls match backend endpoints
- Document request/response types
- Note version expectations

3. Sync data models:
- Compare type definitions
- Document transformations
- Note validation rules

### Step 7: Finalize documents

Add metadata:

```markdown
---
generated: [ISO timestamp]
version: 1.0
analysis_ref: [analysis-report.md path]
paradigm: [paradigm]
---
```

Validate:
- All requirements are covered
- Reference code is linked
- Constraints are documented
- Next actions are clear

## Output Summary

```
✅ Plan generated

📁 Generated documents:
├── .fsa/paradigm/
│   └── [plan.md|spec.md|custom docs]

📊 Metrics:
- Covered requirements: [N]
- User stories: [N]
- Technical design sections: [N]
- Implementation phases: [N]

🔧 Integrated context:
- Existing patterns: [N]
- Reusable components: [N]
- Reference code links: [N]

✅ Validation:
- Template compliance: ✅
- Content completeness: ✅
- Cross-stack alignment: ✅

🚀 Next step: implement based on this plan
```

## Custom Paradigm Extension

### Add a custom paradigm

1. Edit `templates/paradigms.json`:

```json
{
  "paradigms": {
    "my-paradigm": {
      "name": "My Paradigm",
      "description": "Paradigm description",
      "applicable_to": ["frontend", "backend"],
      "output_files": ["my-doc.md"],
      "template_path": "paradigms/my-paradigm"
    }
  }
}
```

2. Create template file `templates/paradigms/my-paradigm/paradigm.md`.
3. Select this custom paradigm during `fsa-init`.

## Validation

```bash
ls ${AGENT_DIR}/.fsa/paradigm/*.md
grep -q "## ⚠️ Development Constraints" ${DOCUMENT} && echo "✅ has constraints"
grep -q "## Overview\|## 1. Requirements" ${DOCUMENT} && echo "✅ has structure"
```

## Troubleshooting

**Issue**: Analysis report not found  
**Fix**: Run `fsa-analyze` first

**Issue**: Paradigm not set  
**Fix**: Check `project-info.json` or ask user to set paradigm

**Issue**: Incomplete template fields  
**Fix**: Collect more source context or mark fields as `[TBD]`

**Issue**: Cross-project alignment failed  
**Fix**: Document differences and flag for manual review

**Issue**: Custom template not found  
**Fix**: Check `templates/paradigms.json` and template path
