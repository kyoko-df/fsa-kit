# Local Build Guide

This document explains how to build FSA Kit locally without GitHub Actions.

## Prerequisites

- **Rust toolchain** (rustc 1.70+)
- **Cargo** (included with Rust)
- **.NET SDK 8.x** (optional, for documentation building)

## Quick Start

### Complete Build (Recommended)
```bash
# Run all build processes
./scripts/build-all.sh
```

This will:
- ✅ Build and test the release binary
- ✅ Run code quality checks
- ✅ Create release package
- ✅ Build documentation (if docs/ directory exists)

### Individual Build Scripts

#### Release Binary
```bash
# Build release binary with tests
./scripts/build-release.sh
```

Output:
- Binary: `./target/release/fsa`
- Release files: `./release/`
- Archive: `fsa-kit-{version}-{os}-{arch}.tar.gz`

#### Documentation
```bash
# Build documentation with DocFX
./scripts/build-docs.sh
```

Requirements:
- .NET SDK 8.x
- DocFX (auto-installed if missing)

Output:
- Documentation: `./docs/_site/`

## Manual Build Commands

### Development Build
```bash
cargo build
```

### Release Build
```bash
cargo build --release
```

### Run Tests
```bash
cargo test
```

### Code Quality
```bash
cargo clippy
cargo fmt
```

## Installation

### Local Installation
```bash
# Install from current directory
cargo install --path .
```

### Using the Binary Directly
```bash
# Run without installation
./target/release/fsa --help
```

## Troubleshooting

### Permission Issues
```bash
# Make scripts executable
chmod +x scripts/*.sh
```

### Missing Dependencies
- **Rust**: Install from https://rustup.rs/
- **.NET SDK**: Install from https://dotnet.microsoft.com/download
- **DocFX**: Auto-installed by build-docs.sh

### Build Failures
1. Check Rust version: `rustc --version`
2. Update Rust: `rustup update`
3. Clean build cache: `cargo clean`
4. Retry build

## Migration from GitHub Actions

This project was migrated from GitHub Actions to local builds:

- ❌ Removed: `.github/workflows/` directory
- ✅ Added: Local build scripts in `scripts/`
- ✅ Updated: Documentation with local build instructions

The local build scripts provide the same functionality as the previous GitHub Actions workflows:
- Release building and packaging
- Documentation generation
- Code quality checks
- Test execution