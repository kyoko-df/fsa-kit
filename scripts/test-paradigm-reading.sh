#!/usr/bin/env bash

# Test script to verify paradigm reading from project-info.json
# Usage: ./scripts/test-paradigm-reading.sh

set -e

echo "=== Testing Paradigm Reading from project-info.json ==="
echo

# Create a temporary test directory
TEST_DIR=$(mktemp -d)
echo "Created test directory: $TEST_DIR"

# Create .fsa directory structure
mkdir -p "$TEST_DIR/.fsa"

# Test Case 1: project-info.json with paradigm field
echo "Test Case 1: project-info.json with paradigm field"
cat > "$TEST_DIR/.fsa/project-info.json" << 'EOF'
{
  "name": "test-project-frontend",
  "project_type": "frontend",
  "local_path": "/tmp/test-project/frontend",
  "remote_url": null,
  "frontend_path": null,
  "backend_path": "/tmp/test-project/backend",
  "ai_agent": "claude",
  "paradigm": "none",
  "created_at": "2025-10-27T00:00:00Z",
  "updated_at": "2025-10-27T00:00:00Z"
}
EOF

# Test reading with jq
if command -v jq >/dev/null 2>&1; then
    PARADIGM=$(jq -r '.paradigm // ""' "$TEST_DIR/.fsa/project-info.json" 2>/dev/null || echo "")
    if [[ "$PARADIGM" == "null" ]]; then
        PARADIGM=""
    fi

    if [[ "$PARADIGM" == "none" ]]; then
        echo "✓ Successfully read paradigm: $PARADIGM"
    else
        echo "✗ Failed to read paradigm. Got: '$PARADIGM'"
        exit 1
    fi
else
    echo "⚠ jq not installed, skipping test"
fi

echo

# Test Case 2: project-info.json without paradigm field
echo "Test Case 2: project-info.json without paradigm field"
cat > "$TEST_DIR/.fsa/project-info.json" << 'EOF'
{
  "name": "test-project-backend",
  "project_type": "backend",
  "local_path": "/tmp/test-project/backend",
  "remote_url": null,
  "frontend_path": "/tmp/test-project/frontend",
  "backend_path": null,
  "ai_agent": "claude",
  "created_at": "2025-10-27T00:00:00Z",
  "updated_at": "2025-10-27T00:00:00Z"
}
EOF

if command -v jq >/dev/null 2>&1; then
    PARADIGM=$(jq -r '.paradigm // ""' "$TEST_DIR/.fsa/project-info.json" 2>/dev/null || echo "")
    if [[ "$PARADIGM" == "null" ]]; then
        PARADIGM=""
    fi

    if [[ -z "$PARADIGM" ]]; then
        echo "✓ Correctly handled missing paradigm field (empty string)"
    else
        echo "✗ Expected empty string, got: '$PARADIGM'"
        exit 1
    fi
else
    echo "⚠ jq not installed, skipping test"
fi

echo

# Test Case 3: project-info.json with null paradigm
echo "Test Case 3: project-info.json with null paradigm"
cat > "$TEST_DIR/.fsa/project-info.json" << 'EOF'
{
  "name": "test-project-backend",
  "project_type": "backend",
  "local_path": "/tmp/test-project/backend",
  "remote_url": null,
  "frontend_path": "/tmp/test-project/frontend",
  "backend_path": null,
  "ai_agents": ["claude"],
  "paradigm": null,
  "created_at": "2025-10-27T00:00:00Z",
  "updated_at": "2025-10-27T00:00:00Z"
}
EOF

if command -v jq >/dev/null 2>&1; then
    PARADIGM=$(jq -r '.paradigm // ""' "$TEST_DIR/.fsa/project-info.json" 2>/dev/null || echo "")
    if [[ "$PARADIGM" == "null" ]]; then
        PARADIGM=""
    fi

    if [[ -z "$PARADIGM" ]]; then
        echo "✓ Correctly handled null paradigm (converted to empty string)"
    else
        echo "✗ Expected empty string, got: '$PARADIGM'"
        exit 1
    fi
else
    echo "⚠ jq not installed, skipping test"
fi

echo

# Test Case 4: Different paradigm values
echo "Test Case 4: Testing different paradigm values"
for paradigm in "none" "custom-paradigm"; do
    cat > "$TEST_DIR/.fsa/project-info.json" << EOF
{
  "name": "test-project",
  "project_type": "frontend",
  "local_path": "/tmp/test-project",
  "paradigm": "$paradigm"
}
EOF

    if command -v jq >/dev/null 2>&1; then
        PARADIGM=$(jq -r '.paradigm // ""' "$TEST_DIR/.fsa/project-info.json" 2>/dev/null || echo "")
        if [[ "$PARADIGM" == "null" ]]; then
            PARADIGM=""
        fi

        if [[ "$PARADIGM" == "$paradigm" ]]; then
            echo "  ✓ $paradigm"
        else
            echo "  ✗ Expected '$paradigm', got: '$PARADIGM'"
            exit 1
        fi
    else
        echo "  ⚠ jq not installed, skipping test"
    fi
done

echo

# Cleanup
rm -rf "$TEST_DIR"
echo "Cleaned up test directory"

echo
echo "=== All tests passed! ==="
