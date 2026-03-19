#!/usr/bin/env bash

# FSA Kit Release Binary Builder
# Builds cross-platform binaries for distribution

set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
VERSION="${VERSION:-$(cd "$PROJECT_ROOT" && cargo metadata --no-deps --format-version 1 | grep -o '"version":"[^"]*"' | cut -d'"' -f4)}"
# Root of Cargo target directory; binaries live in target/<target>/release/
TARGET_DIR="$PROJECT_ROOT/target"
# Match build.rs::create_release_package layout: release/{version}/fsa-kit-{platform}.tar.gz
DIST_DIR="$PROJECT_ROOT/release/$VERSION"
# @todo
S3_BASE_URL=""
S3_VERSION="${VERSION#v}"  # Remove 'v' prefix if present

# Log functions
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

# Supported targets
TARGETS=(
    "aarch64-apple-darwin"
)

# Map Rust target triple to archive base name (matches build.rs platform strings)
archive_name_for_target() {
    local target="$1"
    case "$target" in
        "x86_64-unknown-linux-gnu")
            printf '%s\n' "fsa-kit-linux-x64"
            ;;
        "aarch64-unknown-linux-gnu")
            printf '%s\n' "fsa-kit-linux-arm64"
            ;;
        "x86_64-apple-darwin")
            printf '%s\n' "fsa-kit-darwin-x64"
            ;;
        "aarch64-apple-darwin")
            printf '%s\n' "fsa-kit-darwin-arm64"
            ;;
        *)
            log_error "Unknown target '$target' for archive mapping"
            return 1
            ;;
    esac
}

# Check dependencies
check_dependencies() {
    local missing_deps=()

    if ! command -v cargo >/dev/null 2>&1; then
        missing_deps+=("cargo")
    fi

    if ! command -v rustup >/dev/null 2>&1; then
        missing_deps+=("rustup")
    fi

    if ! command -v tar >/dev/null 2>&1; then
        missing_deps+=("tar")
    fi

    if [ ${#missing_deps[@]} -gt 0 ]; then
        log_error "Missing required dependencies: ${missing_deps[*]}"
        exit 1
    fi
}

# Install Rust targets
install_targets() {
    log_step "Installing Rust targets..."

    for target in "${TARGETS[@]}"; do
        log_info "Adding target: $target"
        rustup target add "$target" || {
            log_warn "Failed to add target: $target"
        }
    done
}

# Clean previous builds
clean_builds() {
    log_step "Cleaning previous builds..."

    cd "$PROJECT_ROOT"
    cargo clean

    if [ -d "$DIST_DIR" ]; then
        rm -rf "$DIST_DIR"
    fi
    mkdir -p "$DIST_DIR"
}

# Build for all targets
build_binaries() {
    log_step "Building binaries for all targets..."

    cd "$PROJECT_ROOT"

    for target in "${TARGETS[@]}"; do
        log_info "Building for $target..."

        if cargo build --release --target "$target"; then
            log_info "✅ Build successful for $target"
        else
            log_error "❌ Build failed for $target"
            continue
        fi
    done
}

# Create archives
create_archives() {
    log_step "Creating distribution archives..."

    for target in "${TARGETS[@]}"; do
        local archive_name
        archive_name="$(archive_name_for_target "$target")" || {
            log_warn "Skipping archive creation for unsupported target: $target"
            continue
        }
        local binary_name="fsa"

        # Adjust for Windows
        if [[ "$target" == *"windows"* ]]; then
            binary_name="fsa.exe"
        fi

        # Cargo places release binaries at target/<target>/release/<binary>
        local binary_path="$TARGET_DIR/$target/release/$binary_name"
        local archive_path="$DIST_DIR/${archive_name}.tar.gz"

        if [ ! -f "$binary_path" ]; then
            log_warn "Binary not found for $target: $binary_path"
            continue
        fi

        log_info "Creating archive: $archive_name"

        # Create temporary directory
        local temp_dir=$(mktemp -d)
        mkdir -p "$temp_dir/fsa-kit"

        # Copy binary
        cp "$binary_path" "$temp_dir/fsa-kit/"

        # Copy installation scripts
        cp "$PROJECT_ROOT/install.sh" "$temp_dir/fsa-kit/" 2>/dev/null || true
        cp "$PROJECT_ROOT/install.ps1" "$temp_dir/fsa-kit/" 2>/dev/null || true

        # Copy documentation
        cp "$PROJECT_ROOT/README.md" "$temp_dir/fsa-kit/" 2>/dev/null || true
        cp "$PROJECT_ROOT/QUICK_START.md" "$temp_dir/fsa-kit/" 2>/dev/null || true

        # Create archive
        cd "$temp_dir"
        tar -czf "$archive_path" fsa-kit/

        # Cleanup
        cd "$PROJECT_ROOT"
        rm -rf "$temp_dir"

        log_info "✅ Created: $archive_path"
    done
}

# Generate checksums
generate_checksums() {
    log_step "Generating checksums..."

    cd "$DIST_DIR"

    # If no archives exist, skip checksum generation gracefully
    shopt -s nullglob
    local archives=( *.tar.gz )
    shopt -u nullglob
    if [ ${#archives[@]} -eq 0 ]; then
        log_warn "No archives found in $DIST_DIR, skipping checksum generation"
        return 0
    fi

    # Generate SHA256 checksums
    sha256sum "${archives[@]}" > checksums.txt
    log_info "✅ Generated SHA256 checksums"

    # Generate MD5 checksums for compatibility
    md5sum "${archives[@]}" > checksums.md5 2>/dev/null || {
        log_warn "MD5 checksum generation failed"
    }
}

# Create release info
create_release_info() {
    log_step "Creating release information..."

    cd "$PROJECT_ROOT"

    cat > "$DIST_DIR/release-info.json" << EOF
{
    "version": "$VERSION",
    "build_date": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
    "targets": [
EOF

    first=true
    for target in "${TARGETS[@]}"; do
        local archive_base
        archive_base="$(archive_name_for_target "$target")" || continue
        local archive_name="${archive_base}.tar.gz"
        if [ -f "$DIST_DIR/$archive_name" ]; then
            if [ "$first" = true ]; then
                first=false
            else
                echo "," >> "$DIST_DIR/release-info.json"
            fi
            cat >> "$DIST_DIR/release-info.json" << EOF
        {
            "target": "$target",
            "archive": "$archive_name",
            "platform": "$(echo $target | cut -d'-' -f1-2)",
            "architecture": "$(echo $target | cut -d'-' -f3)"
        }
EOF
        fi
    done

    cat >> "$DIST_DIR/release-info.json" << EOF
    ]
}
EOF

    log_info "✅ Created release information"
}

# Show S3 upload information
show_s3_info() {
    echo ""
    echo -e "${GREEN}📤 S3 Upload Information:${NC}"
    echo "Base URL: $S3_BASE_URL"
    echo "Version: $S3_VERSION"
    echo ""
    echo -e "${CYAN}Template URLs (template directory):${NC}"
    for agent in claude codex; do
        echo "  $S3_BASE_URL/template/$S3_VERSION/fsa-template-$agent-v$VERSION.zip"
    done

    echo ""
    echo -e "${CYAN}Template Version File:${NC}"
    echo "  $S3_BASE_URL/template/version"
    echo ""
    echo -e "${CYAN}CLI Binary URLs (cli directory):${NC}"
    for target in "${TARGETS[@]}"; do
        local archive_base
        archive_base="$(archive_name_for_target "$target")" || continue
        local archive_name="${archive_base}.tar.gz"
        if [ -f "$DIST_DIR/$archive_name" ]; then
            echo "  $S3_BASE_URL/cli/$S3_VERSION/$archive_name"
        fi
    done
}

# Show summary
show_summary() {
    log_step "Build completed successfully!"

    echo ""
    echo -e "${GREEN}📦 Build Summary:${NC}"
    echo "Version: $VERSION"
    echo "Distribution directory: $DIST_DIR"
    echo ""

    echo -e "${GREEN}📋 Generated files:${NC}"
    ls -la "$DIST_DIR/"

    show_s3_info

    echo ""
    echo -e "${GREEN}🚀 Next steps:${NC}"
    echo "1. Test the binaries: $DIST_DIR/fsa-kit-*/fsa --version"
    echo "2. Upload files to S3: $S3_BASE_URL/$S3_VERSION/"
    echo "3. Update installation scripts if needed"
}

# Main function
main() {
    echo -e "${BLUE}"
    echo "╔══════════════════════════════════════════════════════════════╗"
    echo "║              🏗️  FSA Kit Release Builder                    ║"
    echo "║                  Version: $VERSION                       ║"
    echo "╚══════════════════════════════════════════════════════════════╝"
    echo -e "${NC}"

    check_dependencies
    install_targets
    clean_builds
    build_binaries
    create_archives
    generate_checksums
    create_release_info
    show_summary
}

# Run main function
main "$@"
