use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

pub struct Chopstick;

pub struct Philosopher {
    name: String,
    left_chopstick: Arc<Mutex<Chopstick>>,
    right_chopstick: Arc<Mutex<Chopstick>>,
    thoughts: mpsc::Sender<String>,
}

impl Philosopher {
    pub fn think(&self) {
        self.thoughts
            .send(format!("Eureka! {} has a new idea!", &self.name))
            .unwrap();
    }

    pub fn eat(&self) {
        // Pick up chopsticks...
        // Break the circular wait: acquire locks in a consistent order
        let (_first, _second) = if Arc::as_ptr(&self.left_chopstick) < Arc::as_ptr(&self.right_chopstick) {
            (self.left_chopstick.lock().unwrap(), self.right_chopstick.lock().unwrap())
        } else {
            (self.right_chopstick.lock().unwrap(), self.left_chopstick.lock().unwrap())
        };
        
        // Eat for a while
        println!("{} is eating...", &self.name);
        thread::sleep(Duration::from_millis(10));
    }
}

static PHILOSOPHERS: &[&str] =
    &["Socrates", "Hypatia", "Plato", "Aristotle", "Pythagoras"];


pub fn dining_philosophers() {
    let chopsticks: Vec<_> = (0..PHILOSOPHERS.len())
        .map(|_| Arc::new(Mutex::new(Chopstick)))
        .collect();

    let (tx, rx) = mpsc::channel();
    let philosophers: Vec<_> = PHILOSOPHERS
        .iter()
        .enumerate()
        .map(|(i, &name)| Philosopher {
            name: name.to_string(),
            left_chopstick: chopsticks[i].clone(),
            right_chopstick: chopsticks[(i + 1) % PHILOSOPHERS.len()].clone(),
            thoughts: tx.clone(),
        })
        .collect();

    let handles: Vec<_> = philosophers
        .into_iter()
        .map(|p| {
            thread::spawn(move || {
                for _ in 0..10 {
                    p.think();
                    p.eat();
                }
            })
        })
        .collect();

    drop(tx); // Close the sending side so the loop below will end.
    for thought in rx {
        println!("Philosopher thought: {}", thought);
    }

    for handle in handles {
        handle.join().unwrap();
    }
    println!("All philosophers are done eating.");
}