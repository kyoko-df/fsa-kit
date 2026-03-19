#!/usr/bin/env bash

# Local Template Package Build Script
# Replaces GitHub Actions template packaging for local builds
# Based on .github/workflows/scripts/create-release-packages.sh

set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

log_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

log_warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

log_step() {
    echo -e "${BLUE}[STEP]${NC} $1"
}

# Usage function
usage() {
    cat << EOF
Usage: $0 [OPTIONS] <version>

Build FSA Kit template packages for different AI assistants.

OPTIONS:
    -a, --agents AGENTS     Comma/space separated list of agents to build for
                           Available: claude, codex
                           Default: all agents
    -s, --scripts SCRIPTS   Comma/space separated list of script types
                           Available: sh
                           Default: sh
    -h, --help             Show this help message

EXAMPLES:
    $0 v1.0.0                           # Build all variants
    $0 -a claude v1.0.0                  # Build only Claude with shell scripts
    $0 -a "claude,gemini" v1.0.0       # Build Claude and Gemini variants

The version should include leading 'v' (e.g., v1.0.0)
EOF
}

# Parse command line arguments
AGENTS=""
SCRIPTS=""

while [[ $# -gt 0 ]]; do
    case $1 in
        -a|--agents)
            AGENTS="$2"
            shift 2
            ;;
        -s|--scripts)
            SCRIPTS="$2"
            shift 2
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        v*)
            if [[ -z ${NEW_VERSION:-} ]]; then
                NEW_VERSION="$1"
            else
                log_error "Multiple versions specified"
                exit 1
            fi
            shift
            ;;
        *)
            log_error "Unknown option: $1"
            usage
            exit 1
            ;;
    esac
done

# Check if version is provided
if [[ -z ${NEW_VERSION:-} ]]; then
    log_error "Version is required"
    usage
    exit 1
fi

# Validate version format
if [[ ! $NEW_VERSION =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    log_error "Version must look like v0.0.0"
    exit 1
fi

log_info "Building template packages for $NEW_VERSION"

# Check if we're in the project root
if [[ ! -f "Cargo.toml" ]]; then
    log_error "Please run this script from the project root directory"
    exit 1
fi

# Check if required directories exist
if [[ ! -d "templates" ]]; then
    log_error "templates directory not found"
    exit 1
fi

# Create and use .genreleases directory for all build artifacts
GENRELEASES_DIR=".genreleases"
mkdir -p "$GENRELEASES_DIR"
rm -rf "$GENRELEASES_DIR"/* || true

# Function to rewrite paths for .fsa structure in generated commands
# For packaged variants, we want .fsa to live under the agent folder, e.g. .claude/.fsa
rewrite_paths() {
	local agent="$1"
	local prefix=""
	if [[ -n "$agent" ]]; then
		prefix=".$agent/"
	fi

	sed -E \
		-e "s@\\.fsa/@${prefix}.fsa/@g" \
		-e "s@(^|[^/])memory/@\\1${prefix}.fsa/memory/@g" \
		-e "s@(^|[^/])scripts/@\\1${prefix}.fsa/scripts/@g" \
		-e "s@(^|[^/])templates/@\\1${prefix}.fsa/templates/@g"
}

# Function to generate commands for different agents
generate_commands() {
    local agent=$1 ext=$2 arg_format=$3 output_dir=$4 script_variant=$5
    # Set default ARGUMENTS if not provided
    local ARGUMENTS="${arg_format:-{ARGS}}"
    mkdir -p "$output_dir"

    for template in templates/commands/*.md; do
        [[ -f "$template" ]] || continue

        local name description script_command body
        name="fsa.$(basename "$template" .md)"

        # Normalize line endings
        file_content=$(tr -d '\r' < "$template")

        # Extract description and script command from YAML frontmatter
        description=$(printf '%s\n' "$file_content" | awk '/^description:/ {sub(/^description:[[:space:]]*/, ""); print; exit}')
        script_command=$(printf '%s\n' "$file_content" | awk -v sv="$script_variant" '/^[[:space:]]*'"$script_variant"':[[:space:]]*/ {sub(/^[[:space:]]*'"$script_variant"':[[:space:]]*/, ""); print; exit}')

        if [[ -z $script_command ]]; then
            log_warn "No script command found for $script_variant in $template"
            script_command="(Missing script command for $script_variant)"
        fi

        # Replace {SCRIPT} placeholder with the script command
        body=$(printf '%s\n' "$file_content" | sed "s|{SCRIPT}|${script_command}|g")

        # Remove the scripts: section from frontmatter while preserving YAML structure
        body=$(printf '%s\n' "$body" | awk '
            /^---$/ { print; if (++dash_count == 1) in_frontmatter=1; else in_frontmatter=0; next }
            in_frontmatter && /^scripts:$/ { skip_scripts=1; next }
            in_frontmatter && /^[a-zA-Z].*:/ && skip_scripts { skip_scripts=0 }
            in_frontmatter && skip_scripts && /^[[:space:]]/ { next }
            { print }
        ')

        # Apply other substitutions and rewrite .fsa-related paths for agent-specific prefix (e.g. .claude/.fsa)
        body=$(printf '%s\n' "$body" | sed "s/{ARGS}/$arg_format/g" | sed "s/__AGENT__/$agent/g" | rewrite_paths "$agent")

        case $ext in
            toml)
                { echo "description = \"$description\""; echo; echo "prompt = \"\"\""; echo "$body"; echo "\"\"\""; } > "$output_dir/$name.$ext" ;;
            md)
                echo "$body" > "$output_dir/$name.$ext" ;;
            prompt.md)
                echo "$body" > "$output_dir/$name.$ext" ;;
        esac
    done
}

# Function to build a variant for a specific agent and script type
build_variant() {
    local agent=$1 script=$2
    local base_dir="$GENRELEASES_DIR/sdd-${agent}-package-${script}"

    log_step "Building $agent ($script) package..."
    mkdir -p "$base_dir"

    # Agent-specific root (e.g. .claude)
    local agent_dir="$base_dir/.$agent"
    mkdir -p "$agent_dir"

    # Place .fsa under the agent directory (e.g. .claude/.fsa)
    FSA_DIR="$agent_dir/.fsa"
    mkdir -p "$FSA_DIR"

    # Copy memory directory if it exists
    [[ -d memory ]] && { cp -r memory "$FSA_DIR/"; log_info "Copied memory -> .$agent/.fsa"; }

    # Only copy shell scripts (bash directory)
    if [[ -d scripts ]]; then
        mkdir -p "$FSA_DIR/scripts"
        [[ -d scripts/bash ]] && { cp -r scripts/bash "$FSA_DIR/scripts/"; log_info "Copied scripts/bash -> .$agent/.fsa/scripts"; }
        # Copy any script files that aren't in variant-specific directories
        find scripts -maxdepth 1 -type f -exec cp {} "$FSA_DIR/scripts/" \; 2>/dev/null || true

        # Rewrite .fsa-related paths inside copied scripts for packaged variants
        if [[ -d "$FSA_DIR/scripts" ]]; then
            find "$FSA_DIR/scripts" -type f -print0 2>/dev/null | while IFS= read -r -d '' script_file; do
                tmp_file="${script_file}.tmp"
                rewrite_paths "$agent" < "$script_file" > "$tmp_file"
                mv "$tmp_file" "$script_file"
            done
        fi
    fi

    # Copy templates (excluding commands directory, hidden files, vscode-settings.json, and .genreleases)
    if [[ -d templates ]]; then
        mkdir -p "$FSA_DIR/templates"
        # Use rsync for more reliable copying (macOS compatible)
        if command -v rsync >/dev/null 2>&1; then
            # Use absolute path for FSA_DIR to avoid path issues in subshell
            local abs_fsa_templates="$(cd "$base_dir" && pwd)/.$agent/.fsa/templates/"
            (cd templates && rsync -av \
                --exclude='commands' \
                --exclude='.genreleases' \
                --exclude='.*' \
                --exclude='vscode-settings.json' \
                . "$abs_fsa_templates") 2>/dev/null || true
        else
            # Fallback to find command with proper exclusions
            local abs_fsa_templates="$(cd "$base_dir" && pwd)/.$agent/.fsa/templates"
            (cd templates && find . -type f \
                -not -path "./commands/*" \
                -not -path "./.genreleases/*" \
                -not -path "./.*" \
                -not -name ".*" \
                -not -name "vscode-settings.json" \
                -print0 | xargs -0 -I {} sh -c 'mkdir -p '"'"'"'$abs_fsa_templates'"'"'"'/$(dirname {})"'"'"' && cp -p {} '"'"'"'$abs_fsa_templates'"'"'"'/{}"') 2>/dev/null || true
            # Copy directories structure
            (cd templates && find . -type d \
                -not -path "./commands*" \
                -not -path "./.genreleases*" \
                -not -path "./.*" \
                -print0 | xargs -0 -I {} mkdir -p "$abs_fsa_templates/{}") 2>/dev/null || true
        fi
        log_info "Copied templates -> .$agent/.fsa/templates (excluding commands, hidden files, vscode-settings.json, and .genreleases)"
    fi

    # Copy template version file if it exists
    if [[ -f "version" ]]; then
        cp version "$FSA_DIR/templates/version"
        log_info "Copied template version file"
    fi

    # Inject variant into plan-template.md within agent-specific .fsa/templates if present
    local plan_tpl="$agent_dir/.fsa/templates/plan-template.md"
    if [[ -f "$plan_tpl" ]]; then
        plan_norm=$(tr -d '\r' < "$plan_tpl")
        # Extract script command from YAML frontmatter
        script_command=$(printf '%s\n' "$plan_norm" | awk -v sv="$script" '/^[[:space:]]*'"$script"':[[:space:]]*/ {sub(/^[[:space:]]*'"$script"':[[:space:]]*/, ""); print; exit}')
        if [[ -n $script_command ]]; then
            # Always prefix with .<agent>/.fsa/ for plan usage inside packaged variant
            script_command=".$agent/.fsa/$script_command"
            # Replace {SCRIPT} placeholder with the script command and __AGENT__ with agent name
            substituted=$(sed "s|{SCRIPT}|${script_command}|g" "$plan_tpl" | tr -d '\r' | sed "s|__AGENT__|${agent}|g")
            # Strip YAML frontmatter from plan template output (keep body only)
            stripped=$(printf '%s\n' "$substituted" | awk 'BEGIN{fm=0;dash=0} /^---$/ {dash++; if(dash==1){fm=1; next} else if(dash==2){fm=0; next}} {if(!fm) print}')
            printf '%s\n' "$stripped" > "$plan_tpl"
        else
            log_warn "No plan-template script command found for $script in YAML frontmatter"
        fi
    fi

    # Generate agent-specific command structure
    local ARGUMENTS="{ARGS}"  # Default argument format
    case $agent in
        claude)
            mkdir -p "$base_dir/.claude/commands"
            generate_commands claude md "$ARGUMENTS" "$base_dir/.claude/commands" "$script" ;;
        codex)
            mkdir -p "$base_dir/.codex/commands"
            generate_commands codex md "$ARGUMENTS" "$base_dir/.codex/commands" "$script" ;;
    esac
    # Create zip archive
    ( cd "$base_dir" && zip -r "../fsa-template-${agent}-${NEW_VERSION}.zip" . )
    log_info "✅ Created fsa-template-${agent}-${NEW_VERSION}.zip"
}

# Determine agent and script lists
ALL_AGENTS=(claude codex)
ALL_SCRIPTS=(sh)

# Function to normalize comma/space separated lists
norm_list() {
    tr ',\n' '  ' | awk '{for(i=1;i<=NF;i++){if(!seen[$i]++){printf((out?" ":"") $i)}}}END{printf("\n")}'
}

# Function to validate subset
validate_subset() {
    local type=$1; shift; local allowed_name=$1; shift; local items=("$@")
    local ok=1

    # Get the allowed array based on the name
    local -a allowed_array
    if [[ $allowed_name == "ALL_AGENTS" ]]; then
        allowed_array=("${ALL_AGENTS[@]}")
    elif [[ $allowed_name == "ALL_SCRIPTS" ]]; then
        allowed_array=("${ALL_SCRIPTS[@]}")
    fi

    for it in "${items[@]}"; do
        local found=0
        for a in "${allowed_array[@]}"; do [[ $it == "$a" ]] && { found=1; break; }; done
        if [[ $found -eq 0 ]]; then
            log_error "Unknown $type '$it' (allowed: ${allowed_array[*]})"
            ok=0
        fi
    done
    return $ok
}

# Parse agent list
if [[ -n $AGENTS ]]; then
    # Simple conversion to array
    AGENT_LIST=($AGENTS)
else
    AGENT_LIST=("${ALL_AGENTS[@]}")
fi

# Parse script list
if [[ -n $SCRIPTS ]]; then
    # Simple conversion to array
    SCRIPT_LIST=($SCRIPTS)
else
    SCRIPT_LIST=("${ALL_SCRIPTS[@]}")
fi

log_info "Building for agents: ${AGENT_LIST[*]}"
log_info "Building for scripts: ${SCRIPT_LIST[*]}"
echo ""

# Build all variants
for agent in "${AGENT_LIST[@]}"; do
    for script in "${SCRIPT_LIST[@]}"; do
        build_variant "$agent" "$script"
    done
done

echo ""
log_info "🎉 Template packages built successfully!"
log_info "📁 Archives in $GENRELEASES_DIR:"
ls -1 "$GENRELEASES_DIR"/fsa-template-*-"${NEW_VERSION}".zip
