---
name: fsa-autoplan
description: |
  Run the full analyze → plan workflow automatically without CLI.
  Use when users need a fast implementation plan from requirement input.
  Generates complete outputs in `.fsa/analysis/` and `.fsa/paradigm/`.
  Supports direct text, Markdown files, URLs, and mixed input.
---

# FSA Autoplan - One-Click Analyze to Plan

Automatically execute the full flow from requirement intake to implementation planning.

## Triggers

- "autoplan"
- "one-click plan generation"
- "fsa autoplan" or "/fsa.autoplan"
- "auto analyze and plan"
- "quickly generate solution"
- "full workflow planning"

## Quick Checks

```bash
# Check FSA initialization
ls .claude/.fsa/ 2>/dev/null || ls .codex/.fsa/ 2>/dev/null || echo "FSA is not initialized"

# Check existing outputs
ls .claude/.fsa/analysis/ 2>/dev/null || ls .codex/.fsa/analysis/ 2>/dev/null
ls .claude/.fsa/paradigm/ 2>/dev/null || ls .codex/.fsa/paradigm/ 2>/dev/null
```

## Prerequisites

- FSA is initialized (`.claude/.fsa/` or `.codex/.fsa/`)
- `project-info.json` exists
- Optional requirement input (file, text, or URL)

## Input Formats

1. Direct text in chat
2. Markdown files (`requirements.md`, `prd.md`, etc.)
3. URL to online documents
4. Multiple file paths
5. Mixed format input
6. No input (infer from current codebase)

## Automation Principles

- **Speed first**: avoid stopping on non-critical decisions
- **Smart defaults**: prefer best-practice and existing code patterns
- **Record assumptions**: document every automatic decision
- **No hallucination**: only reference files and paths that actually exist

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

Ensure output directories:

```bash
mkdir -p ${AGENT_DIR}/.fsa/analysis
mkdir -p ${AGENT_DIR}/.fsa/paradigm
```

### Step 2: Collect requirements

**Option A: user input provided**
- File input: read and persist into `requirements.md`
- URL input: fetch and persist
- Text input: persist directly

**Option B: auto-discovery**

```bash
for file in requirements.md prd.md PRD.md docs/requirements.md; do
  if [ -f "$file" ]; then
    echo "Found requirement file: $file"
    cp "$file" ${AGENT_DIR}/.fsa/analysis/requirements.md
    break
  fi
done
```

**Option C: infer from codebase**
- If no requirement file exists, infer requirements from current code and architecture
- Mark generated requirements as inferred assumptions

### Step 3: Run Analyze automatically

Generate:
- `.fsa/analysis/01-requirement-split.md`
- `.fsa/analysis/02-reference-code.md`
- `.fsa/analysis/03-implementation-summary.md`
- `.fsa/analysis/analysis-report.md`

Expected content:
- Requirement split by frontend/backend/shared scopes
- Terminology alignment table
- Reference code with reuse strategy
- Implementation approach and risks
- Assumptions and automatic decision log

### Step 4: Run Plan automatically

Load analysis outputs:

```bash
ANALYSIS_REPORT="${AGENT_DIR}/.fsa/analysis/analysis-report.md"
REQUIREMENTS="${AGENT_DIR}/.fsa/analysis/requirements.md"
REQ_SPLIT="${AGENT_DIR}/.fsa/analysis/01-requirement-split.md"
REF_CODE="${AGENT_DIR}/.fsa/analysis/02-reference-code.md"
IMPL_SUMMARY="${AGENT_DIR}/.fsa/analysis/03-implementation-summary.md"
```

Generate paradigm output:

- `none` paradigm → `.fsa/paradigm/plan.md`
- custom paradigm → outputs configured in `templates/paradigms.json`

Template variables to fill:
- `{{project_name}}`
- `{{project_type}}`
- `{{paradigm}}`
- `{{date}}`
- `{{ai_agent}}`

### Step 5: Collect extra code context when needed

```bash
find ./src -type f \( -name "*.ts" -o -name "*.tsx" -o -name "*.js" -o -name "*.java" -o -name "*.rs" \) | head -20
cat ./src/utils/api.ts 2>/dev/null
cat ./src/components/common/Button.tsx 2>/dev/null
```

Extract and reuse:
- State management pattern
- API client pattern
- Component composition pattern
- Error-handling pattern

### Step 6: Cross-project alignment

For full-stack repositories:
- Read related project plans
- Align frontend calls with backend endpoints
- Document request/response contracts
- Align shared data models and validation rules

### Step 7: Add metadata

Append metadata to generated docs:

```markdown
---
generated: [ISO timestamp]
version: 1.0
analysis_ref: [analysis-report path]
paradigm: [paradigm]
generator: fsa-autoplan
automation_level: high
---
```

### Step 8: Produce summary

Output includes:
- generated file list
- counts (requirements, stories, technical sections)
- auto decision summary
- low-confidence decisions requiring review

## Output Summary

```
✅ Autoplan completed

📁 Generated documents:
├── .fsa/analysis/
│   ├── requirements.md
│   ├── 01-requirement-split.md
│   ├── 02-reference-code.md
│   ├── 03-implementation-summary.md
│   └── analysis-report.md
└── .fsa/paradigm/
    └── [plan.md|spec.md|custom docs]

✅ Validation:
- templates: pass
- content completeness: pass
- cross-stack alignment: pass

🚀 Next step: review docs, then start implementation
```

## Paradigm Handling

### `none`
- Baseline requirement coverage
- Simple actionable task list
- Necessary implementation notes

### custom paradigm
- Follow paradigm-specific focus from configuration
- Generate documents in template-defined structure
- Include paradigm-specific constraints and sections

## Validation

```bash
documents=(
  "${AGENT_DIR}/.fsa/analysis/requirements.md"
  "${AGENT_DIR}/.fsa/analysis/01-requirement-split.md"
  "${AGENT_DIR}/.fsa/analysis/02-reference-code.md"
  "${AGENT_DIR}/.fsa/analysis/03-implementation-summary.md"
  "${AGENT_DIR}/.fsa/analysis/analysis-report.md"
)

for doc in "${documents[@]}"; do
  if [ -f "$doc" ]; then
    echo "✅ $(basename $doc)"
  else
    echo "❌ Missing: $(basename $doc)"
  fi
done
```

## Troubleshooting

**Issue**: FSA is not initialized  
**Fix**: Run `fsa-init` first

**Issue**: Requirement input is empty and auto-discovery fails  
**Fix**: Infer from codebase and mark assumptions, or request user input

**Issue**: No reference code found  
**Fix**: Mark as new implementation and continue

**Issue**: Cross-project alignment failed  
**Fix**: Document differences and flag for manual review

**Issue**: Paradigm is missing  
**Fix**: Use `none` paradigm as fallback
