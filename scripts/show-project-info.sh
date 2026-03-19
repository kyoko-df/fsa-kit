#!/bin/bash

# Show project information from .fsa/project-info.json
# Usage: ./scripts/show-project-info.sh [project-path]

PROJECT_PATH="${1:-.}"
INFO_FILE="$PROJECT_PATH/.fsa/project-info.json"

if [ ! -f "$INFO_FILE" ]; then
    echo "Project info file not found: $INFO_FILE"
    exit 1
fi

echo "Project Information:"
echo "=================="
cat "$INFO_FILE" | jq -r '
"Name: \(.name)
Type: \(.project_type)
Local Path: \(.local_path)
Remote URL: \(.remote_url // "Not set")
Paradigm: \(.paradigm // "Not set")
AI Agent: \(.ai_agent // "Not set")
Created: \(.created_at)
Updated: \(.updated_at)"
'

# Show related projects
PROJECT_TYPE=$(cat "$INFO_FILE" | jq -r '.project_type')

echo ""
echo "Related Projects:"
echo "================"

if [ "$PROJECT_TYPE" = "frontend" ]; then
    echo "Backend Projects:"
    cat "$INFO_FILE" | jq -r '.backend_paths[]' | while read path; do
        if [ -d "$path" ]; then
            echo "  ✓ $path"
        else
            echo "  ✗ $path (not found)"
        fi
    done
elif [ "$PROJECT_TYPE" = "backend" ]; then
    echo "Frontend Projects:"
    cat "$INFO_FILE" | jq -r '.frontend_paths[]' | while read path; do
        if [ -d "$path" ]; then
            echo "  ✓ $path"
        else
            echo "  ✗ $path (not found)"
        fi
    done
fi
