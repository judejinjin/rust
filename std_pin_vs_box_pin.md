use tokio::sync::{mpsc, oneshot};
use tokio::task::spawn;
use tokio::time::{Duration, sleep};
use std::pin::pin;

#[derive(Debug)]
struct Work {
    input: u32,
    respond_on: oneshot::Sender<u32>,
}

// Example 1: Using std::pin::pin! - Simple case (no reassignment)
async fn worker_pin_simple(mut work_queue: mpsc::Receiver<Work>) {
    let mut iterations = 0;
    
    // Pin the future on the stack
    let mut timeout_fut = pin!(sleep(Duration::from_millis(100)));
    
    loop {
        tokio::select! {
            Some(work) = work_queue.recv() => {
                sleep(Duration::from_millis(10)).await;
                work.respond_on
                    .send(work.input * 1000)
                    .expect("failed to send response");
                iterations += 1;
            }
            _ = &mut timeout_fut => {
                println!("Simple pin - iterations: {}", iterations);
                // Problem: Can't easily reassign timeout_fut here!
                break; // Would need to break or restructure
            }
        }
    }
}

// Example 2: Using std::pin::pin! with scope restructuring
async fn worker_pin_with_scopes(mut work_queue: mpsc::Receiver<Work>) {
    let mut iterations = 0;
    
    loop {
        // Create a new pinned future for each "session"
        let mut timeout_fut = pin!(sleep(Duration::from_millis(100)));
        
        // Inner loop for this timeout period
        loop {
            tokio::select! {
                Some(work) = work_queue.recv() => {
                    sleep(Duration::from_millis(10)).await;
                    work.respond_on
                        .send(work.input * 1000)
                        .expect("failed to send response");
                    iterations += 1;
                }
                _ = &mut timeout_fut => {
                    println!("Scoped pin - iterations: {}", iterations);
                    break; // Break inner loop, outer loop creates new timeout
                }
            }
        }
    }
}

// Example 3: Using Box::pin for comparison (allows easy reassignment)
async fn worker_box_pin(mut work_queue: mpsc::Receiver<Work>) {
    let mut iterations = 0;
    let mut timeout_fut = Box::pin(sleep(Duration::from_millis(100)));
    
    loop {
        tokio::select! {
            Some(work) = work_queue.recv() => {
                sleep(Duration::from_millis(10)).await;
                work.respond_on
                    .send(work.input * 1000)
                    .expect("failed to send response");
                iterations += 1;
            }
            _ = &mut timeout_fut => {
                println!("Box pin - iterations: {}", iterations);
                // Easy reassignment with Box::pin
                timeout_fut = Box::pin(sleep(Duration::from_millis(100)));
            }
        }
    }
}

// Example 4: Understanding why reassignment is hard with stack pinning
async fn demonstrate_pin_problem() {
    // This works - initial pinning
    let mut fut1 = pin!(sleep(Duration::from_millis(100)));
    
    // This does NOT work - can't reassign a pinned value
    // fut1 = pin!(sleep(Duration::from_millis(200))); // Compile error!
    
    // The pinned value is tied to its stack location and can't be replaced
    
    // With Box::pin, the Box itself can be reassigned:
    let mut fut2 = Box::pin(sleep(Duration::from_millis(100)));
    fut2 = Box::pin(sleep(Duration::from_millis(200))); // This works!
}

async fn do_work(work_queue: &mpsc::Sender<Work>, input: u32) -> u32 {
    let (tx, rx) = oneshot::channel();
    work_queue
        .send(Work {
            input,
            respond_on: tx,
        })
        .await
        .expect("failed to send on work queue");
    rx.await.expect("failed waiting for response")
}

#[tokio::main]
async fn main() {
    println!("=== Example with std::pin::pin! (scoped) ===");
    let (tx, rx) = mpsc::channel(10);
    let worker_handle = spawn(worker_pin_with_scopes(rx));
    
    for i in 0..10 {
        let resp = do_work(&tx, i).await;
        println!("work result for iteration {i}: {resp}");
    }
    
    // Give time to see periodic reports
    sleep(Duration::from_millis(250)).await;
    worker_handle.abort();
    
    println!("\n=== Example with Box::pin (easier reassignment) ===");
    let (tx2, rx2) = mpsc::channel(10);
    let worker_handle2 = spawn(worker_box_pin(rx2));
    
    for i in 0..10 {
        let resp = do_work(&tx2, i).await;
        println!("work result for iteration {i}: {resp}");
    }
    
    sleep(Duration::from_millis(250)).await;
    worker_handle2.abort();
}