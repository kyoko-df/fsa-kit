#!/bin/bash

# Complete Local Build Script
# Runs all build processes: code quality, tests, release binary, and documentation

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
PURPLE='\033[0;35m'
NC='\033[0m' # No Color

# Function to print colored output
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

log_header() {
    echo -e "${PURPLE}[BUILD]${NC} $1"
}

# Function to run a build step
run_step() {
    local step_name="$1"
    local script_path="$2"

    log_header "Running $step_name..."
    echo "=================================="

    if [ -f "$script_path" ]; then
        chmod +x "$script_path"
        if "$script_path"; then
            log_info "✅ $step_name completed successfully"
        else
            log_error "❌ $step_name failed"
            return 1
        fi
    else
        log_error "Build script not found: $script_path"
        return 1
    fi

    echo ""
}

# Check if we're in the project root
if [ ! -f "Cargo.toml" ]; then
    log_error "Please run this script from the project root directory"
    exit 1
fi

log_header "🚀 Starting complete build process for FSA Kit"
echo "=============================================="
echo ""

# Variables for tracking build status
RELEASE_SUCCESS=false
DOCS_SUCCESS=false

# Step 1: Release Build
if run_step "Release Build" "./build/build-release.sh"; then
    RELEASE_SUCCESS=true
fi

echo ""

# # Step 2: Documentation Build (optional, continues even if it fails)
# if [ -d "docs" ]; then
#     if run_step "Documentation Build" "./build/build-docs.sh"; then
#         DOCS_SUCCESS=true
#     else
#         log_warn "Documentation build failed, but continuing..."
#     fi
# else
#     log_warn "No docs directory found, skipping documentation build"
# fi

echo ""

# Final summary
log_header "🏁 Build Summary"
echo "=================="

if [ "$RELEASE_SUCCESS" = true ]; then
    log_info "✅ Release build: SUCCESS"
else
    log_error "❌ Release build: FAILED"
fi

if [ "$DOCS_SUCCESS" = true ]; then
    log_info "✅ Documentation build: SUCCESS"
elif [ -d "docs" ]; then
    log_warn "⚠️ Documentation build: FAILED"
else
    log_info "⏭️ Documentation build: SKIPPED (no docs directory)"
fi

echo ""

if [ "$RELEASE_SUCCESS" = true ]; then
    log_info "🎉 Build process completed!"
    log_info ""
    log_info "Next steps:"
    log_info "  • Test the binary: ./target/release/fsa --help"
    log_info "  • Install locally: cargo install --path ."

    if [ "$DOCS_SUCCESS" = true ]; then
        log_info "  • View docs: cd docs/_site && python3 -m http.server 8000"
    fi

    exit 0
else
    log_error "❌ Build process failed"
    exit 1
fi