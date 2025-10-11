# Send and Sync in Rust

**Send** and **Sync** are marker traits that are fundamental to Rust's thread safety guarantees:

## Send
A type is `Send` if it's safe to **transfer ownership** across thread boundaries. In other words, you can move a `Send` type from one thread to another.

**Examples:**
- Most types are `Send` by default: `String`, `Vec<T>`, primitive types, etc.
- `Rc<T>` is **not** `Send` because it uses non-atomic reference counting that could cause data races if shared between threads

## Sync
A type is `Sync` if it's safe to **share references** across threads. More precisely, `T` is `Sync` if `&T` is `Send` - meaning multiple threads can safely have immutable references to the same data.

**Examples:**
- Most immutable types are `Sync`: primitive types, immutable structs
- `Arc<T>` is `Sync` (uses atomic reference counting)
- `Cell<T>` and `RefCell<T>` are **not** `Sync` because they allow interior mutability without synchronization

## Key Relationships
- If `T: Sync`, then `&T: Send`
- `&mut T` is `Send` if `T: Send`
- Most types that are `Send` are also `Sync`, but not always (e.g., `Cell<T>`)

## Auto-implementation
These traits are **automatically implemented** by the compiler for types where it's safe. You rarely implement them manually - if your struct contains only `Send` types, it's automatically `Send`.

The compiler uses these traits to prevent data races at compile time, making Rust's fearless concurrency possible!

Here's a table summarizing common Rust types and their `Send`/`Sync` properties:

| Type | Send | Sync | Notes |
|------|------|------|-------|
| `i32`, `u64`, `f64`, etc. | ✅ | ✅ | All primitive types are both |
| `bool`, `char` | ✅ | ✅ | Primitives |
| `String` | ✅ | ✅ | Owned string data |
| `&str` | ✅ | ✅ | String slice |
| `Vec<T>` | ✅* | ✅* | If `T: Send` / `T: Sync` |
| `Box<T>` | ✅* | ✅* | If `T: Send` / `T: Sync` |
| `[T; N]` (arrays) | ✅* | ✅* | If `T: Send` / `T: Sync` |
| `Option<T>`, `Result<T, E>` | ✅* | ✅* | If inner types are |
| `Rc<T>` | ❌ | ❌ | Non-atomic reference counting |
| `Arc<T>` | ✅* | ✅* | Atomic reference counting, if `T: Send + Sync` |
| `Cell<T>` | ✅* | ❌ | Interior mutability without locks |
| `RefCell<T>` | ✅* | ❌ | Runtime-checked interior mutability |
| `Mutex<T>` | ✅* | ✅* | If `T: Send` |
| `RwLock<T>` | ✅* | ✅* | If `T: Send + Sync` |
| `MutexGuard<T>` | ❌ | ✅* | Lock guard (not Send!) |
| `&T` | ✅* | - | If `T: Sync` |
| `&mut T` | ✅* | - | If `T: Send` |
| Raw pointers (`*const T`, `*mut T`) | ❌ | ❌ | Unsafe, no guarantees |
| Function pointers | ✅ | ✅ | `fn()` types |

**Key:**
- ✅ = Implemented
- ❌ = Not implemented
- ✅* = Conditionally implemented (depends on generic parameters)

**Important Notes:**
- `MutexGuard` is **not** `Send` to prevent unlocking on a different thread than it was locked
- `Arc<T>` requires `T: Send + Sync` to be `Send` itself
- Most container types inherit the `Send`/`Sync` properties of their contents

Not exactly! They're **different kinds** of thread safety, not levels of it. Neither is "more" thread-safe than the other - they address different concerns:

## Send = Safe to Move
`Send` means you can **transfer ownership** to another thread. The original thread loses access, so there's no shared access problem.

```rust
// Send: Move the data to another thread
let data = String::from("hello");
thread::spawn(move || {
    println!("{}", data); // data is now owned by this thread
});
// Original thread can't use `data` anymore
```

## Sync = Safe to Share
`Sync` means multiple threads can **simultaneously hold references** to the same data. This is actually the harder constraint!

```rust
// Sync: Multiple threads can reference the same data
let data = Arc::new(5);
let data_clone = data.clone();
thread::spawn(move || {
    println!("{}", data_clone); // Both threads reference the same data
});
println!("{}", data);
```

## The Relationship

**`Sync` is typically the stricter requirement** because:
- `Send` only needs safety when moving (no concurrent access)
- `Sync` requires safety with **concurrent access** from multiple threads

**Example:** `Cell<i32>`
- ✅ `Send` - safe to move to another thread (only one thread has it)
- ❌ `Sync` - NOT safe to share between threads (allows mutation without synchronization)

So `Sync` often requires more guarantees (like atomic operations or locks), making it the stricter constraint in practice!
