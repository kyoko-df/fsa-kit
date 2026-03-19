#!/usr/bin/env bash

# FSA Kit Project Prerequisites Checking Script
#
# This script validates that the current project has been properly initialized
# and contains the required configuration files.
#
# Usage: ./check-prerequisites.sh [OPTIONS]
#
# OPTIONS:
#   --json                    Output in JSON format
#   --require-project-info    Require .fsa/project-info.json to exist
#   --help, -h                Show help message
#
# OUTPUTS:
#   JSON mode: {"project_path":"...", "project_info":{...}}
#   Text mode: PROJECT_PATH: ... \n PROJECT_INFO: ...

set -e

# Parse command line arguments
JSON_MODE=false
REQUIRE_PROJECT_INFO=false
REQUIRE_ANALYSIS=false

for arg in "$@"; do
    case "$arg" in
        --json)
            JSON_MODE=true
            ;;
        --require-project-info)
            REQUIRE_PROJECT_INFO=true
            ;;
        --require-analysis)
            REQUIRE_ANALYSIS=true
            ;;
        --help|-h)
            cat << 'EOF'
Usage: check-prerequisites.sh [OPTIONS]

FSA Kit project prerequisites checking.

OPTIONS:
  --json                  Output in JSON format
  --require-project-info  Require .fsa/project-info.json to exist
  --require-analysis      Require .fsa/analysis/analysis-report.md to exist
  --help, -h              Show this help message

EXAMPLES:
  # Check project initialization
  ./check-prerequisites.sh --json --require-project-info
  
  # Check analysis completion
  ./check-prerequisites.sh --json --require-analysis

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
ANALYSIS_REPORT_FILE=".fsa/analysis/analysis-report.md"

# Check for project-info.json if required
if $REQUIRE_PROJECT_INFO; then
    if [[ ! -f "$PROJECT_INFO_FILE" ]]; then
        echo "ERROR: project-info.json not found at $PROJECT_INFO_FILE" >&2
        echo "Run 'fsa init' first to initialize the project structure." >&2
        exit 1
    fi

    # Validate JSON format
    if ! command -v jq >/dev/null 2>&1; then
        echo "WARNING: jq not found, skipping JSON validation for project-info.json" >&2
    else
        if ! jq empty "$PROJECT_INFO_FILE" >/dev/null 2>&1; then
            echo "ERROR: Invalid JSON format in $PROJECT_INFO_FILE" >&2
            exit 1
        fi
    fi
fi

# Check for analysis report if required
if $REQUIRE_ANALYSIS; then
    if [[ ! -f "$ANALYSIS_REPORT_FILE" ]]; then
        echo "ERROR: Analysis report not found at $ANALYSIS_REPORT_FILE" >&2
        echo "" >&2
        echo "You must complete analysis first:" >&2
        echo "  1. Run '/analyze' to generate analysis documents" >&2
        echo "  2. Wait for analysis to complete" >&2
        echo "  3. Then run '/clarify' to resolve uncertainties" >&2
        echo "" >&2
        exit 1
    fi

    # Check if analysis report is not empty
    if [[ ! -s "$ANALYSIS_REPORT_FILE" ]]; then
        echo "ERROR: Analysis report is empty at $ANALYSIS_REPORT_FILE" >&2
        echo "Please run '/analyze' again to generate a valid analysis report." >&2
        exit 1
    fi
fi

# Output results
if $JSON_MODE; then
    if [[ -f "$PROJECT_INFO_FILE" ]] && command -v jq >/dev/null 2>&1; then
        project_info=$(jq -c . "$PROJECT_INFO_FILE")
        printf '{"project_path":"%s","project_info":%s}\n' "$PROJECT_PATH" "$project_info"
    else
        printf '{"project_path":"%s"}\n' "$PROJECT_PATH"
    fi
else
    echo "PROJECT_PATH: $PROJECT_PATH"
    if [[ -f "$PROJECT_INFO_FILE" ]]; then
        echo "PROJECT_INFO: Found"
    fi
fi