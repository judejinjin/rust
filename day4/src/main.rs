mod offset_difference;
use offset_difference::offset_differences;
mod luhn;
use luhn::luhn;
use std::panic;
use std::fs::File;
use std::io::Read;
use std::num::ParseIntError;
use std::io;
use std::error::Error;
use std::fs;
mod expression;
use expression::{Expression, Operation, eval, DivideByZeroError};
use std::mem::{self, MaybeUninit};
use std::ffi::c_char;
mod ffi;
use ffi::*;

fn main() {
    let slice = &[2, 4, 6, 8];
    let iter = SliceIter { slice, i: 0 };
    for elem in iter {
        dbg!(elem);
    }

    let string_slice = &["hello", "world"];
    let iter = SliceIter { slice: string_slice, i: 0 };
    for elem in iter {
        dbg!(elem);
    }

    let empty_slice: &[i32] = &[];
    let iter = SliceIter { slice: empty_slice, i: 0 };
    for elem in iter {
        dbg!(elem);
    }

    // explicitly converting a string to an array of chars is tricky
    // let s = "hello";
    // let chars: [char; 5] = s.chars()
    //     .collect::<Vec<char>>()
    //     .try_into()
    //     .unwrap();
    
    // implicitly converting a string to a vector of chars is easy, Vec<T> implements Deref<Target=[T]>
    let s = "hello";
    let chars: Vec<char> = s.chars().collect();
    let iter = SliceIter { slice: &chars, i: 0 };
    for elem in iter {
        dbg!(elem);
    }

    let result: i32 = (1..=10) // Create a range from 1 to 10
        .filter(|x| x % 2 == 0) // Keep only even numbers
        .map(|x| x * x) // Square each number
        .sum(); // Sum up all the squared numbers

    println!("The sum of squares of even numbers from 1 to 10 is: {}", result);

    let primes = vec![2, 3, 5, 7];
    let prime_squares = primes.into_iter().map(|p| p * p).collect::<Vec<_>>();
    println!("prime_squares: {prime_squares:?}");
    
    let primes = vec![2, 3, 5, 7];
    let prime_squares: Vec<_> = primes.iter().map(|p| p * p).collect();
    println!("prime_squares: {prime_squares:?}");
    for p in &primes {
        println!("prime: {p}");
    }
    for p in &primes {
        println!("prime: {p}");
    }

    let grid = Grid { x_coords: vec![3, 5, 7, 9], y_coords: vec![10, 20, 30, 40] };
    for (x, y) in grid {
        println!("point = {x}, {y}");
    }
    // for (x, y) in grid {
    //     println!("point = {x}, {y}");
    // }

    assert_eq!(offset_differences(1, vec![1, 3, 5, 7]), vec![2, 2, 2, -6]);
    assert_eq!(offset_differences(1, vec![1, 3, 5]), vec![2, 2, -4]);
    assert_eq!(offset_differences(1, vec![1, 3]), vec![2, -2]);

    assert_eq!(offset_differences(2, vec![1, 3, 5, 7]), vec![4, 4, -4, -4]);
    assert_eq!(offset_differences(3, vec![1, 3, 5, 7]), vec![6, -2, -2, -2]);
    assert_eq!(offset_differences(4, vec![1, 3, 5, 7]), vec![0, 0, 0, 0]);
    assert_eq!(offset_differences(5, vec![1, 3, 5, 7]), vec![2, 2, 2, -6]);
    assert_eq!(offset_differences(1, vec![0]), vec![0]);
    assert_eq!(offset_differences(1, vec![1]), vec![0]);
    let empty: Vec<i32> = vec![];
    assert_eq!(offset_differences(1, empty), vec![]);

    foo::do_something();
    bar::do_something();
    outer::public();
    outer::inner::public();
    // outer::private();

    assert!(luhn("4263 9826 4026 9299"));
    assert!(luhn("4539 3195 0343 6467"));
    assert!(luhn("7992 7398 713"));
    assert!(!luhn("4223 9826 4026 9299"));
    assert!(!luhn("4539 3195 0343 6476"));
    assert!(!luhn("8273 1232 7352 0569"));   

    let result = panic::catch_unwind(|| "No problem here!");
    dbg!(result);
    
    let v = vec![10, 20, 30];
    dbg!(v.get(3)); // This will return None instead of panicking

    let diary = open_diary();
    let result = match diary {
        Ok(contents) => format!("Dear diary: {contents}"),
        Err(err) => format!("The diary could not be opened: {err}"),
    };
    println!("{result:?}");
    // let file = File::open("diary.txt");
    // match file {
    //     Ok(mut file) => {
    //         let mut contents = String::new();
    //         if let Ok(bytes) = file.read_to_string(&mut contents) {
    //             println!("Dear diary: {contents} ({bytes} bytes)");
    //         } else {
    //             println!("Could not read file content");
    //         }
    //     }
    //     Err(err) => {
    //         println!("The diary could not be opened: {err}");
    //     }
    // }

    // Using ? operator for error propagation
    match read_number_from_file("number.txt") {
        Ok(number) => println!("The number is: {}", number),
        Err(e) => println!("Error reading number from file: {:?}", e),
    }

    // fs::write("count.dat", "1i3").unwrap();
    match read_count("count.dat") {
        Ok(count) => println!("Count: {count}"),
        Err(err) => println!("Error: {err}"),
    }

    let expr = Expression::Op {
        op: Operation::Div,
        left: Box::new(Expression::Value(99)),
        right: Box::new(Expression::Value(0)),
    };
    match eval(expr) {
        Ok(value) => println!("Result: {value}"),
        Err(DivideByZeroError) => println!("Error: Division by zero"),
    }

    let expr = Expression::Op {
        op: Operation::Sub,
        left: Box::new(Expression::Value(20)),
        right: Box::new(Expression::Value(10)),
    };
    assert_eq!(eval(expr), Ok(10));

    assert_eq!(
        eval(Expression::Op {
            op: Operation::Div,
            left: Box::new(Expression::Value(99)),
            right: Box::new(Expression::Value(0)),
        }),
        Err(DivideByZeroError)
    );

    // dereference raw pointers
    let x = 42;
    let r1 = &raw const x;
    let mut y = 43;
    let r2 = &raw mut y;
    unsafe {
        println!("unsafe with raw pointers:");
        println!("r1 is: {}", *r1);
        println!("r2 is: {}", *r2);
        *r2 += 1;
        println!("r2 is: {}", *r2);
        // *r1 += 1; // error: cannot assign to data in a `*const` pointer
    }
    unsafe {
        println!("getting a safe reference from a raw pointer:");
        let r1_ref = &*r1;
        println!("ref is: {}", r1_ref);
    }
    let r3 = &x;
    let r4 = &mut y;
    println!("safe with references:");
    println!("r3 is: {}", *r3);
    println!("r4 is: {}", *r4);
    *r4 += 1;
    println!("r4 is: {}", *r4);

    // working with MaybeUninit
    let arr = init_array();
    println!("{:?}", arr);  // [0, 10, 20]

    // working with packed structs
    let data = PackedData {
        flag: 1,
        value: 0x12345678,
    };
    // let ptr = &data.value;   // ❌ This is undefined behavior: creating a reference to a misaligned field

    println!("Value: {:#x}", read_packed_value(&data));

    // mutable static variable
    static mut COUNTER: u32 = 0;
    unsafe {
        COUNTER += 1;
        // println!("COUNTER: {}", COUNTER);
        // how to print out COUNTER?
        let counter_ref = &raw const COUNTER;
        println!("COUNTER: {}", *counter_ref);
    }

    #[repr(C)]
    union MyUnion {
        i: u8,
        b: bool,
    }
    let u = MyUnion { i: 1 };
    unsafe {
        println!("MyUnion.i: {}", u.i);
        // println!("MyUnion.b: {}", u.b); // undefined behavior: reading the inactive field
    }

    let mut a = 42;
    let mut b = 66;

    // SAFETY: The pointers must be valid, aligned and unique because they came
    // from references.
    unsafe {
        swap(&mut a, &mut b);
    }
    dbg!(a); // 66
    dbg!(b); // 42
    safe_swap(&mut a, &mut b);
    dbg!(a); // 42
    dbg!(b); // 66

    println!("Absolute value of -3 according to C: {}", abs(-3));

    unsafe {
        // SAFETY: We pass a pointer to a C string literal which is valid for
        // the duration of the program.
        println!("String length: {}", strlen(c"String".as_ptr()));
    }

    let key_pair = KeyPair { pk: [1, 2, 3, 4], sk: [0, 0, 42, 0] };
    log_public_key(key_pair.pk.as_ptr());

    // ffi exercise!
    let iter = DirectoryIterator::new(".").unwrap();
    println!("files: {:#?}", iter.collect::<Vec<_>>());
}

#[derive(Debug)]
#[repr(C)]
struct KeyPair {
    pk: [u16; 4], // 8 bytes
    sk: [u16; 4], // 8 bytes
}

const PK_BYTE_LEN: usize = 4;    // number of u16 elements in pk, not bytes!

fn log_public_key(pk_ptr: *const u16) {
    // SAFETY: We trust that the caller passed a valid pointer to an array of
    // PK_BYTE_LEN u16 values.
    // In a real application, you might want to add additional checks here.
    unsafe {
        let pk: &[u16] = unsafe { std::slice::from_raw_parts(pk_ptr, PK_BYTE_LEN) };
        println!("{pk:?}");
    }
}

unsafe extern "C" {
    // `abs` doesn't deal with pointers and doesn't have any safety requirements.
    safe fn abs(input: i32) -> i32;

    /// # Safety
    ///
    /// `s` must be a pointer to a NUL-terminated C string which is valid and
    /// not modified for the duration of this function call.
    unsafe fn strlen(s: *const c_char) -> usize;
}

fn safe_swap(a: &mut u8, b: &mut u8) {
    let temp = *a;
    *a = *b;
    *b = temp;
}

/// Swaps the values pointed to by the given pointers.
///
/// # Safety
///
/// The pointers must be valid, properly aligned, and not otherwise accessed for
/// the duration of the function call.
unsafe fn swap(a: *mut u8, b: *mut u8) {
    // SAFETY: Our caller promised that the pointers are valid, properly aligned
    // and have no other access.
    unsafe {
        let temp = *a;
        *a = *b;
        *b = temp;
    }
}

fn init_array() -> [i32; 3] {
    let mut arr: [MaybeUninit<i32>; 3] = [const { MaybeUninit::uninit() }; 3];
    
    // Initialize using raw pointers
    for (i, elem) in arr.iter_mut().enumerate() {
            elem.write(i as i32 * 10);
    }
    // Convert to initialized array
    unsafe { mem::transmute::<_, [i32; 3]>(arr) }
}

#[repr(packed)]
struct PackedData {
    flag: u8,
    value: u32,  // This might be misaligned
}

fn read_packed_value(data: &PackedData) -> u32 {
    // ✅ Safe: create raw pointer to potentially unaligned field
    let ptr: *const u32 = &raw const data.value;
    
    // Read using ptr::read_unaligned
    unsafe { ptr.read_unaligned() }
}

fn read_count(path: &str) -> Result<i32, Box<dyn Error>> {
    let mut count_str = String::new();
    fs::File::open(path)?.read_to_string(&mut count_str)?;
    let count: i32 = count_str.parse()?;
    Ok(count)
}

#[derive(Debug)]
enum MyError {
    Io(io::Error),
    Parse(ParseIntError),
}

// Implement From to enable automatic conversion
impl From<io::Error> for MyError {
    fn from(err: io::Error) -> MyError {
        MyError::Io(err)
    }
}

impl From<ParseIntError> for MyError {
    fn from(err: ParseIntError) -> MyError {
        MyError::Parse(err)
    }
}

// Now ? automatically converts both error types
fn read_number_from_file(path: &str) -> Result<i32, MyError> {
    let contents = std::fs::read_to_string(path)?;  // io::Error → MyError
    let number = contents.trim().parse()?;  // ParseIntError → MyError
    Ok(number)
}

fn open_diary() -> Result<String, std::io::Error> {
    let mut file = File::open("memory_leak.md")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

mod outer {
    fn private() {
        println!("outer::private");
    }

    pub fn public() {
        println!("outer::public");
    }

    pub mod inner {
        fn private() {
            println!("outer::inner::private");
        }

        pub fn public() {
            println!("outer::inner::public");
            super::private();
        }
    }
}

mod foo {
    pub fn do_something() {
        println!("In the foo module");
    }
}

mod bar {
    pub fn do_something() {
        println!("In the bar module");
    }
}

struct Grid {
    x_coords: Vec<u32>,
    y_coords: Vec<u32>,
}

impl IntoIterator for Grid {
    type Item = (u32, u32);
    type IntoIter = GridIter;
    fn into_iter(self) -> GridIter {
        GridIter { grid: self, i: 0, j: 0 }
    }
}

struct GridIter {
    grid: Grid,
    i: usize,
    j: usize,
}

impl Iterator for GridIter {
    type Item = (u32, u32);

    fn next(&mut self) -> Option<(u32, u32)> {
        if self.i >= self.grid.x_coords.len() {
            self.i = 0;
            self.j += 1;
            if self.j >= self.grid.y_coords.len() {
                return None;
            }
        }
        let res = Some((self.grid.x_coords[self.i], self.grid.y_coords[self.j]));
        self.i += 1;
        res
    }
}


struct SliceIter<'s, T> {
    slice: &'s [T],
    i: usize,
}

impl<'s, T> Iterator for SliceIter<'s, T> {
    type Item = &'s T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.i == self.slice.len() {
            None
        } else {
            let next = &self.slice[self.i];
            self.i += 1;
            Some(next)
        }
    }
}

fn first_word(text: &str) -> &str {
    match text.find(' ') {
        Some(idx) => &text[..idx],
        None => &text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty() {
        assert_eq!(first_word(""), "");
    }

    #[test]
    fn test_single_word() {
        assert_eq!(first_word("Hello"), "Hello");
    }

    #[test]
    fn test_multiple_words() {
        assert_eq!(first_word("Hello World"), "Hello");
    }
}