#!/bin/bash

# Local debugging example script

echo "=== FSA Kit Local Debugging ==="

# 1. Set debug environment variables
export RUST_LOG=debug
export RUST_BACKTRACE=1

# 2. Build debug binary
echo "Building debug binary..."
cargo build

# 3. Run basic tests
echo -e "\n=== Testing Basic Commands ==="
./target/debug/fsa --version
./target/debug/fsa --help

echo -e "\n=== Testing check Command ==="
./target/debug/fsa check

echo -e "\n=== Testing init Help ==="
./target/debug/fsa init --help

# 4. Test configuration reading
echo -e "\n=== Testing AI Option Configuration ==="
echo "Available AI assistants should include claude"

# 5. Create temporary test directory
echo -e "\n=== Testing Project Initialization ==="
TEMP_DIR="/tmp/fsa-debug-test"
rm -rf "$TEMP_DIR"
mkdir -p "$TEMP_DIR"

echo "Trying to initialize a project in $TEMP_DIR..."
cd "$TEMP_DIR"
~/Develop/md/ai-coding/fsa-kit/target/debug/fsa init test-project --ai claude --ignore-agent-tools || echo "Initialization failed (expected because GitHub release is unavailable)"

# Cleanup
echo -e "\n=== Cleaning Test Environment ==="
rm -rf "$TEMP_DIR"
echo "Debugging complete!"
