<div align="center">
    <h1>🏗️ FSA Kit</h1>
    <h3><em>Full-Stack AI-Assisted Development Toolkit</em></h3>
</div>

<p align="center">
    <strong>A modern full-stack development toolkit supporting frontend-backend separation, multiple development paradigms, and AI-assisted efficient development.</strong>
</p>

[![Release](https://github.com/kyoko-df/fsa-kit/actions/workflows/release.yml/badge.svg)](https://github.com/kyoko-df/fsa-kit/actions/workflows/release.yml)

---

## 📋 Table of Contents

- [🌟 Core Features](#-core-features)
- [⚡ Quick Start](#-quick-start)
- [🤖 Supported AI Assistants](#-supported-ai-assistants)
- [📖 5-Step Workflow](#-5-step-workflow)
- [🎯 Development Paradigms](#-development-paradigms)
- [🔧 Command Reference](#-command-reference)
- [📚 Documentation](#-documentation)
- [🔍 Troubleshooting](#-troubleshooting)
- [📄 License](#-license)

---

## 🌟 Core Features

### 🔄 Full-Stack Awareness
- ✅ Automatically separates frontend and backend responsibilities
- ✅ Generates documentation for both repositories
- ✅ Coordinates API contracts and data models
- ✅ Syncs updates across repositories

### 📋 Paradigm-Driven
- ✅ **None**: Free-form development mode
- ✅ **Custom paradigms**: Configurable via `templates/paradigms.json`

### 🔌 MCP Integration
- ✅ Reads existing codebases
- ✅ Extracts implementation patterns
- ✅ Identifies reusable code
- ✅ Supplements implementation knowledge

### 💬 User-Friendly Interaction
- ✅ Recommends best-practice answers
- ✅ Supports quick replies (`yes`, `A`, `B`, etc.)
- ✅ Asks questions one by one without overwhelming users
- ✅ Provides instant feedback and updates

### ✓ Quality Assurance
- ✅ Constitution compliance checks
- ✅ Consistency validation
- ✅ Completeness checks
- ✅ Cross-stack coordination verification

---

## ⚡ Quick Start

### Installation

#### Method 1: Install from Source

```bash
# Clone repository
git clone https://github.com/kyoko-df/fsa-kit.git
cd fsa-kit

# Build and install
cargo build --release

# Add to PATH
export PATH="$PATH:$(pwd)/target/release"

# Verify installation
fsa --version
```

#### Method 2: Install with Cargo

```bash
# Install from Git
cargo install --git https://github.com/kyoko-df/fsa-kit.git

# Verify installation
fsa --version
```

### Initialize Project

```bash
# Interactive initialization (recommended)
fsa init

# Specify frontend and backend directories
fsa init --frontend-dir ./frontend --backend-dir ./backend

# Specify AI assistant
fsa init --ai-assistant claude

# Specify development paradigm
fsa init --paradigm none

# Full example
fsa init \
  --project-name my-project \
  --frontend-dir ./web \
  --backend-dir ./api \
  --ai-assistant claude \
  --paradigm none
```

---

## 🤖 Supported AI Assistants

| AI Assistant | Status | Description |
|-------------|--------|-------------|
| **Claude** | ✅ Fully Supported | Anthropic Claude Code |
| **Codex** | ✅ Fully Supported | OpenAI Codex |

---

## 📖 5-Step Workflow

### 1️⃣ Constitution - Establish Project Principles

```bash
cd frontend  # or backend
/constitution
```

**Features**:
- Define project principles and quality standards
- Set coding standards and architecture constraints
- Establish cross-stack coordination rules (for full-stack projects)

**Output**: `.fsa/memory/constitution.md`

---

### 2️⃣ Analyze - Enrich Requirements (Optional)

```bash
# Direct input
/analyze "Add user authentication"

# From file
/analyze ./requirements.md

# Mixed input
/analyze ./prd.md "Add mobile support as well"
```

**Note**: This command is **optional** and useful when the requirement document is too brief. If you already have a detailed requirement document, you can skip this step.

**Features**:
- Supports multiple input formats (text, file, mixed)
- Generates structured requirements
- Uses EARS format for acceptance criteria
- Marks items requiring clarification (up to 3)

**Output**: `.fsa/analysis/requirements.md`

---

### 3️⃣ Analyze - Deep Requirement Analysis

```bash
/analyze
```

**Features**:
- Automatically separates frontend/backend responsibilities
- Collects required information for the selected paradigm
- Uses MCP to read existing codebases
- Generates one analysis report for each side
- Generates technical solution document ✨ **New**
- Identifies risks and uncertainties

**Output**:
- `.fsa/analysis/analysis-report.md` - analysis report
- `.fsa/analysis/technical-solution.md` - technical solution ✨ **New**
- `<counterpart>/.fsa/analysis/` - counterpart repository docs (full-stack)

---

### 4️⃣ Clarify - Resolve Open Questions (Optional)

```bash
/clarify
```

**Features**:
- Interactive Q&A (up to 5 questions)
- Proactive analysis report updates
- Best-practice recommendations
- Real-time document updates

**Interactive Mode**:
```
Question 1: Authentication method

Recommended: Option B - JWT Token

Options:
| Option | Description | Implications |
|--------|-------------|--------------|
| A | Session-based | Server-side storage |
| B | JWT Token | Stateless, good for microservices |
| C | OAuth2 | Third-party login |

Your choice: [waiting for user input]
```

**Quick Replies**: `yes` / `recommended` / `A` / `B` / `C`

**Output**:
- Updates `.fsa/analysis/analysis-report.md`
- Updates `.fsa/analysis/technical-solution.md` ✨ **New**
- Updates `.fsa/analysis/requirements.md` (if needed)

---

### 5️⃣ Plan - Generate Implementation Plan

```bash
/plan
```

**Features**:
- Generates documents based on selected paradigm
- Uses MCP to extract existing code patterns
- Reads technical solution document ✨ **New**
- Provides concrete implementation guidance
- Generates documents for both frontend and backend

**Output (by Paradigm)**:

**None Paradigm**:
- `plan.md` - baseline implementation plan

**Custom Paradigm**:
- Generates documents according to `templates/paradigms.json`

---

## 🎯 Development Paradigms

### None Paradigm

**Use Cases**: Free-form development mode

**Features**:
- No rigid workflow constraints
- Flexible development approach
- Basic project setup

**Workflow**:
```
constitution → analyze → plan
                  ↓
              plan.md
```

---

### Custom Paradigm

You can add custom paradigms by editing `templates/paradigms.json`.

**Configuration Example**:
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

---

## 🔧 Command Reference

### fsa init Arguments

| Argument | Type | Description |
|----------|------|-------------|
| `--project-name` | Option | Project name |
| `--frontend-dir` | Option | Frontend project directory |
| `--backend-dir` | Option | Backend project directory |
| `--ai-assistant` | Option | AI assistant (`claude`, `codex`) |
| `--paradigm` | Option | Development paradigm (`none` or custom) |
| `--ignore-agent-tools` | Flag | Skip AI tool checks |
| `--force` | Flag | Force overwrite existing files |
| `--skip-tls` | Flag | Skip TLS verification (not recommended) |

### Examples

```bash
# Basic initialization
fsa init

# Initialize with all arguments
fsa init \
  --project-name my-app \
  --frontend-dir ./web \
  --backend-dir ./api \
  --ai-assistant claude \
  --paradigm none

# Frontend-only initialization
fsa init --frontend-dir ./frontend --paradigm none

# Backend-only initialization
fsa init --backend-dir ./backend --paradigm none

# Initialize with Claude
fsa init --ai-assistant claude

# Initialize with Codex
fsa init --ai-assistant codex
```

### CLI Commands

#### fsa setup - Environment Setup Checks

Checks full-stack environment setup, including system requirements, Git, Node.js, AI tools, and project structure.

```bash
# Check current environment
fsa setup

# Check specific frontend/backend directories
fsa setup --frontend-dir ./frontend --backend-dir ./backend
```

**Checks**:
- ✅ System requirements (OS, disk, memory)
- ✅ Git installation and configuration
- ✅ Node.js and package managers (npm/yarn/pnpm)
- ✅ AI tools (Claude)
- ✅ Project structure and configuration files

#### fsa check - Quick Tool Check

Quickly checks whether required tools are installed.

```bash
fsa check
```

**Checks**:
- ✅ Git
- ✅ Claude Code
- ✅ Codex
- ✅ FSA project structure
- ✅ Technical solution document

#### fsa init - Project Initialization

Initializes an FSA Kit project and creates the required directory structure and config files.

```bash
# Interactive initialization
fsa init

# Initialization with arguments
fsa init --frontend-dir ./frontend --backend-dir ./backend --paradigm none
```

### Available Slash Commands

After running `fsa init`, your AI assistant can use the following commands:

| Command | Description | Required |
|---------|-------------|----------|
| `/constitution` | Define project principles and development guidelines | Recommended |
| `/analyze` | Analyze and enrich requirements, then generate technical solution | ✓ |
| `/clarify` | Clarify uncertain items in analysis report | Optional |
| `/plan` | Generate paradigm-specific documents | ✓ |

---

## 📚 Documentation

### Complete Documentation

- 📖 **[Getting Started Guide](./docs/getting-started.md)** - installation, initialization, and basic usage
- 🎨 **[Workflow Diagram (ASCII)](./docs/workflow-simple.md)** - ASCII workflow diagram
- 📊 **[DrawIO Workflow Diagram](./docs/workflow-diagram.drawio)** - visual workflow diagram
- 📋 **[Documentation Hub](./docs/README.md)** - navigation for all docs

### Use Cases

#### Use Case 1: Frontend Project

```bash
# Use none paradigm
fsa init --paradigm none --frontend-dir ./frontend

cd frontend
/constitution
/analyze ./prd.md
/plan  # generates plan.md
```

#### Use Case 2: Backend API Project

```bash
# Use none paradigm
fsa init --paradigm none --backend-dir ./backend

cd backend
/constitution
/analyze ./api-requirements.md
/clarify  # clarify technical details
/plan  # generates plan.md
```

#### Use Case 3: Full-Stack Project

```bash
# 1. Check development environment
fsa setup

# 2. Use none paradigm for both frontend and backend
fsa init --frontend-dir ./frontend --backend-dir ./backend

# 3. Verify project structure
fsa setup --frontend-dir ./frontend --backend-dir ./backend

# 4. Frontend development
cd frontend
/constitution
/analyze ./frontend-requirements.md  # auto-generates reports and technical solution for both sides
/plan  # generates plan.md

# 5. Backend development
cd ../backend
/constitution
/analyze ./backend-requirements.md  # reads frontend analysis and coordinates API
/plan  # generates plan.md
```

---

## Project Structure

```
your-project/
├── frontend/                    # frontend project
│   ├── .fsa/
│   │   ├── memory/
│   │   │   └── constitution.md
│   │   ├── specs/
│   │   │   └── requirements.md
│   │   ├── analysis/
│   │   │   ├── analysis-report.md
│   │   │   └── technical-solution.md  ✨ new
│   │   └── project-info.json
│   ├── .claude/                # Claude config
│   └── requirements.md         # or other paradigm documents
│
└── backend/                     # backend project
    ├── .fsa/
    │   ├── memory/
    │   │   └── constitution.md
    │   ├── specs/
    │   │   └── requirements.md
    │   ├── analysis/
    │   │   ├── analysis-report.md
    │   │   └── technical-solution.md  ✨ new
    │   └── project-info.json
    ├── .claude/                # Claude config
    └── detailed-design.md      # or other paradigm documents
```

---

## 🔍 Troubleshooting

### Common Issues

#### Q: How should I choose a development paradigm?

**A**: Choose based on your project type:
- Free-form development → None (default)
- Custom workflow → Configure custom paradigms in `templates/paradigms.json`

#### Q: Can frontend and backend use different paradigms?

**A**: Yes. FSA Kit fully supports different paradigms for frontend and backend.

#### Q: How do I update generated documents?

**A**: Re-run the corresponding command. FSA Kit updates documents intelligently.

#### Q: How does FSA Kit coordinate full-stack projects?

**A**: FSA Kit automatically:
- Generates both reports and technical solutions during analysis
- Defines API contracts
- Ensures data model consistency
- Synchronizes updates across both repositories

#### Q: What is the difference between `setup` and `check`?

**A**:
- `fsa setup`: comprehensive environment check (system, Git, Node.js, AI tools, project structure)
- `fsa check`: quick tool installation check for daily use

Recommended workflow: run `fsa setup` before initialization, then use `fsa check` during daily development.

### Git Credential Manager (Linux)

If you encounter Git authentication issues on Linux:

```bash
#!/usr/bin/env bash
set -e
echo "Downloading Git Credential Manager v2.6.1..."
wget https://github.com/git-ecosystem/git-credential-manager/releases/download/v2.6.1/gcm-linux_amd64.2.6.1.deb
echo "Installing Git Credential Manager..."
sudo dpkg -i gcm-linux_amd64.2.6.1.deb
echo "Configuring Git to use GCM..."
git config --global credential.helper manager
echo "Cleaning up..."
rm gcm-linux_amd64.2.6.1.deb
```

---

## 🆕 Changelog

### v0.2.0 (Latest)

✨ **New Features**:
- Added technical solution generation (`technical-solution.md`)
- Improved full-stack coordination mechanism
- Enhanced MCP integration

🔧 **Improvements**:
- Optimized command workflow
- Improved documentation structure
- Enhanced error handling
- Better user experience

### v0.1.0

🎉 **Initial Release**:
- Basic 5-step workflow
- Three development paradigms
- Multi-AI assistant support
- Full-stack project support

---

## 📄 License

This project is licensed under the MIT License. See [LICENSE](./LICENSE) for details.

---

<div align="center">
    <p>
        <strong>Build Better Full-Stack Applications with FSA Kit</strong>
    </p>
    <p>
        Made with ❤️ by the FSA Kit Team
    </p>
</div>
