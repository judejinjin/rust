#![allow(dead_code)]
use std::fs::File;
use std::io::{Read, Write};
use std::collections::HashMap;

mod expression;
use expression::*;
mod logger;
use logger::*;
mod min;
use min::*;
mod counter;
use counter::*;
use std::cmp::Ordering;
mod rot13;
use rot13::*;

fn main() {
    // generic traits
    let from_int = Bar::from(123);
    let from_bool = Bar::from(true);
    dbg!(from_int);
    dbg!(from_bool);

    // Irrefutable patterns
    let tuple = (1, 2, 3);
    let a = tuple.0;
    let b = tuple.1;
    let c = tuple.2;

    // This does the same thing as above.
    let (a, b, c) = tuple;

    // Ignore the first element, only bind the second and third.
    let (_, b, c) = tuple;

    // Ignore everything but the last element.
    let (.., c) = tuple;
    dbg!(a);
    dbg!(b);
    dbg!(c);

    let array: [u8; 5] = [1, 2, 3, 4, 5];
    let [first, .., last] = array;
    dbg!(first);
    dbg!(last);

    //match - refutable patterns
    let input = 'x';
    match input {
        'q' => println!("Quitting"),
        'a' | 's' | 'w' | 'd' => println!("Moving around"),
        '0'..='9' => println!("Number input"),
        key if key.is_lowercase() => println!("Lowercase: {key}"),
        _ => println!("Something else"),
    }

    let opt = Some(123);
    match opt {
        outer @ Some(inner) => {
            println!("outer: {outer:?}, inner: {inner}");
        }
        None => {}
    }

    // incorrect
    let input = 'a';
    match input {
        key if key.is_uppercase() => println!("Uppercase"),
        key => {
            if input == 'q' {
                println!("Quitting")
            }
        }
        _ => println!("Bug: this is never printed"),
    }

    // correct
    let input = 'a';
    match input {
        key if key.is_uppercase() => println!("Uppercase"),
        key if key == 'q' => println!("Quitting"),
        _ => println!("{input}"),
    }

    // incorrect
    let expected = 5;
    match 123 {
        expected => println!("Expected value is 5, actual is {expected}"),
        _ => println!("Value was something else"),
    }

    // deconstruct struct
    struct Foo {
        x: (u32, u32),
        y: u32,
    }

    let foo = Foo { x: (1, 2), y: 3 };
    //#[rustfmt::skip]
    match foo {
        Foo { y: 3, x: i } => println!("y = 3, x = {i:?}"),
        Foo { x: (1, b), y } => println!("x.0 = 1, b = {b}, y = {y}"),
        Foo { y, .. } => println!("y = {y}, other fields were ignored"),
    }

    match foo {
        Foo { y: j, x: i } => println!("y = 3, x = {i:?}"),
        Foo { x: (1, b), y } => println!("x.0 = 1, b = {b}, y = {y}"),
        Foo { y, .. } => println!("y = {y}, other fields were ignored"),
    }

    let mut foo = Foo { x: (2, 2), y: 3 };
    //#[rustfmt::skip]
    match &mut foo {
        Foo { y: 2, x: i } => println!("y = 2, x = {i:?}"),
        Foo { x: (1, b), y } => println!("x.0 = 1, b = {b}, y = {y}"),
        Foo { y, .. } => {
            println!("y = {y}, other fields were ignored");
            *y = 4;
            dbg!(y);
        }
    }

    // Deconstruct enum
    // enum Result {
    //     Ok(i32),
    //     Err(String),
    // }

    fn divide_in_two(n: i32) -> Result<i32, String> {
        if n % 2 == 0 {
            Result::Ok(n / 2)
        } else {
            Result::Err(format!("cannot divide {n} into two equal parts"))
        }
    }

    let n = 100;
    match divide_in_two(n) {
        Result::Ok(half) => println!("{n} divided in two is {half}"),
        Result::Err(msg) => println!("sorry, an error happened: {msg}"),
    }

    let n = 99;
    match divide_in_two(n) {
        Result::Ok(half) => println!("{n} divided in two is {half}"),
        Result::Err(msg) => println!("sorry, an error happened: {msg}"),
    }

    // if let expression  works like match but doesn't need to cover all cases
    use std::time::Duration;

    fn sleep_for(secs: f32) {
        let result = Duration::try_from_secs_f32(secs);

        if let Ok(duration) = result {
            std::thread::sleep(duration);
            println!("slept for {duration:?}");
        } else {
            println!("Invalid duration");
        }
    }

    sleep_for(-10.0);
    sleep_for(0.8);

    // while let
    let mut name = String::from("Comprehensive Rust 🦀");
    while let Some(c) = name.pop() {
        dbg!(c);
    }

    // let else
    println!("result: {:?}", hex_or_die_trying(Some(String::from("foo"))));

    //exercise: expression evaluation
    let term1 = Expression::Op {
        op: Operation::Mul,
        left: Box::new(Expression::Value(10)),
        right: Box::new(Expression::Value(9)),
    };
    let term2 = Expression::Op {
        op: Operation::Mul,
        left: Box::new(Expression::Op {
            op: Operation::Sub,
            left: Box::new(Expression::Value(3)),
            right: Box::new(Expression::Value(4)),
        }),
        right: Box::new(Expression::Value(5)),
    };

    let result = eval(Expression::Op {
        op: Operation::Add,
        left: Box::new(term1),
        right: Box::new(term2),
    });
    println!("result: {result}");

    // impl 
    let mut race = CarRace::new("Monaco Grand Prix");
    race.add_lap(70);
    CarRace::add_lap(&mut race, 68);  // alternative
    //race.add_lap(68);
    race.print_laps();
    race.add_lap(71);
    CarRace::print_laps(&race);  //alternative
    //race.print_laps();
    race.finish();
    // race.finish();    // can't call finish() again!

    // traits
    let fido = Dog { name: String::from("Fido"), age: 5 };
    dbg!(fido.talk());
    fido.greet();

    // supertraits
    let puppy = Dog { name: String::from("Rex"), age: 1 };
    println!("{} has {} legs", puppy.name(), puppy.leg_count());

    // associated types
    println!("{:?}", Meters(10).multiply(&Meters(20)));

    // deriving from built-in traits
    #[derive(Debug, Clone, Default)]
    struct Player {
        name: String,
        strength: u8,
        hit_points: u8,
    }

    let p1 = Player::default(); // Default trait adds `default` constructor.
    let mut p2 = p1.clone(); // Clone trait adds `clone` method.
    p2.name = String::from("EldurScrollz");
    // Debug trait adds support for printing with `{:?}`.
    println!("{p1:?} vs. {p2:?}");

    // exercise: logger trait
    let logger = VerbosityFilter { max_verbosity: 3, inner: StderrLogger };
    logger.log(5, "FYI");
    logger.log(2, "Uhoh");

    // generic function
    println!("picked a number: {:?}", pick(true, 222, 333));
    println!("picked a string: {:?}", pick(false, 'L', 'R'));
    // println!("picked a player: {:?}", pick(false, p1, p2));

    // traint bounds
    // fn duplicate<T>(a: T) -> (T, T)     // alternative syntax using where
    // where
    //     T: Clone,
    fn duplicate<T: Clone>(a: T) -> (T, T) {
        (a.clone(), a.clone())
    }

    struct NotCloneable;
    let foo = String::from("foo");
    let pair = duplicate(foo);
    println!("{pair:?}");

    // generic traits
    let from_int = Bar::from(123);
    let from_bool = Bar::from(true);
    dbg!(from_int);
    dbg!(from_bool);

    //impl trait
    let many = add_42_millions(42_i8);
    dbg!(many);
    let many_more = add_42_millions(10_000_000);
    dbg!(many_more);
    let debuggable = pair_of(27);
    dbg!(debuggable);

    // generic vs dynamic
    let cat = Cat { name: String::from("Whiskers"), lives: 9 };
    let dog = Dog { name: String::from("Fido"), age: 5 };

    generic(&cat);
    generic(&dog);

    dynamic(&cat);
    dynamic(&dog);

    // Generic min exercise
    assert_eq!(min(0, 10), 0);
    assert_eq!(min(500, 123), 123);
    assert_eq!(min('a', 'z'), 'a');
    assert_eq!(min('7', '1'), '1');
    assert_eq!(min("hello", "goodbye"), "goodbye");
    assert_eq!(min("bat", "armadillo"), "armadillo");

    // closures
    // Argument and return type can be inferred for lightweight syntax:
    let double_it = |n| n * 2;
    dbg!(double_it(50));

    // Or we can specify types and bracket the body to be fully explicit:
    let add_1f32 = |x: f32| -> f32 { x + 1.0 };
    dbg!(add_1f32(50.));

    fn dummy(val: i32) -> String {
        format!("Value was {val}")
    }
    let fn_ptr: fn(i32) -> String = dummy;
    dbg!(fn_ptr(5));

    // Closures that don't capture anything can also
    // coerce to regular fn pointers.
    let fn_closure: fn(i32) -> String = |val| format!("Closure val was {val}");
    dbg!(fn_closure(7));

    // A closure can capture variables from the environment where it was defined.
    // By default, closures will capture each variable from an outer scope by
    // the least demanding form of access they can (by shared reference if possible,
    // then exclusive reference, then by move). The move keyword forces capture by value.
    let mut max_value = 5;
    let clamp = |v| {
        if v > max_value { max_value } else { v }
    };
    dbg!(clamp(1));
    dbg!(clamp(7));

    // move is capture by value, copying max_value into the closure, passing by value
    let floor = move |v| {
        if v < max_value { max_value } else { v }
    };
    max_value = 3;  // won't afect floor
    dbg!(floor(1));
    dbg!(floor(7));
    
    // closure traits
    fn call_with_3<F>(f: F) -> i32
    where
        F: Fn(i32) -> i32,    // Fn trait takes immutable receiver
    {
        f(3)
    }
    let add_2 = |x| x + 2;
    dbg!(call_with_3(add_2));

    // FnMut takes &mut receiver
    fn do_twice<F>(mut func: F)
        where F: FnMut()
    {
        func();
        func();
    }   

    let mut x: usize = 1;
    let add_two_to_x = || x += 2;
    do_twice(add_two_to_x);
    assert_eq!(x, 5);

    // FnOnce takes ownership
    fn consume_with_relish<F>(func: F)
        where F: FnOnce() -> String
    {
        // `func` consumes its captured variables, so it cannot be run more
        // than once.
        println!("Consumed: {}", func());

        println!("Delicious!");

        // Attempting to invoke `func()` again will throw a `use of moved
        // value` error for `func`.
    }

    let x = String::from("x");
    let consume_and_return_x = move || x;
    consume_with_relish(consume_and_return_x);

    // Closure that captures a variable by reference
    let suffix = "-itis";
    let add_suffix = |x| format!("{x}{suffix}");       // this Fn since it is not mutable
    apply_and_log(&add_suffix, "add_suffix", "senior");
    apply_and_log(&add_suffix, "add_suffix", "appendix");

    let mut v = Vec::new();
    let mut accumulate = |x| {                        // this is FnMut 
        v.push(x);
        v.join("/")
    };
    apply_and_log(&mut accumulate, "accumulate", "red");
    apply_and_log(&mut accumulate, "accumulate", "green");
    apply_and_log(&mut accumulate, "accumulate", "blue");

    let take_and_reverse = |prefix| {                  // FnMut because iter() is borrowing
        let mut acc = String::from(prefix);
        acc.push_str(&v.iter().rev().copied().collect::<Vec<_>>().join("/"));
        acc
    };
    apply_and_log(take_and_reverse, "take_and_reverse", "reversed: ");

    let take_and_reverse = |prefix| {                  // FnOnce because into_iter() takes ownership
        let mut acc = String::from(prefix);
        acc.push_str(&v.into_iter().rev().collect::<Vec<_>>().join("/"));
        acc
    };
    apply_and_log(take_and_reverse, "take_and_reverse", "reversed: ");

    let logger = Filter::new(StderrLogger, |_verbosity, msg| msg.contains("yikes"));
    logger.log(5, "FYI");
    logger.log(1, "yikes, something went wrong");
    logger.log(2, "uhoh");

    // Option 
    // unwrap and expect may panic, so don't use in production code!!
    let some_value = Some(10);
    let value = some_value.unwrap(); 
    let value = some_value.expect("unexpected value!"); // Extracts 10 or panics with message

    // Option preferred 
    assert_eq!(Some("car").unwrap_or("bike"), "car");
    assert_eq!(None.unwrap_or("bike"), "bike");

    let k = 10;
    assert_eq!(Some(4).unwrap_or_else(|| 2 * k), 4);
    assert_eq!(None.unwrap_or_else(|| 2 * k), 20);

    let x: Option<u32> = None;
    let y: Option<u32> = Some(12);

    assert_eq!(x.unwrap_or_default(), 0);
    assert_eq!(y.unwrap_or_default(), 12);

    // don't do this
    // let x = Some("air");
    // assert_eq!(unsafe { x.unwrap_unchecked() }, "air");

    // let x: Option<&str> = None;
    // assert_eq!(unsafe { x.unwrap_unchecked() }, "air"); // Undefined behavior!

    let mut s = Some(String::from("Hello"));
    let o: Option<&mut String> = Option::from(&mut s);

    match o {
        Some(t) => *t = String::from("Hello, Rustaceans!"),
        None => (),
    }

    let x: Option<u32> = Some(2);
    assert_eq!(x.is_some(), true);

    let x: Option<u32> = None;
    assert_eq!(x.is_none(), true);

    let x = 12;
    let opt_x = Some(&x);
    assert_eq!(opt_x, Some(&12));
    let cloned = opt_x.cloned();
    assert_eq!(cloned, Some(12));
    let copied = opt_x.copied();
    assert_eq!(copied, Some(12));

    let maybe_some_string = Some(String::from("Hello, World!"));
    // `Option::map` takes self *by value*, consuming `maybe_some_string`
    let maybe_some_len = maybe_some_string.map(|s| s.len());
    assert_eq!(maybe_some_len, Some(13));

    let x: Option<&str> = None;
    assert_eq!(x.map(|s| s.len()), None);

    let x = Some(2);
    let y: Option<u32> = None;
    assert_eq!(x.xor(y), Some(2));

    let x = Some("foo");
    assert_eq!(x.ok_or(0), Ok("foo"));

    let x: Option<&str> = None;
    assert_eq!(x.ok_or(0), Err(0));

    //Result
    let x: Result<u32, &str> = Ok(2);
    let y: Result<&str, &str> = Err("late error");
    assert_eq!(x.and(y), Err("late error"));

    let x: u8 = "1"
    .parse::<u8>()
    .inspect(|x| println!("original: {x}"))
    .map_or(0, |x| x.pow(3));
    assert_eq!(x, 1);

    let file: Result<File, std::io::Error> = File::open("diary.txt");
    match file {
        Ok(mut file) => {
            let mut contents = String::new();
            if let Ok(bytes) = file.read_to_string(&mut contents) {
                println!("Dear diary: {contents} ({bytes} bytes)");
            } else {
                println!("Could not read file content");
            }
        }
        Err(err) => {
            println!("The diary could not be opened: {err}");
        }
    }

    // str   - a fat pointer ptr and len; a 'slice'
    let hello_world = "Hello, World!";
    let hello_world: &'static str = "Hello, world!";

    // String  - struct String { vec: Vec<u8> }
    let hello = String::from("Hello, world!");
    let mut hello = String::from("Hello, ");
    hello.push('w');
    hello.push_str("orld!");

    use std::slice;
    use std::str;

    let story = "Once upon a time...";

    let ptr = story.as_ptr();
    let len = story.len();

    // story has nineteen bytes
    assert_eq!(19, len);

    // We can re-build a str out of ptr and len. This is all unsafe because
    // we are responsible for making sure the two components are valid:
    let s = unsafe {
        // First, we build a &[u8]...
        let slice = slice::from_raw_parts(ptr, len);

        // ... and then convert that slice into a string slice
        str::from_utf8(slice)
    };

    assert_eq!(s, Ok(story));

    fn get_config() -> &'static str {
        // This is a contrived example. In a real app,
        // the string might come from a file or network.
        let config_string = String::from("configuration_setting=value");
        
        // We can't return a reference to a temporary variable directly.
        // The following would be a compiler error:
        // &config_string
        
        // We use leak() to make the String's data static.
        config_string.leak()
    }

    let config = get_config();
    println!("The static config value is: {}", config);

    // Vec
    let mut v1 = Vec::new();
    v1.push(42);
    println!("v1: len = {}, capacity = {}", v1.len(), v1.capacity());

    let mut v2 = Vec::with_capacity(v1.len() + 1);
    v2.extend(v1.iter());
    v2.push(9999);
    println!("v2: len = {}, capacity = {}", v2.len(), v2.capacity());

    // Canonical macro to initialize a vector with elements.
    let mut v3 = vec![0, 0, 1, 2, 3, 4];

    // Retain only the even elements.
    v3.retain(|x| x % 2 == 0);
    println!("{v3:?}");

    // Remove consecutive duplicates.
    v3.dedup();
    println!("{v3:?}");

    // HashMap
    let mut page_counts = HashMap::new();
    page_counts.insert("Adventures of Huckleberry Finn", 207);
    page_counts.insert("Grimms' Fairy Tales", 751);
    page_counts.insert("Pride and Prejudice", 303);

    if !page_counts.contains_key("Les Misérables") {
        println!(
            "We know about {} books, but not Les Misérables.",
            page_counts.len()
        );
    }

    for book in ["Pride and Prejudice", "Alice's Adventure in Wonderland"] {
        match page_counts.get(book) {
            Some(count) => println!("{book}: {count} pages"),
            None => println!("{book} is unknown."),
        }
    }

    // Use the .entry() method to insert a value if nothing is found.
    for book in ["Pride and Prejudice", "Alice's Adventure in Wonderland"] {
        let page_count: &mut i32 = page_counts.entry(book).or_insert(0);
        *page_count += 1;
    }

    dbg!(page_counts);

    let page_counts = HashMap::from([
        ("Harry Potter and the Sorcerer's Stone".to_string(), 336),
        ("The Hunger Games".to_string(), 374),
    ]);
    dbg!(page_counts);
    
    // counter exercise
    let mut ctr = Counter::new();
    ctr.count(13);
    ctr.count(14);
    ctr.count(16);
    ctr.count(14);
    ctr.count(14);
    ctr.count(11);

    for i in 10..20 {
        println!("saw {} values equal to {}", ctr.times_seen(i), i);
    }

    let mut strctr = Counter::new();
    strctr.count("apple");
    strctr.count("orange");
    strctr.count("apple");
    println!("got {} apples", strctr.times_seen("apple"));

    let key1 = Key { id: 1, metadata: Some(String::from("foo")) };
    let key2 = Key { id: 1, metadata: None };
    assert_eq!(key1 == key2, true);

    let cite1 = Citation { author: String::from("Alice"), year: 2020 };
    let cite2 = Citation { author: String::from("Alice"), year: 2021 };
    let cite3 = Citation { author: String::from("Bob"), year: 2019 };
    assert!(cite1 < cite2);
    assert!(cite2 < cite3);
    assert!(cite1 < cite3);

    let key1 = TotalKey { id: 1, metadata: None };
    let key2 = TotalKey { id: 1, metadata: Some("a".to_string()) };
    let key3 = TotalKey { id: 1, metadata: Some("b".to_string()) };
    let key4 = TotalKey { id: 2, metadata: None };

    // Ordering: key1 < key2 < key3 < key4
    assert!(key1 < key2);
    assert!(key2 < key3);
    assert!(key3 < key4);

    let p1 = Point { x: 10, y: 20 };
    let p2 = Point { x: 100, y: 200 };
    let p3: Point = &p1 + p2;    // mised reference usage
    // println!("{p1:?} + {p2:?} = {:?}", p3);
    dbg!(p3);
    dbg!(p1);  // p1 is still usable since Add takes self by value, not by reference
    // dbg!(p2);  // p2 is still usable since Add takes self by value, not by reference

    // Note: p1 and p2 are now moved! We need new instances for reference examples
    let p3 = Point { x: 5, y: 15 };
    let p4 = Point { x: 25, y: 35 };
    
    // Using reference implementation (doesn't consume)
    println!("Reference addition: {p3:?} + {p4:?} = {:?}", &p3 + &p4);
    println!("Can still use p3: {:?}", p3); // p3 is still available!
    
    // Mixed reference usage
    println!("Mixed: {:?}", p3 + &p4);
    
    // Adding different types
    let p5 = Point { x: 1, y: 2 };
    println!("Point + tuple: {:?}", p5 + (3, 4));
    
    let p6 = Point { x: 10, y: 20 };
    println!("Point + scalar: {:?}", p6 + 5);
    
    // Not trait example
    let flags = BitFlags(0b10101010);
    println!("Original flags: {:?} (binary: {:08b})", flags, flags.0);
    println!("Flipped flags:  {:?} (binary: {:08b})", !flags, (!flags).0);
    
    // Integer not example
    let x = 5i32;
    println!("!{} = {} (flips bits, equivalent to {} - 1)", x, !x, -1);
    println!("In binary: !{:08b} = {:08b}", x as u32, (!x) as u32);
 
    // Example 1: Using From and Into with Person
    let person1 = Person::from("Alice");
    let person2: Person = "Bob".into(); // Into is automatically available!
    
    println!("Person 1: {:?}", person1);
    println!("Person 2: {:?}", person2);
    
    // Example 2: Point conversions
    let point1 = Point::from((10, 20));
    let point2: Point = [30, 40].into();
    
    println!("Point 1: {:?}", point1);
    println!("Point 2: {:?}", point2);
    
    // Example 3: Using Into in function parameters
    fn print_person<T>(name: T) 
    where 
        T: Into<Person>,
    {
        let person = name.into();
        println!("Generated person: {:?}", person);
    }
    
    print_person("Charlie"); // Works because &str can be converted Into Person
    
    // Example 4: Error conversion with ?
    fn parse_and_double(s: &str) -> Result<i32, MyError> {
        let num: i32 = s.parse()?; // ParseIntError automatically converts to MyError
        Ok(num * 2)
    }
    
    match parse_and_double("42") {
        Ok(result) => println!("Result: {}", result),
        Err(e) => println!("Error: {:?}", e),
    }
    
    match parse_and_double("not_a_number") {
        Ok(result) => println!("Result: {}", result),
        Err(e) => println!("Error: {:?}", e),
    }
    
    // Example 5: Built-in conversions
    let string_from_str: String = "Hello".into();
    let vec_from_array: Vec<i32> = [1, 2, 3, 4, 5].into();
    
    println!("String: {}", string_from_str);
    println!("Vec: {:?}", vec_from_array);

    let positive: Result<PositiveNumber, _> = 42i32.try_into();
    assert!(positive.is_ok());
    
    let negative: Result<PositiveNumber, _> = (-5i32).try_into();
    assert!(negative.is_err());

    // Explicit casting with compatible types
    let value: i64 = 1000;
    println!("as u16: {}", value as u16);
    println!("as i16: {}", value as i16);
    println!("as u8: {}", value as u8);

    // Read and Write traits
    // slice and vec already implement Read and Write
    let data = b"Hello, world!";
    let mut reader: &[u8] = &data[..];
    let mut buffer = [0; 5];
    reader.read_exact(&mut buffer);
    println!("Read bytes: {:?}", &buffer);

    let mut writer: Vec<u8> = Vec::new();
    writer.write_all(b"Hello");
    writer.write_all(b", ");
    writer.write_all(b"world!");
    println!("Written data: {:?}", String::from_utf8(writer));

    let default_struct = Derived::default();
    dbg!(default_struct);

    let almost_default_struct =
        Derived { y: "Y is set!".into(), ..Derived::default() };
    dbg!(almost_default_struct);

    let nothing: Option<Derived> = None;
    dbg!(nothing.unwrap_or_default());

    // ROT13 exercise
    let mut rot =
        RotDecoder { input: "Gb trg gb gur bgure fvqr!".as_bytes(), rot: 13 };
    let mut result = String::new();
    rot.read_to_string(&mut result).unwrap();
    assert_eq!(&result, "To get to the other side!");
}

#[derive(Debug, Default)]
struct Derived {
    x: u32,
    y: String,
    z: Implemented,
}

#[derive(Debug)]
struct Implemented(String);

impl Default for Implemented {
    fn default() -> Self {
        Self("John Smith".into())
    }
}

#[derive(Debug)]
struct PositiveNumber(u32);

impl TryFrom<i32> for PositiveNumber {
    type Error = &'static str;
    
    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if value < 0 {
            Err("Number must be positive")
        } else {
            Ok(PositiveNumber(value as u32))
        }
    }
}

#[derive(Debug)]
struct Person {
    name: String,
}

// Implement From<&str> for Person
impl From<&str> for Person {
    fn from(name: &str) -> Self {
        Person {
            name: name.to_string(),
        }
    }
}

// Example 2: From implementation for a custom error type
#[derive(Debug)]
enum MyError {
    Io(std::io::Error),
    Parse(std::num::ParseIntError),
}

impl From<std::io::Error> for MyError {
    fn from(error: std::io::Error) -> Self {
        MyError::Io(error)
    }
}

impl From<std::num::ParseIntError> for MyError {
    fn from(error: std::num::ParseIntError) -> Self {
        MyError::Parse(error)
    }
}

// Convert from tuple to Point
impl From<(i32, i32)> for Point {
    fn from(coords: (i32, i32)) -> Self {
        Point {
            x: coords.0,
            y: coords.1,
        }
    }
}

// Convert from array to Point
impl From<[i32; 2]> for Point {
    fn from(coords: [i32; 2]) -> Self {
        Point {
            x: coords[0],
            y: coords[1],
        }
    }
}


// non-Copy type for operator overloading example
#[derive(Debug, Clone)]
struct Point {
    x: i32,
    y: i32,
}

// Original implementation - consumes self
impl std::ops::Add for Point {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self { x: self.x + other.x, y: self.y + other.y }
    }
}

// Discussion Point 1: Implementing Add for &Point
impl std::ops::Add for &Point {
    type Output = Point;
    fn add(self, other: Self) -> Point {
        Point { x: self.x + other.x, y: self.y + other.y }
    }
}

// Also useful: mixed reference implementations
impl std::ops::Add<&Point> for Point {
    type Output = Point;
    fn add(self, other: &Point) -> Point {
        Point { x: self.x + other.x, y: self.y + other.y }
    }
}

impl std::ops::Add<Point> for &Point {
    type Output = Point;
    fn add(self, other: Point) -> Point {
        Point { x: self.x + other.x, y: self.y + other.y }
    }
}

// Discussion Point 3: Adding different types
impl std::ops::Add<(i32, i32)> for Point {
    type Output = Point;
    fn add(self, other: (i32, i32)) -> Point {
        Point { x: self.x + other.0, y: self.y + other.1 }
    }
}

impl std::ops::Add<i32> for Point {
    type Output = Point;
    fn add(self, other: i32) -> Point {
        Point { x: self.x + other, y: self.y + other }
    }
}

// Discussion Point 4: Not trait example
#[derive(Debug, Copy, Clone)]
struct BitFlags(u8);

impl std::ops::Not for BitFlags {
    type Output = Self;
    fn not(self) -> Self {
        BitFlags(!self.0)
    }
}

#[derive(Eq, PartialEq)]
struct Citation {
    author: String,
    year: u32,
}
impl PartialOrd for Citation {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match self.author.partial_cmp(&other.author) {
            Some(Ordering::Equal) => self.year.partial_cmp(&other.year),
            author_ord => author_ord,
        }
    }
}

struct Key {
    id: u32,
    metadata: Option<String>,
}
impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct TotalKey {
    id: u32,
    metadata: Option<String>,
}

fn apply_and_log(
    func: impl FnOnce(&'static str) -> String,
    func_name: &'static str,
    input: &'static str,
) {
    println!("Calling {func_name}({input}): {}", func(input))
}


struct Cat {
    lives: i8,
    name: String,
}

impl Pet for Cat {
    fn talk(&self) -> String {
        String::from("Miau!")
    }
    fn name(&self) -> String {
        self.name.clone()
    }
}

impl Animal for Cat {
    fn leg_count(&self) -> u32 {
        4
    }
}

// Uses generics and static dispatch.
fn generic(pet: &impl Pet) {
    println!("Hello, who are you? {}", pet.talk());
}

// Uses type-erasure and dynamic dispatch.
fn dynamic(pet: &dyn Pet) {
    println!("Hello, who are you? {}", pet.talk());
}

// impl traits
// Syntactic sugar for:
//   fn add_42_millions<T: Into<i32>>(x: T) -> i32 {
fn add_42_millions(x: impl Into<i32>) -> i32 {
    x.into() + 42_000_000
}

fn pair_of(x: u32) -> impl std::fmt::Debug {
    (x + 1, x - 1)
}

#[derive(Debug)]
struct Bar(String);

impl From<u32> for Bar {
    fn from(from: u32) -> Bar {
        Bar(format!("Converted from integer: {from}"))
    }
}

impl From<bool> for Bar {
    fn from(from: bool) -> Bar {
        Bar(format!("Converted from bool: {from}"))
    }
}


fn pick<T>(cond: bool, left: T, right: T) -> T {
    if cond { left } else { right }
}

#[derive(Debug)]
struct Meters(i32);
#[derive(Debug)]
struct MetersSquared(i32);

trait Multiply {
    type Output;
    fn multiply(&self, other: &Self) -> Self::Output;
}

impl Multiply for Meters {
    type Output = MetersSquared;
    fn multiply(&self, other: &Self) -> Self::Output {
        MetersSquared(self.0 * other.0)
    }
}

trait Animal {
    fn leg_count(&self) -> u32;
}

trait Pet: Animal {
    /// Return a sentence from this pet.
    fn talk(&self) -> String;

    /// Print a string to the terminal greeting this pet.
    fn greet(&self) {
        println!("Oh you're a cutie! What's your name? {}", self.talk());
    }

    fn name(&self) -> String;
}

struct Dog {
    name: String,
    age: i8,
}

impl Pet for Dog {
    fn talk(&self) -> String {
        format!("Woof, my name is {}!", self.name)
    }

    fn name(&self) -> String {
        self.name.clone()
    }
}

impl Animal for Dog {
    fn leg_count(&self) -> u32 {
        4
    }
}

#[derive(Debug)]
struct CarRace {
    name: String,
    laps: Vec<i32>,
}

impl CarRace {
    // No receiver, a static method
    fn new(name: &str) -> Self {
        Self { name: String::from(name), laps: Vec::new() }
    }

    // Exclusive borrowed read-write access to self
    fn add_lap(&mut self, lap: i32) {
        self.laps.push(lap);
    }

    // Shared and read-only borrowed access to self
    fn print_laps(&self) {
        println!("Recorded {} laps for {}:", self.laps.len(), self.name);
        for (idx, lap) in self.laps.iter().enumerate() {
            println!("Lap {idx}: {lap} sec");
        }
    }

    // Exclusive ownership of self (covered later) so that finish() can't be called more than once!
    fn finish(self) {
        let total: i32 = self.laps.iter().sum();
        println!("Race {} is finished, total lap time: {}", self.name, total);
    }
}

// let else
fn hex_or_die_trying(maybe_string: Option<String>) -> Result<u32, String> {
    let Some(s) = maybe_string else {
        return Err(String::from("got None"));
    };

    let Some(first_byte_char) = s.chars().next() else {
        return Err(String::from("got empty string"));
    };

    let Some(digit) = first_byte_char.to_digit(16) else {
        return Err(String::from("not a hex digit"));
    };

    Ok(digit)
}
