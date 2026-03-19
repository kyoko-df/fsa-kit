---
description: Create or update project principles and development guidelines
scripts:
  sh: scripts/check-prerequisites.sh --json --require-project-info
---

## User Input

```text
$ARGUMENTS
```

Before continuing, you **must** consider user input (if provided).

## Goal

Create or update project governance principles, development guidelines, and quality standards. The constitution is the baseline for future development decisions and keeps frontend/backend implementations aligned.

## Execution Steps

### 1. Initialize Context

Run `{SCRIPT}` from repository root and parse JSON to get:
- `project_type` (`frontend`/`backend`)
- `project_name`
- `paradigm` (`none` or custom paradigm)
- `local_path` (current project path)
- `frontend_paths` (all frontend project paths)
- `backend_paths` (all backend project paths)

### 2. Load or Create Constitution

Check whether `.fsa/memory/constitution.md` exists:
- **If it exists**: load and update it
- **If it does not exist**: create a new constitution from template

### 3. Constitution Structure

The constitution should include:

#### Project Identity
- Project name and purpose
- Project type (`frontend`/`backend`/`fullstack`)
- Development paradigm
- Tech stack (if already known)

#### Core Principles
Define MUST/SHOULD/MAY principles for:
- **Code quality**: testing standards, review requirements, documentation
- **Architecture**: patterns, modularity, separation of concerns
- **Security**: authentication, authorization, data protection
- **Performance**: response-time goals and optimization expectations
- **Accessibility**: WCAG compliance and i18n
- **Maintainability**: style, naming conventions, refactoring guidance

#### Development Workflow
- Branch strategy
- Commit message format
- Pull request requirements
- CI/CD expectations

#### Quality Gates
- Definition of Done
- Acceptance criteria standard
- Test requirements (unit/integration/e2e)
- Coverage threshold

#### Cross-Stack Coordination (Multi-Project)

If related projects exist (`frontend_paths` or `backend_paths` not empty), include:
- API contract standards
- Data model consistency requirements
- Error handling alignment
- Authentication/authorization coordination
- Deployment coordination
- Cross-project dependency management

### 4. Interactive Constitution Building

If creating a new constitution or user requests updates:

1. **Ask key questions** (up to 5):
   - What are non-negotiable quality standards?
   - What are performance requirements?
   - What are security requirements?
   - What are testing requirements?
   - What are deployment requirements?

2. **For each question**:
   - Provide a best-practice recommendation
   - Allow user to accept recommendation or provide custom answer
   - Record final decision in constitution

3. **Validate completeness**:
   - All required sections are filled
   - Principles are measurable and testable
   - No contradictions across principles

### 5. Multi-Project Synchronization

If related projects exist (`frontend_paths` or `backend_paths` not empty):

1. **Review constitutions in related projects**:
   - Read `{project_path}/.fsa/memory/constitution.md` for each path
   - Identify shared principles (API contracts, data models, auth)
   - Detect conflicts or inconsistencies

2. **Propose alignment**:
   - Suggest shared principles to add
   - Highlight conflicts to resolve
   - Recommend coordination points
   - Account for inter-project dependencies

3. **Update all related constitutions**:
   - Add cross-project coordination section
   - Reference all related projects
   - Record shared standards
   - Record inter-project dependencies

### 6. Save Constitution

Write constitution to `.fsa/memory/constitution.md` with:
- Created/updated timestamps
- Version number
- Changelog (if updated)

### 7. Report Completion

Output summary:
- Constitution path
- Key principles established
- Quality gates defined
- Cross-stack coordination points (if applicable)
- Suggested next command: `/fsa.analyze`

## Constitution Template

```markdown
# Project Constitution: [PROJECT_NAME]

**Created**: [DATE]
**Last Updated**: [DATE]
**Version**: 1.0
**Project Type**: [frontend/backend]
**Development Paradigm**: [none or custom paradigm]

## Project Identity

### Purpose
[Briefly describe what this project does and why it exists]

### Technology Stack
[List key technologies, frameworks, and tools]

### Counterpart Project
[For full-stack projects: reference frontend/backend counterpart and coordination requirements]

## Core Principles

### Code Quality (MUST)
- [ ] All backend code has unit tests with coverage >80%
- [ ] All public APIs are documented
- [ ] All code passes lint checks with no warnings
- [ ] All commits follow conventional commit format

### Architecture (MUST)
- [ ] Follow [specific architecture pattern]
- [ ] Keep clear separation of concerns
- [ ] Use dependency injection for testability
- [ ] Keep modules/components loosely coupled

### Maintainability (SHOULD)
- [ ] Follow consistent code style
- [ ] Use meaningful variable/function names
- [ ] Keep functions focused and small
- [ ] Document complex logic

## Development Workflow

### Branching Strategy
- `main`: production-ready code
- `develop`: integration branch
- `feature/*`: feature branches
- `fix/*`: bug-fix branches

### Commit Messages
Format: `type(scope): description`
Types: feat, fix, docs, style, refactor, test, chore

### Pull Request
- Must include description and acceptance criteria
- Must pass all CI checks
- Must have at least one approval
- Must have no merge conflicts

## Quality Gates

### Definition of Done
- [ ] Feature implemented according to spec
- [ ] Unit tests written and passing
- [ ] Integration tests written and passing
- [ ] Documentation updated
- [ ] Code reviewed and approved
- [ ] No lint warnings

### Testing Requirements
- Unit tests: backend coverage >80%
- Integration tests: all critical paths
- End-to-end tests: all core user flows

## Cross-Stack Coordination

[For full-stack projects]

### Data Models
- Document all entity relationships
- Validate data consistency on both sides

### Error Handling
- Use consistent error codes
- Provide user-friendly error messages
- Log errors with context
- Handle failures gracefully

## Changelog

### Version 1.0 ([DATE])
- Initial constitution created
- Core principles established
- Quality gates defined
```

## Behavior Rules

- **🚫 Never modify code files** - only create/update constitution
- **✅ Always validate completeness** - ensure all required sections are filled
- **👂 Respect user input** - include user principles and standards
- **💡 Recommend best practices** - while allowing user overrides
- **⚖️ Maintain consistency** - avoid conflicting principles
- **🔄 Be cross-stack aware** - coordinate when counterpart projects exist

### ⚠️ **Critical Principle: Strictly Follow Existing Code and Documentation**

**🚫 No hallucination or assumptions**:
- **❌ Do not** guess nonexistent code structure or APIs
- **❌ Do not** assume undefined technology stacks
- **❌ Do not** fabricate nonexistent features or interfaces
- **❌ Do not** assume database schema or fields
- **❌ Do not** invent nonexistent configs or dependencies

**✅ Correct approach**:
- **📖 Base decisions only on** existing code, configs, and docs
- **🔍 Read source files directly** to verify implementation details
- **🌐 Use MCP** for external domain knowledge and standards
- **📋 Reference** real API endpoints, database tables, and config keys
- **🤔 Mark uncertainty** as clarification items
- **💬 Ask for concrete clarification** when needed

**📋 Verification checklist**:
- [ ] All referenced code files exist (verified by direct reading)
- [ ] All referenced API endpoints are real (verified in code)
- [ ] All assumed data structures are supported by docs or code
- [ ] All recommended technologies are already used by project or clearly marked
- [ ] MCP references are real and relevant
- [ ] Uncertain points are explicitly marked for clarification

## Context

{ARGS}
