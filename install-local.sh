#!/bin/bash

# FSA Kit local installation script
# Build release binary and install globally

set -e

# Color definitions
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Global variables
INSTALL_PATH=""

# Logging functions
log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

log_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check prerequisites
check_prerequisites() {
    log_info "Checking prerequisites..."

    # Check Rust toolchain
    if ! command -v cargo &> /dev/null; then
        log_error "Cargo not found. Please install Rust toolchain first: https://rustup.rs/"
        exit 1
    fi

    # Check whether current directory is FSA Kit project root
    if [[ ! -f "Cargo.toml" ]] || [[ ! -d "src" ]]; then
        log_error "Current directory is not the FSA Kit project root"
        exit 1
    fi

    log_success "Prerequisite checks passed"
}

# Build project
build_project() {
    log_info "Building FSA Kit..."

    # Clean previous build
    if [[ -d "target/release" ]]; then
        log_info "Cleaning previous build artifacts..."
        cargo clean
    fi

    # Build release version
    log_info "Building release binary..."
    cargo build --release

    if [[ $? -eq 0 ]]; then
        log_success "Build completed"
    else
        log_error "Build failed"
        exit 1
    fi
}

# Detect installation directory
detect_install_dir() {
    # Check common global installation directories
    local install_dirs=(
        "$HOME/.local/bin"
        "$HOME/.cargo/bin"
        "/usr/local/bin"
        "/opt/local/bin"
    )

    # Prefer user-local directories
    for dir in "${install_dirs[@]}"; do
        if [[ -d "$dir" ]] && [[ -w "$dir" ]]; then
            echo "$dir"
            return 0
        fi
    done

    # If no writable directory, try creating ~/.local/bin
    local local_bin="$HOME/.local/bin"
    if [[ ! -d "$local_bin" ]]; then
        log_info "Creating ~/.local/bin directory..."
        mkdir -p "$local_bin"
    fi

    if [[ -w "$local_bin" ]]; then
        echo "$local_bin"
        return 0
    fi

    # Finally fallback to /usr/local/bin (may require sudo)
    echo "/usr/local/bin"
    return 0
}

# Install binary
install_binary() {
    log_info "Installing FSA Kit globally..."

    local binary_path="target/release/fsa"

    # Check whether built binary exists
    if [[ ! -f "$binary_path" ]]; then
        log_error "Built binary not found: $binary_path"
        exit 1
    fi

    # Detect installation directory
    local install_dir
    install_dir=$(detect_install_dir)

    # Set global variable
    INSTALL_PATH="$install_dir/fsa"

    # Use sudo if required
    if [[ ! -w "$install_dir" ]]; then
        log_warning "Administrator permission required to install into $install_dir"
        if command -v sudo &> /dev/null; then
            sudo cp "$binary_path" "$INSTALL_PATH"
            sudo chmod 755 "$INSTALL_PATH"
        else
            log_error "sudo is required but not available"
            log_info "Please copy $binary_path to $INSTALL_PATH manually"
            exit 1
        fi
    else
        # Install with user permission
        cp "$binary_path" "$INSTALL_PATH"
        chmod 755 "$INSTALL_PATH"
    fi

    log_success "FSA Kit installed at: $INSTALL_PATH"
}

# Verify installation
verify_installation() {
    log_info "Verifying installation..."

    # Directly check installed file and executable bit
    if [[ -f "$INSTALL_PATH" ]] && [[ -x "$INSTALL_PATH" ]]; then
        log_success "FSA Kit successfully installed at: $INSTALL_PATH"

        # Try reading version with timeout protection
        local installed_version="unknown"
        if command -v timeout &> /dev/null; then
            installed_version=$(timeout 2 "$INSTALL_PATH" --version 2>/dev/null || echo "unknown")
        else
            # If timeout is unavailable, skip version check
            log_warning "Cannot verify version (timeout command not available)"
            return 0
        fi

        if [[ "$installed_version" != "unknown" ]]; then
            log_success "Version: $installed_version"
        fi

        return 0
    else
        log_error "FSA Kit installation failed or file is not executable"
        log_info "Expected path: $INSTALL_PATH"
        return 1
    fi
}

# Show usage
show_usage() {
    echo
    echo "FSA Kit installation complete!"
    echo
    echo "Usage:"
    echo "  fsa init <project-name>     # Initialize a new project"
    echo "  fsa check                   # Check system requirements"
    echo "  fsa --help                  # Show help"
    echo
    echo "More information: https://github.com/kyoko-df//fsa-kit"
    echo
}

# Uninstall FSA Kit
uninstall_fsa() {
    log_info "Starting FSA Kit uninstallation..."

    # Detect possible installation paths
    local install_paths=(
        "$HOME/.local/bin/fsa"
        "$HOME/.cargo/bin/fsa"
        "/usr/local/bin/fsa"
        "/opt/local/bin/fsa"
    )

    local removed=false
    local install_path=""

    # Find and remove binary
    for path in "${install_paths[@]}"; do
        if [[ -f "$path" ]]; then
            rm -f "$path"
            log_info "Removed: $path"
            install_path="$path"
            removed=true
        fi
    done

    # If not found above, try detected install dir
    if [[ -z "$install_path" ]]; then
        local detected_dir
        detected_dir=$(detect_install_dir)
        install_path="$detected_dir/fsa"
        if [[ -f "$install_path" ]]; then
            rm -f "$install_path"
            log_info "Removed: $install_path"
            removed=true
        fi
    fi

    # Remove PATH entries from shell configs
    local shell_configs=(
        "$HOME/.bashrc"
        "$HOME/.bash_profile"
        "$HOME/.profile"
        "$HOME/.zshrc"
    )

    for config in "${shell_configs[@]}"; do
        if [[ -f "$config" ]]; then
            # Remove FSA Kit related lines
            if grep -q "# FSA Kit" "$config" 2>/dev/null; then
                # Remove # FSA Kit and following export PATH line
                sed -i.bak '/# FSA Kit/,/export PATH.*fsa.*bin/d' "$config" 2>/dev/null || true
                log_info "Removed PATH config from $config"
            fi
        fi
    done

    if [[ "$removed" == true ]]; then
        log_success "FSA Kit uninstalled"
        echo ""
        echo "Restart your terminal or run the following commands:"
        echo "  source ~/.bashrc  # bash"
        echo "  source ~/.zshrc   # zsh"
    else
        log_warning "No FSA Kit installation found"
    fi
}

# Cleanup function
cleanup() {
    if [[ $? -ne 0 ]]; then
        log_error "An error occurred during installation"
    fi
}

# Main function
main() {
    trap cleanup EXIT

    log_info "Starting local FSA Kit installation..."
    echo

    check_prerequisites
    echo

    build_project
    echo

    install_binary
    echo

    if verify_installation; then
        show_usage
    else
        echo
        log_info "Installation completed but PATH must be configured manually"
        echo "Add the following directory to your PATH:"
        echo "  export PATH=\"\$(dirname \"$install_path\"):\$PATH\""
        echo
    fi
}

# Handle command line arguments
case "${1:-}" in
    --help|-h)
        echo "FSA Kit local installation script"
        echo
        echo "Usage: $0 [options]"
        echo
        echo "Options:"
        echo "  --help, -h       Show help"
        echo "  --clean          Clean before build"
        echo "  --uninstall      Uninstall FSA Kit"
        echo
        exit 0
        ;;
    --clean)
        log_info "Cleaning build artifacts..."
        cargo clean
        log_success "Cleanup complete"
        exit 0
        ;;
    --uninstall|-u)
        uninstall_fsa
        exit 0
        ;;
    "")
        # Run installation by default
        main
        ;;
    *)
        log_error "Unknown option: $1"
        echo "Use --help for usage information"
        exit 1
        ;;
esac
