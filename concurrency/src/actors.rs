use tokio::sync::{mpsc, oneshot};
use tokio::task::spawn;
use tokio::time::{Duration, sleep, interval};

// A work item. In this case, just sleep for the given time and respond
// with a message on the `respond_on` channel.
#[derive(Debug)]
pub struct Work {
    pub input: u32,
    pub respond_on: oneshot::Sender<u32>,
}

// A worker which listens for work on a queue and performs it.
pub async fn worker(mut work_queue: mpsc::Receiver<Work>) {
    let mut iterations = 0;
    let mut timeout_fut = Box::pin(sleep(Duration::from_millis(100)));
    loop {
        tokio::select! {
            Some(work) = work_queue.recv() => {
                sleep(Duration::from_millis(10)).await; // Pretend to work.
                work.respond_on
                    .send(work.input * 1000)
                    .expect("failed to send response");
                iterations += 1;
            },
            _ = &mut timeout_fut => { 
                println!("iterations: {}", iterations); 
                timeout_fut = Box::pin(sleep(Duration::from_millis(100)));
            }
        }
    }
}

// A requester which requests work and waits for it to complete.
pub async fn do_work(work_queue: &mpsc::Sender<Work>, input: u32) -> u32 {
    let (tx, rx) = oneshot::channel();
    work_queue
        .send(Work { input, respond_on: tx })
        .await
        .expect("failed to send on work queue");
    rx.await.expect("failed waiting for response")
}

pub async fn worker_with_timeout_task(mut work_queue: mpsc::Receiver<Work>) {
    let mut iterations = 0;
    
    // Create a channel for timeout notifications
    let (timeout_tx, mut timeout_rx) = mpsc::channel::<()>(1);
    
    // Spawn a separate task that sends timeout signals every 100ms
    spawn(async move {
        let mut interval = interval(Duration::from_millis(100));
        loop {
            interval.tick().await;
            // Try to send timeout signal, ignore if channel is full/closed
            let _ = timeout_tx.send(()).await;
        }
    });
    
    loop {
        tokio::select! {
            Some(work) = work_queue.recv() => {
                sleep(Duration::from_millis(10)).await;
                work.respond_on
                    .send(work.input * 1000)
                    .expect("failed to send response");
                iterations += 1;
            }
            Some(_) = timeout_rx.recv() => {
                println!("Timeout task approach - iterations: {}", iterations);
            }
        }
    }
}