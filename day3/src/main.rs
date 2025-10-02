mod package_builder;
use package_builder::*;
use std::rc::{Rc, Weak};
mod binary_tree;
use binary_tree::*;
use std::cell::RefCell;
mod health_stats;
use health_stats::*;
mod protobuf;
use protobuf::*;


fn main() {
    let a = Droppable { name: "a" };
    {
        let b = Droppable { name: "b" };
        {
            let c = Droppable { name: "c" };
            let d = Droppable { name: "d" };
            println!("Exiting innermost block");
        }
        println!("Exiting next block");
    }
    drop(a);  // this is std::mem::drop, not the Drop trait
    
    let base64 = PackageBuilder::new("base64").version("0.13").build();
    dbg!(&base64);
    let log =
        PackageBuilder::new("log").version("0.4").language(Language::Rust).build();
    dbg!(&log);
    let serde = PackageBuilder::new("serde")
        .authors(vec!["djmitche".into()])
        .version(String::from("4.0"))
        .dependency(base64.as_dependency())
        .dependency(log.as_dependency())
        .build();
    dbg!(serde);

    // afternoon
    let five = Box::new(5);
    println!("five: {}", *five);
    println!("five: {}", five);
    
    let boxed_string = Box::new(String::from("test"));
    println!("boxed_string: {}", *boxed_string);
    // deref non copy types move value out of the box!
    let moved_string = *boxed_string;
    println!("moved_string: {}", moved_string);
    // println!("boxed_string: {}", *boxed_string); // "borrow of moved value"

    let list: List<i32> =
        List::Element(1, Box::new(List::Element(2, Box::new(List::Nil))));
    println!("{list:?}");

    // strong and weak references
    // Create a strong reference
    let strong_ref = Rc::new(42);
    println!("Strong count: {}", Rc::strong_count(&strong_ref)); // 1
    
    // Create a weak reference from the strong reference
    let weak_ref: Weak<i32> = Rc::downgrade(&strong_ref);
    println!("Strong count: {}", Rc::strong_count(&strong_ref)); // Still 1
    println!("Weak count: {}", Rc::weak_count(&strong_ref)); // 1
    
    // Try to access data through weak reference
    match weak_ref.upgrade() {
        Some(strong) => println!("Value: {}", strong), // Value: 42
        None => println!("Value has been dropped"),
    }
    println!("strong ref: {}, weak ref: {:?}", strong_ref, weak_ref.upgrade().unwrap());
    // Drop the strong reference
    drop(strong_ref);
    println!("After dropping strong reference");
    // Now the weak reference can't access the data
    match weak_ref.upgrade() {
        Some(strong) => println!("Value: {}", strong),
        None => println!("Value has been dropped"), // This will print
    }

    let pets: Vec<Box<dyn Pet>> = vec![
        Box::new(Cat { lives: 9 }),
        Box::new(Dog { name: String::from("Fido"), age: 5 }),
    ];
    for pet in pets {
        println!("Hello, who are you? {}", pet.talk());
    }

    println!("{} {}", std::mem::size_of::<Dog>(), std::mem::size_of::<Cat>());
    println!("{} {}", std::mem::size_of::<&Dog>(), std::mem::size_of::<&Cat>());
    println!("{}", std::mem::size_of::<&dyn Pet>());   // fat pointer
    println!("{}", std::mem::size_of::<Box<dyn Pet>>()); // fat pointer

    // binary tree exercises
    let mut tree = BinaryTree::new();
    for i in 0..100 {
        tree.insert(i);
    }
    assert_eq!(tree.len(), 100);
    assert!(tree.has(&50));

    // re-borrowing example
    let mut a: i32 = 10;
    let b = &mut a;
    {
        // Instead of borrowing `a` directly, reborrow
        // through `b`, effectively giving us two mutable
        // references.
        let c = &mut *b;
        *c = 20;
    }
    println!("b: {b}");
    println!("a: {a}");

    let mut foo = Foo { bar: 1, baz: true };
    // Both fields can be referenced independently.
    let bar = &mut foo.bar;
    let baz = &mut foo.baz;
    
    // Calling a method borrows the entire struct,
    // invalidating the existing references.
    // foo.method();
    
    *bar -= 1;
    *baz = false;
    dbg!(foo);

    let mut vec = vec![1, 2, 3, 4, 5];
    let elem = &vec[2];  // Immutable borrow of vec
    // vec.push(7);       // Error: cannot borrow `vec` as mutable because it is also borrowed as immutable
    dbg!(elem);

    let mut vec = vec![1, 2, 3, 4, 5];
    for elem in &vec {
        // vec.push(elem * 2);  // Error: cannot borrow `vec` as mutable because it is also borrowed as immutable
    }

    // Note that `cell` is NOT declared as mutable.
    let cell = RefCell::new(5);
    {
        {
            let other1 = cell.borrow();
            let other2 = cell.borrow();
            println!("{} {}", other1, other2);
        }  // multiple immutable borrows can coexist
        // after they go out of scope, we can borrow mutably
        let mut cell_ref = cell.borrow_mut();
        println!("{cell:?}");
        println!("{}", cell_ref);

        *cell_ref = 123;
        println!("{}", cell_ref);

        // This triggers an error at runtime.
        // let other = cell.borrow();
        // println!("{}", other);

        
    }

    println!("{cell:?}");

    let mut bob = User::new(String::from("Bob"), 32, 155.2);
    assert_eq!(bob.visit_count, 0);
    let report =
        bob.visit_doctor(Measurements { height: 156.1, blood_pressure: (120, 80) });
    assert_eq!(report.patient_name, "Bob");
    assert_eq!(report.visit_count, 1);
    assert_eq!(report.blood_pressure_change, None);
    assert!((report.height_change - 0.9).abs() < 0.00001);

    let report =
        bob.visit_doctor(Measurements { height: 156.1, blood_pressure: (115, 76) });

    assert_eq!(report.visit_count, 2);
    assert_eq!(report.blood_pressure_change, Some((-5, -4)));
    assert_eq!(report.height_change, 0.0);

    let p1 = Point(10, 10);
    let p2 = Point(20, 20);
    let p3 = left_most(&p1, &p2); // What is the lifetime of p3?
    drop(p1);     // only valid because Point is a copy type
    drop(p2);
    dbg!(p3);

    let points = &[Point(1, 0), Point(1, 0), Point(-1, 0), Point(0, -1)];
    let nearest = {
        let query = Point(0, 2);
        find_nearest(points, &query)
    };
    println!("{:?}", nearest);

    let doc = String::from("The quick brown fox jumps over the lazy dog.");
    let noun = Highlight { slice: &doc[16..19], color: HighlightColor::Yellow };
    let verb = Highlight { slice: &doc[20..25], color: HighlightColor::Pink };
    // drop(doc);  // not valid because noun and verb borrow from doc
    dbg!(noun);
    dbg!(verb);

    // protobuf exercise
    let person: Person = parse_message(&[
        0x0a, 0x07, 0x6d, 0x61, 0x78, 0x77, 0x65, 0x6c, 0x6c, 0x10, 0x2a, 0x1a,
        0x16, 0x0a, 0x0e, 0x2b, 0x31, 0x32, 0x30, 0x32, 0x2d, 0x35, 0x35, 0x35,
        0x2d, 0x31, 0x32, 0x31, 0x32, 0x12, 0x04, 0x68, 0x6f, 0x6d, 0x65, 0x1a,
        0x18, 0x0a, 0x0e, 0x2b, 0x31, 0x38, 0x30, 0x30, 0x2d, 0x38, 0x36, 0x37,
        0x2d, 0x35, 0x33, 0x30, 0x38, 0x12, 0x06, 0x6d, 0x6f, 0x62, 0x69, 0x6c,
        0x65,
    ]);
    assert_eq!(
        person,
        Person {
            name: "maxwell",
            id: 42,
            phone: vec![
                PhoneNumber { number: "+1202-555-1212", type_: "home" },
                PhoneNumber { number: "+1800-867-5308", type_: "mobile" },
            ]
        }
    );
}

#[derive(Debug, Copy, Clone)]
struct Point(i32, i32);

fn left_most<'a>(p1: &'a Point, p2: &'a Point) -> &'a Point {
    if p1.0 < p2.0 { p1 } else { p2 }
}

fn cab_distance(p1: &Point, p2: &Point) -> i32 {
    (p1.0 - p2.0).abs() + (p1.1 - p2.1).abs()
}

fn find_nearest<'a>(points: &'a [Point], query: &Point) -> Option<&'a Point> {
    let mut nearest = None;
    for p in points {
        if let Some((_, nearest_dist)) = nearest {
            let dist = cab_distance(p, query);
            if dist < nearest_dist {
                nearest = Some((p, dist));
            }
        } else {
            nearest = Some((p, cab_distance(p, query)));
        };
    }
    nearest.map(|(p, _)| p)
}

#[derive(Debug)]
enum HighlightColor {
    Pink,
    Yellow,
}

#[derive(Debug)]
struct Highlight<'document> {
    slice: &'document str,
    color: HighlightColor,
}


#[derive(Debug)]
struct Foo {
    bar: i32,
    baz: bool,
}

impl Foo {
    fn method(&mut self) {
        self.bar += 1;
        self.baz = !self.baz;
    }
}

struct Dog {
    name: String,
    age: i8,
}
struct Cat {
    lives: i8,
}

trait Pet {
    fn talk(&self) -> String;
}

impl Pet for Dog {
    fn talk(&self) -> String {
        format!("Woof, my name is {}!", self.name)
    }
}

impl Pet for Cat {
    fn talk(&self) -> String {
        String::from("Miau!")
    }
}

#[derive(Debug)]
enum List<T> {
    /// A non-empty list: first element and the rest of the list.
    Element(T, Box<List<T>>),
    /// An empty list.
    Nil,
}

struct Droppable {
    name: &'static str,
}

impl Drop for Droppable {
    fn drop(&mut self) {
        println!("Dropping {}", self.name);
    }
}
