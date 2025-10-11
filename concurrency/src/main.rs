use std::thread;
use std::time::Duration;
use rayon::prelude::*;
use std::sync::mpsc;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, AtomicBool};
use std::sync::Mutex;
mod philosophers;
use philosophers::dining_philosophers; 
mod link_checker;
use link_checker::{CrawlCommand, visit_page, check_links};
use reqwest::Url;
use reqwest::blocking::Client;
use futures::executor::block_on;
use tokio::time;
use tokio::io::{self, AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::mpsc as tokio_mpsc;
use anyhow::Result;
use futures::future;
use reqwest;
use std::collections::HashMap;
use tokio::time::{sleep};
use std::time::Instant;
mod actors;
use actors::{worker, do_work, Work, worker_with_timeout_task};
use tokio::task::spawn;
mod sleepers;
use sleepers::{Sleeper, FixedSleeper, run_all_sleepers_multiple_times};
mod line_reader;
use line_reader::{LinesReader, slow_copy};
mod tokio_philosophers;
use tokio_philosophers::{tokio_philosophers, tokio_philosophers_single_threaded};

fn main() {
    // Run all synchronous code first
    sync_main();
    
    // Then run async code
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async_main());
    
    rt.block_on(async_ping_main());

    rt.block_on(async_join_main());

    rt.block_on(select_main());

    async_sleep_main();
    //rt.block_on(async_sleep_main());

    rt.block_on(actors_main());
    rt.block_on(actors_main_with_timeout());
    rt.block_on(sleeper_main());
    
    rt.block_on(line_reader_main()).unwrap();
    
    rt.block_on(tokio_philosophers());
    rt.block_on(tokio_philosophers_single_threaded());

    let result = rt.block_on(server());
    println!("Server result: {result:?}");    
}

async fn line_reader_main() -> io::Result<()> {
    let (client, server) = tokio::io::duplex(5);
    let handle = tokio::spawn(slow_copy("hi\nthere\n".to_owned(), client));

    let mut lines = LinesReader::new(server);
    let mut interval = tokio::time::interval(Duration::from_millis(60));
    loop {
        tokio::select! {
            _ = interval.tick() => println!("tick!"),
            line = lines.next() => if let Some(l) = line? {
                print!("{}", l)
            } else {
                break
            },
        }
    }
    handle.await.unwrap()?;
    Ok(())
}

async fn sleeper_main() {
    let sleepers: Vec<Box<dyn Sleeper>> = vec![
        Box::new(FixedSleeper { sleep_ms: 50 }),
        Box::new(FixedSleeper { sleep_ms: 100 }),
    ];
    run_all_sleepers_multiple_times(sleepers, 5).await;
}

async fn actors_main() {
    let (tx, rx) = tokio_mpsc::channel(10);
    let worker = spawn(worker(rx));
    for i in 0..100 {
        let resp = do_work(&tx, i).await;
        println!("work result for iteration {i}: {resp}");
    }
    sleep(Duration::from_millis(1000)).await;
    worker.abort();
}

async fn actors_main_with_timeout() {
    let (tx, rx) = tokio_mpsc::channel(10);
    let worker = spawn(worker_with_timeout_task(rx));
    for i in 0..100 {
        let resp = do_work(&tx, i).await;
        println!("work result for iteration {i}: {resp}");
    }
    sleep(Duration::from_millis(1000)).await;
    worker.abort();
}

async fn sleep_ms(start: &Instant, id: u64, duration_ms: u64) {
    std::thread::sleep(std::time::Duration::from_millis(duration_ms));
    //tokio::time::sleep(tokio::time::Duration::from_millis(duration_ms)).await;

    println!(
        "future {id} slept for {duration_ms}ms, finished after {}ms",
        start.elapsed().as_millis()
    );
}

#[tokio::main(flavor = "current_thread")]
async fn async_sleep_main() {
    let start = Instant::now();
    let sleep_futures = (1..=10).map(|t| sleep_ms(&start, t, t * 10));
    future::join_all(sleep_futures).await;
    let end = Instant::now();
    println!("All sleep futures completed in {}ms", (end - start).as_millis());
}

async fn select_main() {
    let (tx, mut rx) = tokio_mpsc::channel(32);
    let listener = tokio::spawn(async move {
        loop {
            tokio::select! {
                msg = rx.recv() => {
                    match msg {
                        Some(m) => println!("got: {m}"),
                        None => {
                            println!("Channel closed, exiting listener");
                            break;
                        }
                    }
                },
                _ = sleep(Duration::from_millis(50)) => println!("timeout"),
            };
        };
    });
    sleep(Duration::from_millis(1000)).await;
    tx.send(String::from("Hello!")).await.expect("Failed to send greeting");
    drop(tx);
    listener.await.expect("Listener failed");
}

async fn size_of_page(url: &str) -> Result<usize> {
    let resp = reqwest::get(url).await?;
    Ok(resp.text().await?.len())
}

async fn async_join_main() {
    let urls: [&str; 4] = [
        "https://google.com",
        "https://httpbin.org/ip",
        "https://play.rust-lang.org/",
        "BAD_URL",
    ];
    let futures_iter = urls.into_iter().map(size_of_page);
    let results = future::join_all(futures_iter).await;
    let page_sizes_dict: HashMap<&str, Result<usize>> =
        urls.into_iter().zip(results.into_iter()).collect();
    println!("{page_sizes_dict:?}");
}

async fn async_ping_main() {
    let (sender, receiver) = tokio_mpsc::channel(32);
    let ping_handler_task = tokio::spawn(ping_handler(receiver));
    for i in 0..10 {
        if let Err(e) = sender.send(()).await {
            eprintln!("Failed to send ping: {}", e);
            return;
        }
        println!("Sent {} pings so far.", i + 1);
    }

    drop(sender);
    if let Err(e) = ping_handler_task.await {
        eprintln!("Something went wrong in ping handler task: {}", e);
    }
}

async fn ping_handler(mut input: tokio_mpsc::Receiver<()>) {
    let mut count: usize = 0;

    while let Some(_) = input.recv().await {
        count += 1;
        println!("Received {count} pings so far.");
    }

    println!("ping_handler complete");
}


async fn server() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    println!("listening on port {:?}", listener.local_addr());

    loop {
        let (mut socket, addr) = listener.accept().await?;

        println!("connection from {addr:?}");

        tokio::spawn(async move {
            let result: Result<(), std::io::Error> = async {
                socket.write_all(b"Who are you?\n").await?;

                let mut buf = vec![0; 1024];
                let name_size = socket.read(&mut buf).await?;
                // what is the type of name_size?
                if name_size == 0 {
                    // connection closed
                    return Ok(());
                }
                println!("Read {} bytes\n", name_size);
                let name = std::str::from_utf8(&buf[..name_size]);
                if let Err(e) = name {
                    eprintln!("Invalid UTF-8 sequence: {}", e);
                    return Ok(());
                }
                let reply = format!("Thanks for dialing in, {:?}!\n", name);
                socket.write_all(reply.as_bytes()).await?;
                Ok(())
            }.await;
            
            if let Err(e) = result {
                eprintln!("Error handling connection: {}", e);
            }
        });
    }
}

fn sync_main() {
    // Spawn a new thread but doen't wait for it to finish
    thread::spawn(|| {
        for i in 0..10 {
            println!("1. Count in thread: {i}!");
            thread::sleep(Duration::from_millis(20));
        }
    });

    for i in 0..5 {
        println!("Main thread: {i}");
        thread::sleep(Duration::from_millis(5));
    }
    println!("Main thread: I'm done!");

    // If you want to wait for the thread to finish, you can use join
    let handle = thread::spawn(|| {
        for i in 0..10 {
            println!("2. Count in thread with join: {i}!");
            thread::sleep(Duration::from_millis(5));
        }
    });
    let result = handle.join().unwrap();
    println!("Result from thread: {result:?}");
    println!("Main thread: Now I'm really done!");

    // spawn a thread to take a parameter and return an output
    let param = 10;
    let handle = thread::spawn(move || {
        println!("Thread with param: {param}");
        param * 2
    });
    let result = handle.join().unwrap();
    dbg!(param);  
    println!("Result from thread: {result}");

    // spawn a thread to take a non-copy parameter and return an output
    let param = String::from("Hello");
    let handle = thread::spawn(move || {
        println!("Thread with param: {param}");
        param.len()
    });
    let result = handle.join().unwrap();
    // dbg!(param);  // this is not valid anymore because param was moved
    println!("Result from thread: {result}");

    // spawn multiple threads and wait for them to finish
    let mut handles = vec![];
    for i in 0..5 {
        let handle = thread::spawn(move || {
            println!("Thread {i} is running");
            thread::sleep(Duration::from_millis(10 * i));
            println!("Thread {i} is done");
            i * 2
        });
        handles.push(handle);
    }

    // wait for all threads to finish and collect their results
    for handle in handles {
        let result = handle.join().unwrap();
        println!("Result from thread: {result}");
    }
    println!("Main thread: All threads are done!");

    // spawn a thread but trigger a panic inside, shouldn't panic the main thread
    let handle = thread::spawn(|| {
        println!("Thread that will panic is running");
        panic!("Oh no! Something went wrong!");
    });
    let result = handle.join();
    match result {
        Ok(_) => println!("Thread finished successfully"),
        Err(e) => println!("Thread panicked: {:?}", e),
    }

    // spawn a scoped thread
    let s = String::from("Hello from main thread");
    thread::scope(|scope| {
        scope.spawn(|| {
            println!("Scoped thread: {s:?}");
        });
    });
    // The scoped thread is guaranteed to be done here
    println!("Main thread: Scoped thread is done!");
    dbg!(s);  // s is still valid here

    // Parallel iterator - automatically uses thread pool
    let sum: i32 = (0..1000).into_par_iter()
        .map(|x| x * x)
        .sum();
    println!("Sum of squares from 0 to 999: {}", sum);
    // Parallel operations on collections
    let vec: Vec<i32> = (0..100).collect();
    vec.par_iter().for_each(|item| {
        // process item
        println!("Processing item: {}", item);
    });
    println!("Main thread: Parallel processing is done!");

    // use a thread pool to execute tasks
    let pool = rayon::ThreadPoolBuilder::new().num_threads(4).build().unwrap();
    pool.install(|| {
        (0..10).into_par_iter().for_each(|i| {
            println!("Task {i} is running in the thread pool");
            thread::sleep(Duration::from_millis(10 * i));
            println!("Task {i} is done");
        });   
    });
    println!("Main thread: All tasks in the thread pool are done!");

    println!("Main thread: Starting async tasks...");

    // channels for communication between threads
    let (tx, rx) = mpsc::channel();

    tx.send(10).unwrap();
    tx.send(20).unwrap();

    println!("Received: {:?}", rx.recv());
    println!("Received: {:?}", rx.recv());

    let tx2 = tx.clone();
    tx2.send(30).unwrap();
    println!("Received: {:?}", rx.recv());
    drop(tx);

    println!("Main thread: spawn a thread to send messages!");
    let (tx, rx) = mpsc::channel();
    // spawn a thread to send messages
    {
        let tx = tx.clone();
        let handle = thread::spawn(move || {
            let thread_id = thread::current().id();
            for i in 0..10 {
                tx.send(format!("Message {i}")).unwrap();
                println!("{thread_id:?}: sent Message {i}");
            }
            println!("{thread_id:?}: done");
        });
    }
    drop(tx); // close the channel
    for msg in rx.iter() {
        println!("Main: got {msg}");
    }

    println!("Main thread: spawn mulitple threads to send messages!");
    let (tx, rx) = mpsc::channel();
    for i in 0..5 {
        let tx = tx.clone();
        thread::spawn(move || {
            let thread_id = thread::current().id();
            for j in 0..5 {
                tx.send(format!("Thread {i} - Message {j}")).unwrap();
                println!("{thread_id:?}: sent Thread {i} - Message {j}");
                thread::sleep(Duration::from_millis(10));
            }
        });
    }
    drop(tx); // close the channel
    for msg in rx.iter() {
        println!("Main: got {msg}");
    }
    println!("Main thread: All messages received!");

    // bounded channel
    println!("Main thread: spawn a thread to send messages with bounded channel!");
    let (tx, rx) = mpsc::sync_channel(3);
    thread::spawn(move || {
        let thread_id = thread::current().id();
        for i in 0..10 {
            tx.send(format!("Message {i}")).unwrap();
            println!("{thread_id:?}: sent Message {i}");
        }
        println!("{thread_id:?}: done");
    });
    thread::sleep(Duration::from_millis(100));
    for msg in rx.iter() {
        println!("Main: got {msg}");
    }
    
    // rendevous channel
    println!("Main thread: spawn a thread to send messages with rendevous channel!");
    let (tx, rx) = mpsc::sync_channel(0);
    thread::spawn(move || {
        let thread_id = thread::current().id();
        for i in 0..10 {
            tx.send(format!("Message {i}")).unwrap();
            println!("{thread_id:?}: sent Message {i}");
        }
        println!("{thread_id:?}: done");
    });
    thread::sleep(Duration::from_millis(100));
    for msg in rx.iter() {
        println!("Main: got {msg}");
    }

    // Send: Move the data to another thread
    let data = String::from("hello");
    thread::spawn(move || {
        println!("{}", data); // data is now owned by this thread
    });
    // Original thread can't use `data` anymore

    // Sync: Multiple threads can reference the same data
    // change this to contain an atomic integer!
    let data = Arc::new(AtomicUsize::new(5));
    let data_clone = data.clone();
    // spawn 5 threads to reference the same data
    for _ in 0..5 {
        let data_clone = data.clone();
        thread::spawn(move || {
            println!("{:?}", data_clone); // Both threads reference the same data
            data_clone.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        });
    }
    println!("{:?}", data);

    let v = Arc::new(WhereDropped(vec![10, 20, 30]));
    let mut handles = Vec::new();
    for i in 0..5 {
        let v = Arc::clone(&v);
        handles.push(thread::spawn(move || {
            // Sleep for 0-500ms.
            std::thread::sleep(std::time::Duration::from_millis(500 - i * 100));
            let thread_id = thread::current().id();
            println!("{thread_id:?}: {v:?}");
        }));
    }

    // Now only the spawned threads will hold clones of `v`.
    drop(v);

    // When the last spawned thread finishes, it will drop `v`'s contents.
    handles.into_iter().for_each(|h| h.join().unwrap());


    let v = Arc::new(Mutex::new(vec![10, 20, 30]));
    println!("v: {:?}", v.lock().unwrap());
    // spawn 5 threads and push a number into the vector!
    let mut handles = Vec::new();
    for i in 0..5 {
        let v = Arc::clone(&v);
        handles.push(thread::spawn(move || {
            // Sleep for 0-500ms.
            std::thread::sleep(std::time::Duration::from_millis(500 - i * 100));
            let thread_id = thread::current().id();
            {
                let mut guard = v.lock().unwrap();
                guard.push(i * 10);
                println!("{thread_id:?}: pushed {}", i * 10);
            } // release the lock
        }));
    }
    handles.into_iter().for_each(|h| h.join().unwrap());
    println!("v: {:?}", v.lock().unwrap());

    dining_philosophers();

    let client = Client::new();
    let start_url = Url::parse("https://www.google.org").unwrap();
    let crawl_command = CrawlCommand{ url: start_url, extract_links: true };
    match visit_page(&client, &crawl_command) {
        Ok(links) => println!("Links: {links:#?}"),
        Err(err) => println!("Could not extract links: {err:#}"),
    }

    // let start_url = reqwest::Url::parse("https://www.google.org").unwrap();
    // let bad_urls = check_links(start_url);
    // println!("Bad URLs: {:#?}", bad_urls);

}

async fn async_main() {
    // Using Tokio for async tasks
    let handles: Vec<_> = (0..5).map(|i| {
        tokio::spawn(async move {
            println!("Async task {i} is running");
            tokio::time::sleep(Duration::from_millis(10 * i)).await;
            println!("Async task {i} is done");
            i * 2
        })
    }).collect();
    
    // Wait for all async tasks to complete
    for handle in handles {
        let result = handle.await.unwrap();
        println!("Async task result: {result}");
    }
    println!("Main thread: All async tasks are done!");

    // async and await example
    async_count_main(10).await;

    // async
    let _ = tokio::spawn(count_to(10)).await;

    for i in 0..5 {
        println!("Main task: {i}");
        time::sleep(time::Duration::from_millis(5)).await;
    }
}

async fn count_to(count: i32) {
    // for i in 0..count {
    //     println!("Count is: {i}!");
    // }
    if count > 0 {
        println!("Count is: {count}!");
        Box::pin(count_to(count - 1)).await;
        // what does box::pin do here?
        // It converts the future into a pinned future, allowing it to be safely awaited.
    }
}

async fn async_count_main(count: i32) {
    count_to(count).await;
}

/// A struct that prints which thread drops it.
#[derive(Debug)]
struct WhereDropped(Vec<i32>);

impl Drop for WhereDropped {
    fn drop(&mut self) {
        println!("Dropped by {:?}", thread::current().id())
    }
}