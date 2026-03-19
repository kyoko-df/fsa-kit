# Custom Paradigms

This directory stores template files for custom development paradigms.

## How to Add a Custom Paradigm

### Method 1: Configure `paradigms.json`

1. Edit `templates/paradigms.json`.
2. Add a new paradigm definition under the `paradigms` object:

```json
{
  "paradigms": {
    "my-paradigm": {
      "name": "My Custom Paradigm",
      "description": "Paradigm description",
      "applicable_to": ["frontend", "backend"],
      "output_files": ["my-doc.md"],
      "template_path": "paradigms/my-paradigm",
      "commands": ["/analyze", "/plan"]
    }
  }
}
```

### Method 2: Use Directory Structure

1. Create a subdirectory here, for example `my-paradigm/`.
2. Create required files:
   - `paradigm.md` - main template file
   - `config.json` (optional) - paradigm config

## Directory Structure Example

```
templates/paradigms/
├── README.md                    # This file
└── my-paradigm/                 # Custom paradigm directory
    ├── paradigm.md              # Main template
    └── config.json              # Paradigm config (optional)
```

## `config.json` Format

```json
{
  "name": "Paradigm Name",
  "description": "Paradigm description",
  "applicable_to": ["frontend", "backend"],
  "output_files": ["output.md"],
  "variables": {
    "project_name": {
      "description": "Project name",
      "required": true
    }
  }
}
```

## Template Variables

In template files, you can use the following variables with `{{variable_name}}` syntax:

- `{{project_name}}` - project name
- `{{project_type}}` - project type (`frontend` / `backend`)
- `{{paradigm}}` - current paradigm name
- `{{date}}` - current date
- `{{ai_agent}}` - selected AI assistant

## Example

### Create a Simple Custom Paradigm

1. Create directory:

```bash
mkdir -p templates/paradigms/simple-doc
```

2. Create template file `templates/paradigms/simple-doc/paradigm.md`:

```markdown
# {{project_name}} - Simple Documentation

Created at: {{date}}

## Project Overview
[Fill in project overview]

## Feature List
[List major features]
```

3. Create config file `templates/paradigms/simple-doc/config.json`:

```json
{
  "name": "Simple Documentation",
  "description": "A simple project documentation paradigm",
  "applicable_to": ["frontend", "backend"],
  "output_files": ["simple-doc.md"]
}
```

4. Update `templates/paradigms.json`:

```json
{
  "paradigms": {
    "simple-doc": {
      "name": "Simple Documentation",
      "description": "A simple project documentation paradigm",
      "applicable_to": ["frontend", "backend"],
      "output_files": ["simple-doc.md"],
      "template_path": "paradigms/simple-doc"
    }
  }
}
```

## Built-in Paradigms

FSA Kit includes the following built-in paradigm by default:

- `none` - free-form development without a predefined paradigm

Custom paradigms are merged with built-in paradigms, and users can select any paradigm during initialization.
