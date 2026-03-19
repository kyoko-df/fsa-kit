# FSA Kit Agent Support

This document describes the AI agents supported by FSA Kit and provides guidance for extending agent support.

## Supported Agents

FSA Kit currently supports the following AI agents:

| Agent | Type | Directory | CLI Tool | Description |
|-------|------|-----------|----------|-------------|
| **Claude Code** | CLI | `.claude/commands/` | `claude` | Anthropic's Claude Code CLI |
| **Codex** | CLI | `.codex/commands/` | `codex` | OpenAI Codex |

## Agent Types

### CLI-Based Agents
Require a command-line tool to be installed:
- **Claude Code**: `claude` CLI
- **Codex**: `codex` CLI

## Adding New Agent Support

To add support for a new AI agent to FSA Kit:

### 1. Update Configuration

Add the new agent to `ai_choices()` in `src/config.rs`:

```rust
pub fn ai_choices() -> IndexMap<&'static str, &'static str> {
    let mut choices = IndexMap::new();
    choices.insert("claude", "Claude Code");
    choices.insert("codex", "Codex (OpenAI)");
    choices
}
```

Update `agent_folder_map()` to include the new agent's folder:

```rust
pub fn agent_folder_map() -> IndexMap<&'static str, &'static str> {
    let mut map = IndexMap::new();
    map.insert("claude", ".claude/");
    map.insert("codex", ".codex/");
    map
}
```

### 2. Update CLI Tool Checks

Add the new agent to the tools list in `src/commands/check.rs`:

```rust
let tools = [
    ("git", "Git version control"),
    ("claude", "Claude Code CLI"),
    ("codex", "Codex (OpenAI)"),
];
```

Update `check_agent_tool()` in `src/commands/init.rs` if the agent has a CLI tool:

```rust
fn check_agent_tool(ai_assistant: &str) -> Result<()> {
    let (tool, install_url) = match ai_assistant {
        "claude" => ("claude", "https://docs.anthropic.com/en/docs/claude-code/setup"),
        "codex" => ("codex", "https://github.com/openai/codex"),
        _ => return Ok(()), // Skip check for unknown agents
    };
    // ... rest of function
}
```

### 3. Update Template Generation

Update the template generation scripts to include the new agent:

#### Build Scripts
Modify `build/build-templates.sh` to include the new agent in the build process.

#### Template Files
Create agent-specific templates in the appropriate directory structure following the agent's conventions.

## Command File Formats

### Markdown Format (Claude)
```markdown
---
description: "Command description"
---

Command content with {SCRIPT} and $ARGUMENTS placeholders.
```

### TOML Format (if needed for future agents)
```toml
description = "Command description"

prompt = """
Command content with {SCRIPT} and {{args}} placeholders.
"""
```

## Directory Conventions

- **CLI agents**: Usually `.<agent-name>/commands/`

## Argument Patterns

Different agents use different argument placeholders:
- **Markdown/prompt-based**: `$ARGUMENTS`
- **TOML-based**: `{{args}}`
- **Script placeholders**: `{SCRIPT}` (replaced with actual script path)
- **Agent placeholders**: `__AGENT__` (replaced with agent name)

## Testing New Agent Integration

1. **Build test**: Run `cargo build --release`
2. **CLI test**: Test `fsa init --ai <agent>` command
3. **File generation**: Verify correct directory structure and files
4. **Command validation**: Ensure generated commands work with the agent

## Best Practices

1. **Follow agent conventions**: Use the agent's native command/workflow patterns
2. **Consistent naming**: Use kebab-case for agent identifiers
3. **Security considerations**: Add agent folders to security notices
4. **Documentation**: Update this file when adding new agents

## Security Considerations

Some agents may store credentials, auth tokens, or other identifying artifacts in their agent folders. Consider adding agent folders to `.gitignore` to prevent accidental credential leakage.

FSA Kit automatically shows security notices for supported agents based on their folder configurations.

---

*This documentation should be updated whenever new agents are added to maintain accuracy and completeness.*
