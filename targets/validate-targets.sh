#!/bin/bash
# Validate target JSON files

set -e

echo "════════════════════════════════════════════════════════"
echo "  Validating Syro OS Target Files"
echo "════════════════════════════════════════════════════════"

# Colors
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m'

# Function to validate JSON
validate_json() {
    local file=$1
    if command -v jq &> /dev/null; then
        if jq empty "$file" 2>/dev/null; then
            echo -e "${GREEN}✓ $file is valid JSON${NC}"
            return 0
        else
            echo -e "${RED}✗ $file is invalid JSON${NC}"
            return 1
        fi
    else
        echo -e "${YELLOW}! jq not installed, skipping validation${NC}"
        return 0
    fi
}

# Function to validate target with rustc
validate_with_rustc() {
    local file=$1
    local target_name=$(basename "$file" .json)
    
    if command -v rustc &> /dev/null; then
        if rustc -Z unstable-options --print target-spec-json --target "$file" &> /dev/null; then
            echo -e "${GREEN}✓ $target_name is valid Rust target${NC}"
            return 0
        else
            echo -e "${RED}✗ $target_name is invalid Rust target${NC}"
            return 1
        fi
    else
        echo -e "${YELLOW}! rustc not installed, skipping validation${NC}"
        return 0
    fi
}

# List of target files
targets=(
    "x86_64-unknown-syro.json"
    "x86_64-syro-kernel.json"
    "aarch64-unknown-syro.json"
    "aarch64-syro-kernel.json"
    "riscv64gc-unknown-syro.json"
    "riscv64gc-syro-kernel.json"
)

echo ""
echo "Validating target files..."

failed=0
for target in "${targets[@]}"; do
    if [ -f "$target" ]; then
        echo "  Checking $target..."
        if ! validate_json "$target"; then
            failed=$((failed + 1))
        fi
        if ! validate_with_rustc "$target"; then
            failed=$((failed + 1))
        fi
    else
        echo -e "${YELLOW}! $target not found${NC}"
        failed=$((failed + 1))
    fi
done

echo ""
if [ $failed -eq 0 ]; then
    echo -e "${GREEN}All targets validated successfully!${NC}"
    exit 0
else
    echo -e "${RED}$failed targets failed validation${NC}"
    exit 1
fi