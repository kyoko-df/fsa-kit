---
name: fsa-constitution
description: |
  Create or update the project constitution (principles, development rules, quality gates) without CLI.
  Use when users need `.fsa/memory/constitution.md` for governance and execution standards.
  Includes core principles, workflows, quality controls, and cross-stack coordination rules.
  Runs directly on repository context without `fsa` CLI.
---

# FSA Constitution - Project Governance

Create or refresh a constitution document to define project development rules.

## Triggers

- "create project constitution"
- "establish project principles"
- "set development standards"
- "fsa constitution" or "/fsa.constitution"
- "define quality standards"
- "set project governance"

## Quick Checks

```bash
# Check if constitution exists
ls .claude/.fsa/memory/constitution.md 2>/dev/null || ls .codex/.fsa/memory/constitution.md 2>/dev/null

# Check if FSA is initialized
ls .claude/.fsa/ 2>/dev/null || ls .codex/.fsa/ 2>/dev/null || echo "FSA is not initialized"
```

## Prerequisites

Required project structure:
- `.claude/.fsa/` or `.codex/.fsa/`
- `project-info.json` (created during initialization)

If not initialized, run `fsa-init` first.

## Workflow

### Step 1: Detect project context

Find assistant directory:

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

Detect stack if not explicit:

```bash
if [ -f "package.json" ]; then
  if grep -q "react" package.json; then
    FRAMEWORK="React"
  elif grep -q "vue" package.json; then
    FRAMEWORK="Vue"
  fi
fi

if [ -f "Cargo.toml" ]; then
  STACK="Rust"
elif [ -f "pom.xml" ]; then
  STACK="Java/Maven"
elif [ -f "requirements.txt" ]; then
  STACK="Python"
fi
```

### Step 2: Check existing constitution

```bash
CONSTITUTION_FILE="${AGENT_DIR}/.fsa/memory/constitution.md"

if [ -f "$CONSTITUTION_FILE" ]; then
  echo "Existing constitution found"
  head -20 "$CONSTITUTION_FILE"
fi
```

### Step 3: Build constitution interactively

Ask up to 5 key questions:

1. **Quality standard**
- Strict (high coverage, mandatory checks, type checks)
- Balanced (core tests, selective checks)
- Minimal (manual verification accepted)

2. **Test strategy**
- Full (unit + integration + E2E)
- Standard (unit + integration)
- Basic (unit only)

3. **Code review policy**
- Mandatory review for all changes
- Required for complex changes
- Optional self-merge

4. **Documentation level**
- Full (API docs + README + inline notes)
- Standard (README + key notes)
- Minimal (README only)

5. **Architecture style**
- Strict layered/SOLID
- Pragmatic clean architecture
- Flexible approach

### Step 4: Generate constitution content

```markdown
# Project Constitution: [project name]

**Created**: [date]
**Last Updated**: [date]
**Version**: 1.0
**Project Type**: [frontend/backend/fullstack]
**Paradigm**: [none/custom]

## Project Identity

### Purpose
[brief statement]

### Technology Stack
- [stack/framework/tools]

### Related Projects
[if fullstack: links/paths]

## Core Principles

### Code Quality (MUST)
- [ ] [rule 1]
- [ ] [rule 2]
- [ ] [rule 3]

### Architecture (MUST)
- [ ] [rule 1]
- [ ] [rule 2]

### Testing (MUST/SHOULD/MAY)
- [ ] [rule 1]
- [ ] [rule 2]

### Documentation (MUST/SHOULD/MAY)
- [ ] [rule 1]
- [ ] [rule 2]

### Security (MUST)
- [ ] [rule 1]
- [ ] [rule 2]

### Performance (SHOULD)
- [ ] [rule 1]
- [ ] [rule 2]

## Development Workflow

### Branch Strategy
- `main`: production-ready
- `develop`: integration branch
- `feature/*`: feature work
- `fix/*`: bug fixes

### Commit Message Format
`type(scope): description`

### Pull Request Requirements
- [ ] clear description and acceptance criteria
- [ ] CI checks pass
- [ ] required approvals completed
- [ ] no merge conflicts

## Quality Gates

### Definition of Done
- [ ] feature matches specification
- [ ] tests added and passing
- [ ] documentation updated
- [ ] review completed
- [ ] lint/type checks pass

### Test Requirements
- Unit tests: [coverage target]
- Integration tests: [expected scope]
- E2E tests: [expected scope]

## Cross-Stack Coordination

### API Contracts
- API spec ownership
- Versioning rules
- Change documentation requirements

### Data Models
- Shared model consistency
- Mapping documentation
- Validation parity

## Change Log

### Version 1.0 ([date])
- Initial constitution created
- Core principles established
- Quality gates defined
```

### Step 5: Multi-project sync

If `project-info.json` has `frontend_paths` or `backend_paths`:

1. Read related constitutions:

```bash
for path in ${frontend_paths[@]}; do
  if [ -f "$path/${AGENT_DIR}/.fsa/memory/constitution.md" ]; then
    echo "Constitution found at $path"
  fi
done
```

2. Identify shared principles:
- API contract standards
- Data model consistency
- Error-handling alignment
- AuthN/AuthZ consistency

3. Update cross-stack section with related paths and integration points.

### Step 6: Write constitution file

```bash
mkdir -p ${AGENT_DIR}/.fsa/memory

cat > ${CONSTITUTION_FILE} << 'EOF'
[constitution content]
EOF

if [ -f "$CONSTITUTION_FILE" ]; then
  echo "✅ Constitution created"
fi
```

### Step 7: Update project metadata

Add constitution reference to `project-info.json`:

```json
{
  "constitution_version": "1.0",
  "constitution_updated": "[ISO timestamp]"
}
```

## Output Summary

```
✅ Constitution established

📁 Location: [AGENT_DIR]/.fsa/memory/constitution.md

📋 Core principles:
- [principles list]

🚪 Quality gates:
- [gates list]

🔄 Cross-stack coordination:
- [if applicable, list sync points]

🎯 Next step: /fsa.analyze
```

## Paradigm-Specific Guidance

### `none`

Keep it lightweight:
- baseline quality standards
- simple workflow
- practical documentation requirements

### custom paradigm

Based on paradigm config in `templates/paradigms.json`:
- emphasize paradigm-specific concerns
- include paradigm-specific coding and testing rules

## Validation

```bash
ls -la ${AGENT_DIR}/.fsa/memory/constitution.md
head -50 ${AGENT_DIR}/.fsa/memory/constitution.md
grep -q "# Project Constitution" ${CONSTITUTION_FILE} && echo "✅ valid constitution"
grep -q "## Core Principles" ${CONSTITUTION_FILE} && echo "✅ core principles present"
grep -q "## Quality Gates" ${CONSTITUTION_FILE} && echo "✅ quality gates present"
```

## Troubleshooting

**Issue**: Project not initialized  
**Fix**: Run `fsa-init` first

**Issue**: Constitution already exists  
**Fix**: Update current file or create a new version section

**Issue**: Missing project metadata  
**Fix**: Detect from repo structure and fill defaults
