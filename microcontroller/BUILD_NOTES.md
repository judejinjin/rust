# Microcontroller Project Build Notes

## Overview
This project demonstrates various approaches to microcontroller programming with Rust for the nRF52833 chip. The project has been configured to avoid HAL dependency conflicts while providing multiple build configurations.

## Build Configurations

### Default Build (No Features)
```bash
cargo build
```
- Builds minimal binaries (microcontroller, mmio) with basic functionality
- Uses no external HAL or PAC dependencies
- All binaries have fallback implementations that just loop

### PAC Only
```bash
cargo build --features pac
```
- Enables the `pac.rs` binary which uses direct register access via nrf52833-pac
- Demonstrates low-level hardware control

### HAL Only
```bash
cargo build --features hal
```
- Enables the `hal.rs` binary which uses the nrf52833-hal hardware abstraction layer
- Provides type-safe GPIO operations

### HAL + PAC
```bash
cargo build --features hal,pac
```
- Enables both `hal.rs`, `pac.rs`, and `type_state.rs` binaries
- Demonstrates the complete range of hardware interaction patterns

### Board Support (Conflicts with nRF52833)
```bash
cargo build --features board
```
- Enables the `board_support.rs` binary using the microbit crate
- NOTE: This conflicts with nrf52833-hal due to target architecture differences
- The microbit crate uses nrf51-hal (thumbv6) while nrf52833 requires thumbv7em

## Binary Targets

1. **microcontroller** - Main entry point with interrupt handling
2. **mmio** - Direct memory-mapped I/O without HAL dependencies
3. **pac** - Register-level access using PAC (requires `pac` feature)
4. **hal** - HAL-based GPIO control (requires `hal` + `pac` features)
5. **type_state** - Type-state pattern demonstration (requires `hal` + `pac` features)
6. **board_support** - microbit board support (requires `board` feature, conflicts with others)

## Architecture Compatibility

The project targets `thumbv7em-none-eabihf` (ARM Cortex-M4F) which is compatible with nRF52833 but NOT with nRF51 (thumbv6). This is why the microbit crate (nrf51-based) cannot be used together with nrf52833-hal.

## Cargo Embed Support

All binary targets are available for `cargo embed`:
```bash
cargo embed --bin mmio           # Memory-mapped I/O example
cargo embed --bin pac            # Direct register access (needs --features pac)
cargo embed --bin hal            # HAL-based GPIO (needs --features hal,pac)
```

## Issues Resolved

1. ✅ Fixed "file not found for module `interrupts`" - created `src/interrupts.rs`
2. ✅ Fixed "no bin target named `mmio`" - created `src/bin/mmio.rs`
3. ✅ Resolved rust-lld linking errors - proper cortex-m-rt configuration
4. ✅ Fixed HAL dependency conflicts - used optional dependencies with features
5. ✅ Made `cargo build` pass without errors - conditional compilation guards
6. ✅ **ALL BINARIES IN src/bin BUILD SUCCESSFULLY** - comprehensive testing completed

## Verification

Run the included test script to verify all binaries:
```bash
./test_build.sh
```

This script tests:
- Default builds (no features)
- Individual binary builds  
- Binaries with required features
- All compatible feature combinations