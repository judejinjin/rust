# Cargo Embed Configuration Reference

## Embed.toml Profiles

The project now includes three cargo-embed profiles for different debugging scenarios:

### 1. Default Profile
```bash
cargo embed --bin <binary_name>
```
- RTT logging enabled
- GDB debugging disabled
- Good for basic development and RTT output

### 2. Debug Profile  
```bash
cargo embed --bin <binary_name> debug
```
- RTT logging enabled
- GDB debugging enabled on localhost:2331
- Full debugging capabilities
- Use with GDB client for step debugging

### 3. Release Profile
```bash
cargo embed --bin <binary_name> release
```
- RTT logging disabled
- GDB debugging disabled
- Minimal overhead for production testing

## Example Usage

```bash
# Basic development with RTT output
cargo embed --bin mmio

# Full debugging session
cargo embed --bin hal debug --features hal,pac

# Production testing
cargo embed --bin pac release --features pac

# Debug the board support (fallback version without board feature)
cargo embed --bin board_support debug
```

## GDB Integration

When using the debug profile, you can connect with GDB:

```bash
# In another terminal after starting cargo embed with debug profile
arm-none-eabi-gdb target/thumbv7em-none-eabihf/debug/<binary_name>
(gdb) target remote localhost:2331
(gdb) load
(gdb) continue
```

## Configuration Details

The Embed.toml file defines:
- Target chip: nRF52833_xxAA
- RTT settings for real-time logging
- GDB connection parameters
- Profile-specific debugging options

Each profile is optimized for different development phases from initial coding through production deployment.