#!/bin/bash

# Local Documentation Build Script
# Replaces GitHub Actions docs workflow for local documentation builds

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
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

# Check if docs directory exists
if [ ! -d "docs" ]; then
    log_error "docs directory not found. Please run this script from the project root."
    exit 1
fi

log_info "Starting local documentation build..."

# Check if DocFX is available
if ! command -v docfx &> /dev/null; then
    log_warn "DocFX not found. Attempting to install..."

    # Check if .NET is available
    if ! command -v dotnet &> /dev/null; then
        log_error ".NET SDK is required but not installed."
        log_info "Please install .NET SDK 8.x from: https://dotnet.microsoft.com/download"
        exit 1
    fi

    # Install DocFX globally
    log_step "Installing DocFX..."
    dotnet tool install -g docfx

    if [ $? -ne 0 ]; then
        log_error "Failed to install DocFX"
        exit 1
    fi

    log_info "✅ DocFX installed successfully"
fi

# Navigate to docs directory
cd docs

# Check if docfx.json exists
if [ ! -f "docfx.json" ]; then
    log_error "docfx.json not found in docs directory"
    log_info "Please ensure DocFX is properly configured for this project"
    exit 1
fi

# Build documentation
log_step "Building documentation with DocFX..."
docfx docfx.json

if [ $? -eq 0 ]; then
    log_info "✅ Documentation build completed successfully"
else
    log_error "❌ Documentation build failed"
    exit 1
fi

# Navigate back to project root
cd ..

# Check if _site directory was created
if [ -d "docs/_site" ]; then
    log_info "📚 Documentation built successfully!"
    log_info "📁 Output directory: docs/_site/"

    # Check if we can serve the docs locally
    if command -v python3 &> /dev/null; then
        log_info ""
        log_info "To serve documentation locally:"
        log_info "  cd docs/_site && python3 -m http.server 8000"
        log_info "  Then open: http://localhost:8000"
    elif command -v python &> /dev/null; then
        log_info ""
        log_info "To serve documentation locally:"
        log_info "  cd docs/_site && python -m SimpleHTTPServer 8000"
        log_info "  Then open: http://localhost:8000"
    else
        log_info ""
        log_info "To serve documentation locally, use any static file server"
        log_info "Documentation files are in: docs/_site/"
    fi
else
    log_warn "Documentation output directory not found"
    log_info "Check DocFX configuration in docs/docfx.json"
fi