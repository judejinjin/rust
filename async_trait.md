I'll fetch that page and explain it to you.This page explains the challenges and pitfalls of using async functions in Rust traits. Here's a breakdown:

## The Core Problem

As of Rust 1.75, you can write `async fn` directly in traits, which is great! However, there are two main limitations:

**1. Lifetime capture issues**: When you use `async fn` in a trait, it captures all lifetimes in scope, which prevents certain borrowing patterns from working. This can make some code that seems like it should work actually fail to compile.

**2. No trait object support**: You can't use async traits with `dyn Trait` (trait objects), which means you can't have collections of different types that implement the same async trait stored in a polymorphic way.

## The Workaround

The `async_trait` crate provides a macro-based solution. In the example shown:

- They define a `Sleeper` trait with an async `sleep()` method
- The `#[async_trait]` macro is applied to both the trait definition and the implementation
- This allows them to use `Vec<Box<dyn Sleeper>>` - a collection of different sleeper types

## The Trade-off

The `async_trait` macro works by using **heap allocations** under the hood. This means:
- It's easy to use and solves the trait object problem
- But it comes with a performance cost due to the extra allocations

## Why This Matters

Async trait methods are challenging because they desugar to return `impl Future<Output = ...>`, and combining this with trait objects and Rust's lifetime system creates complex technical hurdles. The page links to deeper explanations if you want to understand the underlying language design challenges.

The example demonstrates using multiple "sleeper" objects polymorphically, which wouldn't be possible with native async traits alone.


Great question! Let me explain how the `async_trait` macro works under the hood.

## What `async fn` Really Is

First, remember that when you write:

```rust
async fn sleep(&self) {
    // ... await something
}
```

This is syntactic sugar that desugars to roughly:

```rust
fn sleep(&self) -> impl Future<Output = ()> {
    // ... returns a Future
}
```

## The Problem with Trait Objects

The issue is that `impl Future` is opaque and has a different concrete type for each implementation. You can't put `impl Trait` in a trait object because `dyn Trait` needs to know the size of return types at runtime.

## How `async_trait` Solves It

The `async_trait` macro transforms your code in two key ways:

**1. It Box-ifies the Future**

Instead of returning an opaque `impl Future`, it returns a **boxed, heap-allocated Future**:

```rust
// What you write:
#[async_trait]
trait Sleeper {
    async fn sleep(&self);
}

// What the macro generates (simplified):
trait Sleeper {
    fn sleep(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>>;
}
```

**2. It wraps the async block**

In the implementation:

```rust
// What you write:
#[async_trait]
impl Sleeper for FixedSleeper {
    async fn sleep(&self) {
        tokio::sleep(Duration::from_millis(self.sleep_ms)).await;
    }
}

// What the macro generates (simplified):
impl Sleeper for FixedSleeper {
    fn sleep(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(async move {
            tokio::sleep(Duration::from_millis(self.sleep_ms)).await;
        })
    }
}
```

## Why This Works

- `Box<dyn Future<...>>` has a known size (it's a pointer), so it can be used with trait objects
- `Pin` ensures the future can't be moved in memory (required for self-referential futures)
- The `+ Send` bound ensures the future can be sent across threads (important for async runtimes)
- The `'_` lifetime ties the future to the borrowed `&self`

## The Cost

Every time you call an async trait method, you're:
1. Allocating a Box on the heap
2. Using dynamic dispatch (virtual function call)

This is slower than native async functions, but it's the trade-off for getting trait object support.
