---
name: fsa-init
description: |
  Initialize an FSA (Full-Stack AI-Assisted) project without installing the CLI.
  Use when users need to set up the FSA workspace, select an AI assistant, and choose a paradigm.
  Operates directly on the filesystem and creates assistant-specific folders, prompts, skills, config, and project metadata.
  Supports custom paradigms.
---

# FSA Init - Standalone Project Initialization

Initialize an FSA project directly without CLI dependencies.

## Triggers

- "initialize FSA project"
- "set up FSA environment"
- "configure AI assistant"
- "fsa init" or "/fsa.init"
- "set up full-stack AI workflow"

## Quick Checks

```bash
# Check whether FSA is already initialized
ls .claude/.fsa/ 2>/dev/null || ls .codex/.fsa/ 2>/dev/null

# Detect likely project type
ls package.json 2>/dev/null && echo "frontend project"
ls Cargo.toml 2>/dev/null && echo "Rust backend"
ls pom.xml 2>/dev/null && echo "Java backend"
```

## Prerequisites

- A supported assistant must be used: `claude` or `codex`
- `templates/paradigms.json` is available if custom paradigms are needed

## Steps

### Step 1: Detect or choose AI assistant

Detect existing assistant setup:

```bash
if [ -d ".claude" ]; then
  echo "Detected Claude"
  AI_ASSISTANT="claude"
elif [ -d ".codex" ]; then
  echo "Detected Codex"
  AI_ASSISTANT="codex"
else
  echo "No assistant directory detected"
fi
```

If none is detected, ask user to choose:
- Claude Code (create `.claude/`)
- Codex (create `.codex/`)

### Step 2: Determine project type

Auto-detect structure:

```bash
PROJECT_TYPE=""

if [ -f "package.json" ] || [ -f "vite.config.ts" ] || [ -d "src/components" ] || [ -d "app" ]; then
  PROJECT_TYPE="frontend"
fi

if [ -f "Cargo.toml" ] || [ -f "pom.xml" ] || [ -f "build.gradle" ] || [ -f "requirements.txt" ] || [ -f "pyproject.toml" ] || [ -d "src/main/java" ]; then
  if [ "$PROJECT_TYPE" = "frontend" ]; then
    PROJECT_TYPE="fullstack"
  else
    PROJECT_TYPE="backend"
  fi
fi

if [ -z "$PROJECT_TYPE" ]; then
  echo "Choose project type:"
  echo "1. frontend"
  echo "2. backend"
  echo "3. fullstack"
fi
```

### Step 3: Choose paradigm

**Available paradigms**:
| Paradigm | Use Case | Output |
|------|----------|----------|
| `none` | Flexible development | plan.md |

**Custom paradigms**:
Users can add paradigms in `templates/paradigms.json`.

Ask user:
- none
- custom paradigm (if configured in paradigms.json)

### Step 4: Create directories

Create assistant-specific FSA structure:

**Claude**:
```bash
mkdir -p .claude/.fsa/{memory,analysis,paradigm,scripts,templates}
mkdir -p .claude/prompts
mkdir -p .claude/skills
mkdir -p .claude/commands
```

**Codex**:
```bash
mkdir -p .codex/.fsa/{memory,analysis,paradigm,scripts,templates}
mkdir -p .codex/prompts
mkdir -p .codex/skills
mkdir -p .codex/commands
```

### Step 5: Create project metadata

Create `project-info.json`:

```bash
AGENT_DIR=".claude"
PROJECT_NAME=$(basename $(pwd))
PROJECT_TYPE="[frontend/backend/fullstack]"
PARADIGM="[none or custom paradigm]"
TIMESTAMP=$(date -u +"%Y-%m-%dT%H:%M:%SZ")

cat > ${AGENT_DIR}/.fsa/project-info.json << EOF
{
  "name": "${PROJECT_NAME}",
  "project_type": "${PROJECT_TYPE}",
  "local_path": "$(pwd)",
  "frontend_paths": [],
  "backend_paths": [],
  "ai_agent": "${AI_ASSISTANT}",
  "paradigm": "${PARADIGM}",
  "created_at": "${TIMESTAMP}",
  "updated_at": "${TIMESTAMP}"
}
EOF
```

### Step 6: Copy paradigm templates (custom only)

If custom paradigm is selected, copy template files:

```bash
PARADIGMS_CONFIG="templates/paradigms.json"

if [ -f "$PARADIGMS_CONFIG" ]; then
  TEMPLATE_PATH=$(jq -r ".paradigms[\"$PARADIGM\"].template_path" "$PARADIGMS_CONFIG")

  if [ "$TEMPLATE_PATH" != "null" ] && [ -d "templates/$TEMPLATE_PATH" ]; then
    cp -r templates/$TEMPLATE_PATH/* ${AGENT_DIR}/.fsa/templates/
  fi
fi
```

### Step 7: Create helper scripts

Create `.fsa/scripts/check-prerequisites.sh`:

```bash
cat > ${AGENT_DIR}/.fsa/scripts/check-prerequisites.sh << 'EOF'
#!/bin/bash
# Check project prerequisites

PROJECT_INFO=$(cat $(dirname $0)/../project-info.json 2>/dev/null || echo "{}")

echo "$PROJECT_INFO"
EOF

chmod +x ${AGENT_DIR}/.fsa/scripts/check-prerequisites.sh
```

### Step 8: Update `.gitignore`

```bash
if ! grep -q "\.claude/" .gitignore 2>/dev/null; then
  echo "" >> .gitignore
  echo "# FSA assistant directories" >> .gitignore
  echo ".claude/" >> .gitignore
  echo ".codex/" >> .gitignore
fi
```

## Custom Paradigm Configuration

### Add a custom paradigm

1. Edit `templates/paradigms.json`:

```json
{
  "paradigms": {
    "my-paradigm": {
      "name": "My Custom Paradigm",
      "description": "Paradigm description",
      "applicable_to": ["frontend", "backend"],
      "output_files": ["my-doc.md"],
      "template_path": "paradigms/my-paradigm"
    }
  }
}
```

2. Create template directory `templates/paradigms/my-paradigm/`:

```
templates/paradigms/my-paradigm/
├── paradigm.md        # Main template
└── config.json        # Optional config
```

3. Write `paradigm.md`:

```markdown
# {{project_name}} - Custom Document

Created at: {{date}}

## Project Overview
[Describe project overview]

## Feature List
[List major features]
```

### Available template variables

- `{{project_name}}` - project name
- `{{project_type}}` - project type (frontend/backend/fullstack)
- `{{paradigm}}` - paradigm name
- `{{date}}` - current date
- `{{ai_agent}}` - selected AI assistant

## Multi-Project Setup (Full-Stack)

For workspaces containing multiple frontend/backend projects:

### Step 1: Discover projects

```bash
frontend_projects=()
backend_projects=()

for dir in */; do
  if [ -f "$dir/package.json" ] || [ -f "$dir/vite.config.ts" ]; then
    frontend_projects+=("$dir")
  fi
done

for dir in */; do
  if [ -f "$dir/Cargo.toml" ] || [ -f "$dir/pom.xml" ] || [ -f "$dir/requirements.txt" ]; then
    backend_projects+=("$dir")
  fi
done
```

### Step 2: Initialize each project

Run the single-project steps for each directory.

### Step 3: Cross-link projects

Update `project-info.json` with related paths:

```json
{
  "frontend_paths": ["/path/to/frontend1", "/path/to/frontend2"],
  "backend_paths": ["/path/to/backend1", "/path/to/backend2"]
}
```

## Output Summary

```
✅ FSA project initialized

📁 Project structure:
├── .claude/ (or .codex/)
│   ├── .fsa/
│   │   ├── project-info.json    # Project metadata
│   │   ├── memory/              # Constitution and context
│   │   ├── analysis/            # Analysis documents
│   │   ├── paradigm/            # Paradigm output docs
│   │   ├── scripts/             # Helper scripts
│   │   └── templates/           # Template copies
│   ├── prompts/
│   ├── skills/
│   └── commands/

🤖 AI assistant: claude/codex
📋 Project type: [frontend/backend/fullstack]
🎯 Paradigm: [none/custom]

🚀 Next steps:
1. /fsa.constitution - build project constitution
2. /fsa.analyze - analyze requirements
3. /fsa.plan - generate implementation plan
```

## Validation

```bash
# Check project metadata
cat ${AGENT_DIR}/.fsa/project-info.json

# Check directory structure
ls -la ${AGENT_DIR}/.fsa/

# Check script permissions
ls -la ${AGENT_DIR}/.fsa/scripts/*.sh
```

## Troubleshooting

**Issue**: Permission denied  
**Fix**: `chmod +x ${AGENT_DIR}/.fsa/scripts/*.sh`

**Issue**: Project type detected incorrectly  
**Fix**: Manually update `project-info.json`

**Issue**: Custom paradigm not recognized  
**Fix**: Validate `templates/paradigms.json` format and template path
