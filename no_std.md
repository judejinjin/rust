`no_std` in Rust is a way to write code without the standard library (`std`). Instead, you only get access to the core library (`core`), which contains the most fundamental language primitives.

**Why use `no_std`?**

You'd use it when targeting environments where the full standard library isn't available or practical:
- Embedded systems (microcontrollers)
- Operating system kernels
- Bootloaders
- WebAssembly modules (sometimes)
- Any bare-metal environment without an OS

**What's the difference?**

With `std`, you get:
- Collections like `Vec`, `HashMap`, `String`
- File and network I/O
- Threading
- Dynamic memory allocation (heap)
- Operating system abstractions

With `no_std` (only `core`), you get:
- Basic types like integers, floats, bools
- Option, Result
- Iterators and traits
- References and slices
- No heap allocation by default
- No OS-dependent features

**How to use it:**

```rust
#![no_std]

// Now you can only use core library features
use core::fmt::Write;

fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

You can also use `alloc` (a middle ground) if you want heap allocations like `Vec` and `String` without the full standard library, but you need to provide your own allocator.

It's a powerful feature for systems programming where you need fine-grained control over your environment and dependencies.