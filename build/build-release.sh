#!/bin/bash

# Local Release Build Script
# Replaces GitHub Actions release workflow for local project builds

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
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

# Check if we're in the project root
if [ ! -f "Cargo.toml" ]; then
    log_error "Please run this script from the project root directory"
    exit 1
fi

log_info "Starting local release build..."

# Get current version from Cargo.toml
CURRENT_VERSION=$(grep '^version = ' Cargo.toml | head -n1 | sed 's/version = "\(.*\)"/\1/')
log_info "Current version: $CURRENT_VERSION"

# Build the project
log_info "Building release binary..."
cargo build --release

if [ $? -eq 0 ]; then
    log_info "✅ Release build completed successfully"
    log_info "Binary location: ./target/release/fsa"
else
    log_error "❌ Release build failed"
    exit 1
fi

# Run tests
log_info "Running tests..."
cargo test

if [ $? -eq 0 ]; then
    log_info "✅ All tests passed"
else
    log_error "❌ Tests failed"
    exit 1
fi

# Run clippy for code quality checks
log_info "Running code quality checks..."
if cargo clippy -- -D warnings; then
    log_info "✅ Code quality checks passed"
else
    log_warn "⚠️ Code quality checks found issues"
fi

# Create release directory
RELEASE_DIR="./release"
mkdir -p "$RELEASE_DIR"

# Copy binary to release directory
cp "./target/release/fsa" "$RELEASE_DIR/"

# Copy important files to release directory
cp "README.md" "$RELEASE_DIR/" 2>/dev/null || log_warn "README.md not found"
cp "LICENSE" "$RELEASE_DIR/" 2>/dev/null || log_warn "LICENSE file not found"

# Build template packages if templates directory exists
if [ -d "templates" ]; then
    log_info "Building template packages..."
    chmod +x "./build/build-templates.sh"
    if "./build/build-templates.sh" "v${CURRENT_VERSION}"; then
        log_info "✅ Template packages built successfully"
        # Copy template archives to release directory
        if [ -d ".genreleases" ]; then
            cp .genreleases/*.zip "$RELEASE_DIR/" 2>/dev/null || log_warn "No template archives found"
        fi
    else
        log_warn "⚠️ Template build failed, but continuing with release"
    fi
else
    log_warn "No templates directory found, skipping template packages"
fi

# Create release archive
ARCHIVE_NAME="fsa-kit-${CURRENT_VERSION}-$(uname -s)-$(uname -m).tar.gz"
log_info "Creating release archive: $ARCHIVE_NAME"

cd "$RELEASE_DIR"
tar -czf "../$ARCHIVE_NAME" ./*
cd ..

log_info "✅ Local release build completed!"
log_info "📦 Release archive: $ARCHIVE_NAME"
log_info "📁 Release files in: $RELEASE_DIR/"

# Show what was included
if [ -d ".genreleases" ] && [ "$(ls -A .genreleases/*.zip 2>/dev/null)" ]; then
    log_info "📦 Template packages:"
    ls -1 .genreleases/*.zip | sed 's/.*\//  /'
fi

log_info ""
log_info "To install locally:"
log_info "  cargo install --path ."
log_info ""
log_info "To test the binary:"
log_info "  ./target/release/fsa --help"
