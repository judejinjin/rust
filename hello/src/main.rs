#![allow(dead_code)]

fn main() {
    println!("Hello, world!");
    let x = 10;
    let y = 20;

    takes_u32(x);
    takes_i8(y);
    let fib_x = fib(x);
    let fib_y = fib(y as u32);
    println!("fib({x}): {fib_x}");
    println!("fib({y}): {fib_y}");

    //match
    let val = 1;
    match val {
        1 => println!("one"),
        10 => println!("ten"),
        100 => println!("one hundred"),
        _ => {
            println!("something else");
        }
    }
    let size = if x < 20 { "small" } else { "large" };
    println!("number size: {}", size);

    // loops
    let mut x = 200;
    while x >= 10 {
        x = x / 2;
    }
    dbg!(x);

    for x in 1..5 {
        dbg!(x);
    }

    for elem in [2, 4, 8, 16, 32] {
        dbg!(elem);
    }

    // break
    let mut i = 0;
    loop {
        i += 1;
        // dbg!(i);
        if i > 100 {
            break;
        }
    }
    dbg!(i);

    let s = [[5, 6, 7], [8, 9, 10], [21, 15, 32]];
    let mut elements_searched = 0;
    let target_value = 10;
    'outer: for i in 0..=2 {
        for j in 0..=2 {
            elements_searched += 1;
            if s[i][j] == target_value {
                break 'outer;
            }
        }
    }
    dbg!(elements_searched);
    assert!(elements_searched == 6);
    eprintln!("{}", format!("Elements searched: {}", elements_searched));
    println!("collatz_length: {}", collatz_length(10_000));

    //tuples and arrays
    let a: [i8; 5] = [5, 4, 3, 2, 1];
    println!("a: {a:#?}");

    let primes = [2, 3, 5, 7, 11, 13, 17, 19];
    for prime in primes {
        for i in 2..prime {
            assert_ne!(prime % i, 0);
        }
    }

    let tuple = (1, 5, 3);
    println!(
        "{tuple:?}: {}",
        if check_order(tuple) { "ordered" } else { "unordered" }
    );

    let matrix = [
        [101, 102, 103], // <-- the comment makes rustfmt add a newline
        [201, 202, 203],
        [301, 302, 303],
    ];

    dbg!(matrix);
    let transposed = transpose(matrix);
    println!("{:?}", transposed);
    let x = [[0; 3]; 3];
    println!("{:?}", x);

    //reference
    let mut a = 'A';
    let mut b = 'B';

    let mut r: &mut char = &mut a;
    // let mut rr: &mut char = &mut a;      // only one mutable reference allowed
    *r = 'Y';dbg!(r);

    r = &mut b;
    *r = 'X';
    dbg!(r);
    dbg!(b);

    //slice
    let a: [i32; 6] = [10, 20, 30, 40, 50, 60];
    println!("a: {a:?}");

    let s  = &a[2..4];

    println!("s: {s:#?}");

    // &str and String
    let s1: &str = "World";
    println!("s1: {s1}");

    let mut s2: String = String::from("Hello ");
    println!("s2: {s2}");

    s2.push_str(s1);
    println!("s2: {s2}");

    let s3: &str = &s2[2..9];
    println!("s3: {s3}");

    let s4 = format!("{}", s2);
    println!("s4: {s4}");

    println!("{:?}", b"abc");
    println!("{:?}", &[97, 98, 99]);

    println!(r#"<a href="link.html">link</a>"#);
    println!("<a href=\"link.html\">link</a>");

    // borrowed value does not live long enough
    // let x_ref = {
    //     let x = 10;
    //     &x
    // };
    // dbg!(x_ref);

    //reference exercise
    println!("Magnitude of a unit vector: {}", magnitude(&[0.0, 1.0, 0.0]));

    let mut v = [1.0, 2.0, 9.0];
    println!("Magnitude of {v:?}: {}", magnitude(&v));
    normalize(&mut v);
    println!("Magnitude of {v:?} after normalization: {}", magnitude(&v));

    // struct
    let mut peter = Person {
        name: String::from("Peter"),
        age: 27,
    };
    describe(&peter);

    peter.age = 28;
    describe(&peter);

    let name = String::from("Avery");
    let age = 39;
    let avery = Person { name, age };
    describe(&avery);

    let jackie = Person { name: String::from("Jackie"), ..avery };
    describe(&jackie);

    // Tuple Struct
    struct Point(i32, i32);
    let p = Point(17, 23);
    println!("({}, {})", p.0, p.1);

    #[derive(Debug)]
    struct Unit;
    let z = Unit;
    println!("z: {z:?}");
    #[derive(Debug)]
    struct EOL;
    let y: EOL = EOL;
    println!("y: {y:?}");

    #[derive(Debug)]
    struct PoundsOfForce(f64);
    #[derive(Debug)]
    struct Newtons(f64);
    let w = Newtons(9.81);
    println!("w: {w:?}");
    let f: PoundsOfForce = PoundsOfForce(w.0 * 0.224809);
    println!("f: {f:?}");

    // enum
    #[derive(Debug)]
    enum Direction {
        Left,
        Right,
    }

    #[derive(Debug)]
    enum PlayerMove {
        Pass,                        // Simple variant
        Run(Direction),              // Tuple variant
        Teleport { x: u32, y: u32 }, // Struct variant
    }

    let dir = Direction::Left;
    let player_move: PlayerMove = PlayerMove::Run(dir);
    println!("On this turn: {player_move:?}");

    #[repr(u32)]
    enum Bar {
        A, // 0
        B = 10000,
        C, // 10001
    }
    println!("A: {}", Bar::A as u32);
    println!("B: {}", Bar::B as u32);
    println!("C: {}", Bar::C as u32);

    enum NeverInstantiated {}       //0 field enum cannot be instantiated
    // let d = NeverInstantiated;
    // println!("dummy: {:?}", d);

    // type aliases, similar to typedef in c
    enum CarryableConcreteItem {
        Left,
        Right,
    }

    type Item = CarryableConcreteItem;

    // Aliases are more useful with long, complex types:
    use std::cell::RefCell;
    use std::sync::{Arc, RwLock};
    type PlayerInventory = RwLock<Vec<Arc<RefCell<Item>>>>;

    //const
    const DIGEST_SIZE: usize = 3;
    const FILL_VALUE: u8 = calculate_fill_value();

    const fn calculate_fill_value() -> u8 {
        if DIGEST_SIZE < 10 { 42 } else { 13 }
    }

    fn compute_digest(text: &str) -> [u8; DIGEST_SIZE] {
        let mut digest = [FILL_VALUE; DIGEST_SIZE];
        for (idx, &b) in text.as_bytes().iter().enumerate() {
            digest[idx % DIGEST_SIZE] = digest[idx % DIGEST_SIZE].wrapping_add(b);
        }
        digest
    }
    let digest = compute_digest("Hello");
    println!("digest: {digest:?}");

    //static
    static BANNER: &str = "Welcome to RustOS 3.14";
    println!("{BANNER}");

    // day 1 final exercise
    println!(
        "A ground floor passenger has pressed the up button: {:?}",
        lobby_call_button_pressed(0, ElevatorDirection::Up)
    );
    println!("The car has arrived on the ground floor: {:?}", car_arrived(0));
    println!("The car door opened: {:?}", car_door_opened());
    println!(
        "A passenger has pressed the 3rd floor button: {:?}",
        car_floor_button_pressed(3)
    );
    println!("The car door closed: {:?}", car_door_closed());
    println!("The car has arrived on the 3rd floor: {:?}", car_arrived(3));
    
    // code will compile but panic at run-time 
    // let mut a: [i8; 5] = [5, 4, 3, 2, 1];
    // a[get_index()] = 0;
    // println!("a: {a:?}");
}

fn get_index() -> usize {
    6
}

/// A floor is represented as an integer.
type Floor = i32;

/// A user-accessible button.
#[derive(Debug)]
enum Button {
    /// A button in the elevator lobby on the given floor.
    LobbyCall(ElevatorDirection, Floor),
    /// A floor button within the car.
    CarFloor(Floor),
}

#[derive(Debug)]
/// An event in the elevator system that the controller must react to.
enum Event {
    Arrived(Floor),
    DoorOpened,
    DoorClosed,
    ButtonPressed(Button),
}

/// A direction of travel.
#[derive(Debug)]
enum ElevatorDirection {
    Up,
    Down,
}

/// The car has arrived on the given floor.
fn car_arrived(floor: Floor) -> Event {
    return Event::Arrived(floor);
}

/// The car doors have opened.
fn car_door_opened() -> Event {
    return Event::DoorOpened;
}

/// The car doors have closed.
fn car_door_closed() -> Event {
    return Event::DoorClosed;
}

/// A directional button was pressed in an elevator lobby on the given floor.
fn lobby_call_button_pressed(floor: Floor, dir: ElevatorDirection) -> Event {
    return Event::ButtonPressed(Button::LobbyCall(dir, floor));
}

/// A floor button was pressed in the elevator car.
fn car_floor_button_pressed(floor: Floor) -> Event {
    return Event::ButtonPressed(Button::CarFloor(floor));
}


struct Person {
    name: String,
    age: u8,
}

fn describe(person: &Person) {
    println!("{} is {} years old", person.name, person.age);
}

/// Calculate the magnitude of the given vector.
fn magnitude(vector: &[f64; 3]) -> f64 {
    let mut mag_squared = 0.0;
    for coord in vector {
        mag_squared += coord * coord;
    }
    mag_squared.sqrt()
}

/// Change the magnitude of the vector to 1.0 without changing its direction.
fn normalize(vector: &mut [f64; 3]) {
    let mag = magnitude(vector);
    for item in vector {
        *item /= mag;
    }
}

fn transpose(matrix: [[i32; 3]; 3]) -> [[i32; 3]; 3] {
    let mut result = [[0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            result[j][i] = matrix[i][j];
        }
    }
    result
}

fn check_order(tuple: (i32, i32, i32)) -> bool {
    let (left, middle, right) = tuple;
    left < middle && middle < right
}


fn fib(n: u32) -> u32 {
    if n < 2 {
        return n;
    } else {
        return fib(n - 1) + fib(n - 2);
    }
}

fn collatz_length(mut n: i32) -> u32 {
    let mut len = 1;
    while n > 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        len += 1;
    }
    len
}

fn takes_u32(x: u32) {
    println!("u32: {x}");
}

fn takes_i8(y: i8) {
    println!("i8: {y}");
}
