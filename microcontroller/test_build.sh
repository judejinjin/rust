#!/bin/bash

# Test script to verify all binaries in src/bin can be built successfully
# Run this from the microcontroller project root

echo "Testing microcontroller project binary builds..."

# Test 1: Default build (all binaries with no features)
echo -e "\n1. Testing default build (no features)..."
if cargo build; then
    echo "✅ Default build: SUCCESS"
else
    echo "❌ Default build: FAILED"
    exit 1
fi

# Test 2: Individual binaries without features
echo -e "\n2. Testing individual binaries without features..."
for binary in mmio hal pac type_state board_support; do
    echo "   Building $binary..."
    if cargo build --bin $binary; then
        echo "   ✅ $binary: SUCCESS"
    else
        echo "   ❌ $binary: FAILED"
        exit 1
    fi
done

# Test 3: Binaries with required features
echo -e "\n3. Testing binaries with required features..."

echo "   Building pac with pac feature..."
if cargo build --bin pac --features pac; then
    echo "   ✅ pac (with feature): SUCCESS"
else
    echo "   ❌ pac (with feature): FAILED"
    exit 1
fi

echo "   Building hal with hal,pac features..."
if cargo build --bin hal --features hal,pac; then
    echo "   ✅ hal (with features): SUCCESS"
else
    echo "   ❌ hal (with features): FAILED"
    exit 1
fi

echo "   Building type_state with hal,pac features..."
if cargo build --bin type_state --features hal,pac; then
    echo "   ✅ type_state (with features): SUCCESS"
else
    echo "   ❌ type_state (with features): FAILED"
    exit 1
fi

# Test 4: Feature combinations
echo -e "\n4. Testing feature combinations..."

echo "   Building with pac feature..."
if cargo build --features pac; then
    echo "   ✅ --features pac: SUCCESS"
else
    echo "   ❌ --features pac: FAILED"
    exit 1
fi

echo "   Building with hal feature..."
if cargo build --features hal; then
    echo "   ✅ --features hal: SUCCESS"
else
    echo "   ❌ --features hal: FAILED"
    exit 1
fi

echo "   Building with hal,pac features..."
if cargo build --features hal,pac; then
    echo "   ✅ --features hal,pac: SUCCESS"
else
    echo "   ❌ --features hal,pac: FAILED"
    exit 1
fi

echo -e "\n🎉 All binary builds SUCCESSFUL!"
echo -e "\nNote: The 'board' feature is intentionally excluded as it conflicts"
echo "with the thumbv7em target (microbit crate requires thumbv6)."

echo -e "\nAvailable binaries:"
echo "  - microcontroller (main program with interrupts)"
echo "  - mmio (direct memory-mapped I/O)"
echo "  - pac (register access - use --features pac)"
echo "  - hal (HAL-based GPIO - use --features hal,pac)"
echo "  - type_state (type safety demo - use --features hal,pac)"
echo "  - board_support (microbit support - conflicts with nrf52833)"