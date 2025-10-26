# Debug Profile Usage

## Available Profiles

### 1. Development Profile (`dev` - default)
```bash
cargo build
cargo embed --bin <binary_name>
```
- Optimized for debugging with slight performance optimization
- Includes debug symbols and assertions
- Default profile for development

### 2. Embedded Debug Profile (`embedded-debug`)
```bash
cargo build --profile embedded-debug
```
- Optimized specifically for embedded debugging
- Size-optimized (`opt-level = "s"`) for limited flash memory
- Full debug information retained
- Single codegen unit for better debugging experience

### 3. Release Profile (`release`)
```bash
cargo build --release
```
- Fully optimized for production
- No debug assertions
- Minimal binary size

## Debug Configuration

The project includes GDB debugging support:
```toml
[debug.gdb]
enabled = true
```

## Usage with Cargo Embed

Cargo embed now supports multiple configuration profiles via `Embed.toml`:

### Available Embed Profiles

1. **Default Profile** (minimal debugging):
```bash
cargo embed --bin <binary_name>
# or explicitly:
cargo embed --bin <binary_name> default
```

2. **Debug Profile** (full debugging with GDB):
```bash
cargo embed --bin <binary_name> debug
```

3. **Release Profile** (no debugging):
```bash
cargo embed --bin <binary_name> release
```

### Embed Profile Features

| Profile | RTT Logging | GDB Debug | Use Case |
|---------|------------|-----------|----------|
| default | ✅ | ❌ | Development with RTT output |
| debug | ✅ | ✅ | Full debugging with GDB + RTT |
| release | ❌ | ❌ | Production deployment |

## Profile Comparison

| Feature | dev | embedded-debug | release |
|---------|-----|----------------|---------|
| Debug Info | ✅ | ✅ | ❌ |
| Debug Assertions | ✅ | ✅ | ❌ |
| Optimization | Level 1 | Size (s) | Level 3 |
| Binary Size | Medium | Small | Smallest |
| Debug Experience | Good | Best | None |