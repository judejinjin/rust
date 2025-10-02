In Rust, **Copy types** are types that implement the `Copy` trait, meaning they can be duplicated by simply copying their bits rather than moving ownership. Here's a comprehensive breakdown:

## All Primitive Copy Types

### Integer Types
```rust
let x: i8 = 42;     let y = x;  // x is still valid
let x: i16 = 42;    let y = x;  // x is still valid
let x: i32 = 42;    let y = x;  // x is still valid
let x: i64 = 42;    let y = x;  // x is still valid
let x: i128 = 42;   let y = x;  // x is still valid
let x: isize = 42;  let y = x;  // x is still valid

let x: u8 = 42;     let y = x;  // x is still valid
let x: u16 = 42;    let y = x;  // x is still valid
let x: u32 = 42;    let y = x;  // x is still valid
let x: u64 = 42;    let y = x;  // x is still valid
let x: u128 = 42;   let y = x;  // x is still valid
let x: usize = 42;  let y = x;  // x is still valid
```

### Floating Point Types
```rust
let x: f32 = 3.14;  let y = x;  // x is still valid
let x: f64 = 3.14;  let y = x;  // x is still valid
```

### Boolean and Character Types
```rust
let x: bool = true; let y = x;  // x is still valid
let x: char = 'A';  let y = x;  // x is still valid (Unicode scalar)
```

### Unit Type
```rust
let x: () = ();     let y = x;  // x is still valid
```

## Raw Pointers (Copy but Unsafe)
```rust
let x: *const i32 = std::ptr::null();  let y = x;  // x is still valid
let x: *mut i32 = std::ptr::null_mut(); let y = x;  // x is still valid
```

## Function Pointers
```rust
fn my_function() -> i32 { 42 }
let x: fn() -> i32 = my_function;  let y = x;  // x is still valid
```

## Important Non-Copy Types (for contrast)

### Reference Types (NOT Copy)
```rust
let data = String::from("hello");
let x: &String = &data;
// let y = x;  // This would be Copy! References themselves are Copy
// But this is different from the referenced data being Copy

let x: &str = "hello";     let y = x;  // &str is Copy (it's a reference)
let x: &[i32] = &[1,2,3];  let y = x;  // &[T] is Copy (it's a reference)
```

### Heap-Allocated Types (NOT Copy)
```rust
let x = String::from("hello");
let y = x;  // x is moved, no longer valid

let x = Vec::new();
let y = x;  // x is moved, no longer valid

let x = Box::new(42);
let y = x;  // x is moved, no longer valid
```

## Arrays and Tuples (Conditional Copy)

### Arrays - Copy if elements are Copy
```rust
let x: [i32; 5] = [1, 2, 3, 4, 5];
let y = x;  // Copy! x is still valid (i32 is Copy)

let x: [String; 2] = [String::from("a"), String::from("b")];
let y = x;  // Move! x is no longer valid (String is not Copy)
```

### Tuples - Copy if all elements are Copy
```rust
let x: (i32, bool) = (42, true);
let y = x;  // Copy! x is still valid (both i32 and bool are Copy)

let x: (i32, String) = (42, String::from("hello"));
let y = x;  // Move! x is no longer valid (String is not Copy)
```

## Demonstrating Copy vs Move

```rust
fn demonstrate_copy_vs_move() {
    // Copy types
    let a = 42i32;
    let b = a;           // Copy occurs
    println!("{} {}", a, b);  // Both a and b are valid
    
    let c = 3.14f64;
    let d = c;           // Copy occurs
    println!("{} {}", c, d);  // Both c and d are valid
    
    // Non-copy types
    let s1 = String::from("hello");
    let s2 = s1;         // Move occurs, s1 is invalidated
    // println!("{}", s1);  // ERROR: use of moved value
    println!("{}", s2);     // Only s2 is valid
    
    let v1 = vec![1, 2, 3];
    let v2 = v1;         // Move occurs, v1 is invalidated
    // println!("{:?}", v1);  // ERROR: use of moved value
    println!("{:?}", v2);     // Only v2 is valid
}
```

## Function Parameters and Copy

```rust
fn takes_copy(x: i32) {
    println!("{}", x);
}

fn takes_move(s: String) {
    println!("{}", s);
}

fn main() {
    let num = 42;
    takes_copy(num);      // Copy passed, num still valid
    println!("{}", num);  // OK
    
    let text = String::from("hello");
    takes_move(text);     // Move occurs, text invalidated
    // println!("{}", text);  // ERROR: use of moved value
}
```

## Custom Types and Copy

### Structs can be Copy if all fields are Copy
```rust
#[derive(Copy, Clone)]  // Must also implement Clone
struct Point {
    x: i32,
    y: i32,
}

let p1 = Point { x: 1, y: 2 };
let p2 = p1;  // Copy! p1 is still valid
```

### But not if any field is non-Copy
```rust
// This won't work:
struct BadPoint {
    x: i32,
    name: String,  // String is not Copy
}
// Cannot derive Copy because of String field
```

### Enums can be Copy if all variants are Copy
```rust
#[derive(Copy, Clone)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

let dir1 = Direction::Up;
let dir2 = dir1;  // Copy! dir1 is still valid
```

## Key Rules for Copy Types

1. **Must be stored entirely on the stack** (no heap allocation)
2. **Must have a fixed, known size at compile time**
3. **Cannot contain any non-Copy types**
4. **Cannot implement Drop trait** (Copy and Drop are mutually exclusive)

## Why These Rules Exist

```rust
// Copy types are safe to duplicate bit-for-bit
let x: i32 = 42;
// Copying is just: copy 4 bytes from x's location to y's location
let y = x;

// Non-copy types often have complex ownership
let s1 = String::from("hello");
// String contains a pointer to heap data
// Copying would create two pointers to same heap memory
// When both go out of scope, double-free would occur!
let s2 = s1;  // So Rust moves instead of copies
```

## Checking if a Type is Copy

```rust
fn is_copy<T: Copy>() {
    println!("Type implements Copy");
}

fn main() {
    is_copy::<i32>();      // Compiles - i32 is Copy
    is_copy::<String>();   // ERROR - String is not Copy
}
```

The Copy trait is fundamental to Rust's ownership system - it determines whether assignment/passing creates a new independent value (Copy) or transfers ownership (Move).