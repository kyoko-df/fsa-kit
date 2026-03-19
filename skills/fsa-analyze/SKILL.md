---
name: fsa-analyze
description: |
  Analyze requirements and generate a three-layer analysis package without CLI.
  Use when users need requirement split + terminology alignment, reference code discovery, and implementation summary.
  Creates documents under `.fsa/analysis/` by reading repository structure and source code directly.
  Supports direct text, Markdown files, and URLs.
---

# FSA Analyze - Requirement Analysis

Run requirement analysis directly with no CLI dependency.

## Triggers

- "analyze requirements"
- "requirement analysis"
- "fsa analyze" or "/fsa.analyze"
- "analyze this feature"
- "document requirements"
- "create analysis report"

## Quick Checks

```bash
# Check FSA initialization
ls .claude/.fsa/ 2>/dev/null || ls .codex/.fsa/ 2>/dev/null || echo "FSA is not initialized"

# Check existing analysis folder
ls .claude/.fsa/analysis/ 2>/dev/null || ls .codex/.fsa/analysis/ 2>/dev/null
```

## Prerequisites

- FSA has been initialized (`.claude/.fsa/` or `.codex/.fsa/`)
- `project-info.json` exists
- Requirement input is provided (file, text, or URL)

## Supported Input Formats

This skill accepts:

1. **Direct text** in chat
2. **Markdown files** such as `requirements.md`, `prd.md`
3. **URL** to online documents
4. **Multiple files** separated by spaces
5. **Mixed input** of the above

## Three-Layer Structure

```
Layer 1: Requirement split + terminology alignment
    ↓
Layer 2: Reference code discovery
    ↓
Layer 3: Implementation summary
```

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

Read project metadata:
```bash
PROJECT_INFO=$(cat ${AGENT_DIR}/.fsa/project-info.json 2>/dev/null || echo "{}")
PROJECT_NAME=$(echo $PROJECT_INFO | grep -o '"name"[^,]*' | cut -d'"' -f4)
PROJECT_TYPE=$(echo $PROJECT_INFO | grep -o '"project_type"[^,]*' | cut -d'"' -f4)
PARADIGM=$(echo $PROJECT_INFO | grep -o '"paradigm"[^,]*' | cut -d'"' -f4)
```

Ensure analysis directory:
```bash
mkdir -p ${AGENT_DIR}/.fsa/analysis
```

### Step 2: Collect requirement input

**Option A: Direct text**
- Save user-provided requirement text to `.fsa/analysis/requirements.md`

**Option B: File input**
```bash
for file in $INPUT_FILES; do
  if [ -f "$file" ]; then
    cat "$file" >> ${AGENT_DIR}/.fsa/analysis/requirements.md
    echo -e "\n\n---\nSource: $file\n" >> ${AGENT_DIR}/.fsa/analysis/requirements.md
  fi
done
```

**Option C: URL input**
- Fetch document content from URL
- Save to requirements.md with source markers

### Step 3: Parse and enrich requirements

Read `.fsa/analysis/requirements.md` and extract:

1. **Functional requirements**
2. **Non-functional requirements**
3. **User stories**
4. **Data model details**

### Step 4: Layer 1 - Requirement split + terminology alignment

Create `.fsa/analysis/01-requirement-split.md`:

```markdown
# Layer 1: Requirement Split + Terminology Alignment

**Generated at**: [timestamp]
**Repository type**: [frontend/backend]
**Paradigm**: [paradigm]

## Original Requirements

[full content of requirements.md]

## Key Terminology Alignment

**Terms needing confirmation**:

| Term | Meaning in requirement | Exists in project | Existing term | Recommendation |
|------|-------------|---------------|----------|------|
| [term1] | [description] | ✅/❌ | [existing] | [reuse/new/clarify] |

## Frontend/Backend Responsibility Split

### Frontend Requirements
| Requirement ID | Description | Priority | Dependency |
|--------|------|--------|------|
| FE-001 | [requirement] | P1 | [dependency] |

### Backend Requirements
| Requirement ID | Description | Priority | Dependency |
|--------|------|--------|------|
| BE-001 | [requirement] | P1 | [dependency] |

### Shared Requirements
| Requirement ID | Description | Frontend part | Backend part | API contract |
|--------|------|---------|---------|---------|
| FS-001 | [requirement] | [frontend work] | [backend work] | [API/contract] |

## Open Questions
- [ ] [item]: [reason]
```

Terminology discovery:
```bash
# Search class/interface/type names
grep -r "class.*[Tt]erm" --include="*.ts" --include="*.js" --include="*.java" --include="*.rs" . 2>/dev/null | head -20

# Search DB schemas
find . -name "*.sql" -o -name "*schema*" | head -10
```

### Step 5: Layer 2 - Reference code discovery

Create `.fsa/analysis/02-reference-code.md`:

```markdown
# Layer 2: Reference Code Discovery

**Generated at**: [timestamp]

## [REQ-001]: [Requirement Description]

### Similar Feature References

**Discovered implementations**:
- **File**: `[path]`
- **Behavior**: [what it does]
- **Reusability**: [high/medium/low]
- **Reuse method**: [direct/extend/reference]

### Reusable Code

| Type | Path | Purpose | Reuse Method |
|------|------|------|----------|
| Component | [path] | [purpose] | [method] |
| Service | [path] | [purpose] | [method] |
| Utility | [path] | [purpose] | [method] |

### Related API / Data Model
- **API**: `[endpoint]` - [purpose]
- **Model**: `[path]` - [purpose]

### Not Found
- ❌ [capability]: requires new implementation

---
```

Code search commands:
```bash
KEYWORDS="[extracted from requirement]"

grep -r "$KEYWORDS" --include="*.ts" --include="*.tsx" --include="*.js" --include="*.java" --include="*.rs" ./src 2>/dev/null | head -20

grep -r "@GetMapping\|@PostMapping\|@RequestMapping\|router.get\|app.get" --include="*.java" --include="*.ts" --include="*.js" . 2>/dev/null | head -20

grep -r "interface\|type\|class.*Entity\|@Entity" --include="*.ts" --include="*.java" ./src 2>/dev/null | head -20
```

### Step 6: Layer 3 - Implementation summary

Create `.fsa/analysis/03-implementation-summary.md`:

```markdown
# Layer 3: Implementation Summary

**Generated at**: [timestamp]

## 1. Solution Overview

- Solution type: [new feature / modify existing / integration]
- Systems involved: [frontend/backend/database]
- Tech stack: [existing/no additions]

## 2. Per-Requirement Plan

| Requirement ID | Approach | Module | Reference Code | Risk |
|--------|----------|------|----------|------|
| [ID] | [new/modify/reuse] | [module] | [path]/none | [L/M/H] |

## 3. New/Modified Files

- **New**:
  - `[path]` - [purpose]
- **Modified**:
  - `[path]` - [reason]

## 4. Dependencies and Risks

- **New dependency**: [package] - [purpose]
- **Risks**:
  - [risk] - [impact] - [mitigation]
```

### Step 7: Generate analysis report

Create `.fsa/analysis/analysis-report.md`:

```markdown
# Analysis Report

**Date**: [date]
**Project**: [name]
**Type**: [frontend/backend]

## Summary

- Total requirements: [N]
- Frontend: [N]
- Backend: [N]
- Shared: [N]

## Key Findings

### Requirements
[summary]

### Reference Code
- Found: [N] reusable components/modules
- New implementation needed: [N]

### Implementation Strategy
[high-level strategy]

## Risk Assessment

| Risk | Level | Mitigation |
|------|------|----------|
| [risk] | [H/M/L] | [action] |

## Clarifications Needed

- [ ] [item1]: [question]
- [ ] [item2]: [question]

## Next Steps

1. Resolve clarifications
2. /fsa.plan - generate implementation plan
```

### Step 8: Interactive clarification

If uncertainty exists, ask users:

```
Analysis completed. [N] items need clarification:

Q1: [requirement/terminology question]
Context: [related section]
Options:
A. [option A]
B. [option B]
C. [custom]

Your answer: _
```

Update generated docs after receiving clarifications.

## Output Summary

```
✅ Analysis completed

📁 Generated documents:
├── .fsa/analysis/
│   ├── requirements.md
│   ├── 01-requirement-split.md
│   ├── 02-reference-code.md
│   ├── 03-implementation-summary.md
│   └── analysis-report.md

📊 Stats:
- Total requirements: [N]
- Frontend: [N] | Backend: [N] | Shared: [N]
- Reference code matches: [N]
- Terms needing clarification: [N]

⚠️ Clarification needed:
- [list]

🎯 Next step: /fsa.plan
```

## Code Search Strategy

### Find similar features

```bash
find ./src -type f \( -name "*.ts" -o -name "*.tsx" -o -name "*.js" -o -name "*.java" -o -name "*.rs" \) -exec grep -l "[keyword]" {} \;

find ./src -name "*[Ff]eature*" -o -name "*[Mm]odule*" | head -20

find ./src -type d -name "components" -o -name "services" -o -name "pages" | head -10
```

### Find API endpoints

```bash
find . -name "*.java" -exec grep -l "@RestController\|@RequestMapping" {} \;

find . -name "*.ts" -o -name "*.js" | xargs grep -l "router\|app\.(get|post|put|delete)" | head -10

find . -name "*.rs" | xargs grep -l "#\[get\|#\[post\|#\[route" | head -10
```

### Find data models

```bash
# TypeScript interfaces/types
grep -r "^interface\|^type " --include="*.ts" ./src 2>/dev/null | head -30

# Java entities
find . -name "*.java" -exec grep -l "@Entity\|class.*Entity" {} \;

# Rust structs
find . -name "*.rs" | xargs grep -l "^pub struct\|^struct" | head -10
```

## Multi-Project Analysis

If `project-info.json` contains `frontend_paths` or `backend_paths`:

1. **Read related project analysis**:
```bash
for path in ${frontend_paths[@]}; do
  if [ -f "$path/${AGENT_DIR}/.fsa/analysis/analysis-report.md" ]; then
    echo "Found analysis in $path"
  fi
done
```

2. **Cross-check APIs**:
   - Compare frontend calls and backend endpoints
   - Identify mismatches
   - Document shared contracts

3. **Align data models**:
   - Compare type definitions
   - Identify inconsistencies
   - Propose alignment actions

## Validation

```bash
# Verify generated documents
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
    echo "❌ $(basename $doc) - missing"
  fi
done
```

## Paradigm-Specific Analysis

### None (default)
Focus on:
- Functional requirements and implementation approach
- Code structure and module boundaries
- Tech choices and architecture decisions

### Custom paradigms
Based on `templates/paradigms.json`:
- Analyze according to paradigm-specific focus areas
- Output docs in paradigm template structures

## Troubleshooting

**Issue**: Requirement file not found  
**Fix**: Ask user for text input or file path

**Issue**: No reference code found  
**Fix**: Mark as new implementation and continue

**Issue**: Cross-project dependency unclear  
**Fix**: Document assumptions and mark for clarification
