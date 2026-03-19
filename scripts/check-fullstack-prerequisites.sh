#!/usr/bin/env bash

# FSA Kit Full-Stack Prerequisites Checking Script
#
# This script validates full-stack project setup and ensures proper analysis order.
# For full-stack projects, backend analysis must be completed before frontend analysis.
#
# Usage: ./check-fullstack-prerequisites.sh [OPTIONS]
#
# OPTIONS:
#   --json                    Output in JSON format
#   --require-backend-first   Require backend analysis to be completed first
#   --help, -h                Show help message
#
# OUTPUTS:
#   JSON mode: {"project_path":"...", "project_info":{...}, "counterpart_info":{...}}
#   Text mode: PROJECT_PATH: ... \n COUNTERPART_PATH: ...

set -e

# Parse command line arguments
JSON_MODE=false
REQUIRE_BACKEND_FIRST=false

for arg in "$@"; do
    case "$arg" in
        --json)
            JSON_MODE=true
            ;;
        --require-backend-first)
            REQUIRE_BACKEND_FIRST=true
            ;;
        --help|-h)
            cat << 'EOF'
Usage: check-fullstack-prerequisites.sh [OPTIONS]

FSA Kit full-stack project prerequisites checking.

OPTIONS:
  --json                    Output in JSON format
  --require-backend-first   Require backend analysis to be completed first
  --help, -h                Show this help message

EXAMPLES:
  # Check full-stack project setup
  ./check-fullstack-prerequisites.sh --json

  # Check with backend-first requirement (for frontend analysis)
  ./check-fullstack-prerequisites.sh --json --require-backend-first

EOF
            exit 0
            ;;
        *)
            echo "ERROR: Unknown option '$arg'. Use --help for usage information." >&2
            exit 1
            ;;
    esac
done

# Get project root (current directory)
PROJECT_PATH="$(pwd)"
PROJECT_INFO_FILE=".fsa/project-info.json"

# Check for project-info.json
if [[ ! -f "$PROJECT_INFO_FILE" ]]; then
    echo "ERROR: project-info.json not found at $PROJECT_INFO_FILE" >&2
    echo "Run 'fsa init' first to initialize the project structure." >&2
    exit 1
fi

# Validate JSON format
if ! command -v jq >/dev/null 2>&1; then
    echo "ERROR: jq is required but not installed" >&2
    echo "Install jq: https://stedolan.github.io/jq/download/" >&2
    exit 1
fi

if ! jq empty "$PROJECT_INFO_FILE" >/dev/null 2>&1; then
    echo "ERROR: Invalid JSON format in $PROJECT_INFO_FILE" >&2
    exit 1
fi

# Read project info
PROJECT_TYPE=$(jq -r '.project_type' "$PROJECT_INFO_FILE")
PROJECT_NAME=$(jq -r '.name' "$PROJECT_INFO_FILE")
PARADIGM=$(jq -r '.paradigm // ""' "$PROJECT_INFO_FILE")

# Handle null paradigm
if [[ "$PARADIGM" == "null" ]]; then
    PARADIGM=""
fi

# Determine counterpart path based on project type
COUNTERPART_PATH=""
COUNTERPART_TYPE=""

if [[ "$PROJECT_TYPE" == "frontend" ]]; then
    COUNTERPART_PATH=$(jq -r '.backend_path // ""' "$PROJECT_INFO_FILE")
    COUNTERPART_TYPE="backend"
elif [[ "$PROJECT_TYPE" == "backend" ]]; then
    COUNTERPART_PATH=$(jq -r '.frontend_path // ""' "$PROJECT_INFO_FILE")
    COUNTERPART_TYPE="frontend"
fi

# Handle null counterpart path
if [[ "$COUNTERPART_PATH" == "null" ]]; then
    COUNTERPART_PATH=""
fi

# Check if this is a full-stack project
IS_FULLSTACK=false
if [[ -n "$COUNTERPART_PATH" ]]; then
    IS_FULLSTACK=true
fi

# Validate counterpart if full-stack
COUNTERPART_INFO=""
COUNTERPART_ANALYSIS_EXISTS=false

if [[ "$IS_FULLSTACK" == true ]]; then
    # Check if counterpart directory exists
    if [[ ! -d "$COUNTERPART_PATH" ]]; then
        echo "ERROR: Counterpart directory not found: $COUNTERPART_PATH" >&2
        echo "This is configured as a full-stack project but the $COUNTERPART_TYPE directory is missing." >&2
        exit 1
    fi

    # Check if counterpart has project-info.json
    COUNTERPART_INFO_FILE="$COUNTERPART_PATH/.fsa/project-info.json"
    if [[ ! -f "$COUNTERPART_INFO_FILE" ]]; then
        echo "ERROR: Counterpart project-info.json not found at $COUNTERPART_INFO_FILE" >&2
        echo "Run 'fsa init' in the $COUNTERPART_TYPE directory first." >&2
        exit 1
    fi

    # Read counterpart info
    COUNTERPART_INFO=$(jq -c . "$COUNTERPART_INFO_FILE")

    # Check if counterpart has analysis
    COUNTERPART_ANALYSIS_DIR="$COUNTERPART_PATH/.fsa/analysis"
    if [[ -d "$COUNTERPART_ANALYSIS_DIR" ]] && [[ -n "$(ls -A "$COUNTERPART_ANALYSIS_DIR" 2>/dev/null)" ]]; then
        COUNTERPART_ANALYSIS_EXISTS=true
    fi
fi

# Backend-first validation for frontend projects
if [[ "$REQUIRE_BACKEND_FIRST" == true ]]; then
    # This flag should only be used in frontend projects
    if [[ "$PROJECT_TYPE" != "frontend" ]]; then
        echo "ERROR: --require-backend-first can only be used in frontend projects" >&2
        exit 1
    fi

    if [[ "$IS_FULLSTACK" != true ]]; then
        echo "ERROR: This is not a full-stack project" >&2
        echo "Backend-first requirement only applies to full-stack projects." >&2
        exit 1
    fi

    if [[ "$COUNTERPART_ANALYSIS_EXISTS" != true ]]; then
        echo "ERROR: Backend analysis not found" >&2
        echo "" >&2
        echo "For full-stack projects, you must complete backend analysis first:" >&2
        echo "  1. cd $COUNTERPART_PATH" >&2
        echo "  2. Run '/analyze' in the backend repository" >&2
        echo "  3. Return to frontend and run '/analyze' again" >&2
        echo "" >&2
        echo "This ensures frontend analysis can reference backend API contracts and data models." >&2
        exit 1
    fi

    # Check if backend analysis has required files
    BACKEND_SPLIT_FILE="$COUNTERPART_PATH/.fsa/analysis/01-requirement-split.md"
    if [[ ! -f "$BACKEND_SPLIT_FILE" ]]; then
        echo "ERROR: Backend analysis is incomplete" >&2
        echo "Missing: $BACKEND_SPLIT_FILE" >&2
        echo "Please complete backend analysis first." >&2
        exit 1
    fi
fi

# Note: For backend projects, we don't require frontend analysis to exist
# Backend can analyze independently, and frontend analysis is optional for reference

# Output results
if $JSON_MODE; then
    project_info=$(jq -c . "$PROJECT_INFO_FILE")

    if [[ "$IS_FULLSTACK" == true ]]; then
        printf '{"project_path":"%s","project_type":"%s","project_name":"%s","is_fullstack":true,"counterpart_path":"%s","counterpart_type":"%s","counterpart_analysis_exists":%s,"project_info":%s,"counterpart_info":%s}\n' \
            "$PROJECT_PATH" "$PROJECT_TYPE" "$PROJECT_NAME" "$COUNTERPART_PATH" "$COUNTERPART_TYPE" "$COUNTERPART_ANALYSIS_EXISTS" "$project_info" "$COUNTERPART_INFO"
    else
        printf '{"project_path":"%s","project_type":"%s","project_name":"%s","is_fullstack":false,"project_info":%s}\n' \
            "$PROJECT_PATH" "$PROJECT_TYPE" "$PROJECT_NAME" "$project_info"
    fi
else
    echo "PROJECT_PATH: $PROJECT_PATH"
    echo "PROJECT_TYPE: $PROJECT_TYPE"
    echo "PROJECT_NAME: $PROJECT_NAME"
    echo "IS_FULLSTACK: $IS_FULLSTACK"

    if [[ "$IS_FULLSTACK" == true ]]; then
        echo "COUNTERPART_PATH: $COUNTERPART_PATH"
        echo "COUNTERPART_TYPE: $COUNTERPART_TYPE"
        echo "COUNTERPART_ANALYSIS_EXISTS: $COUNTERPART_ANALYSIS_EXISTS"
    fi
fi
