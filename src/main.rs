// This is a rust idiomatic code for multithreading.

use std::{
    sync::{mpsc, Arc, Mutex},
    thread,
    time::Duration,
};

/// The message that a worker can receive
enum Message {
    NewJob(Job),
    Terminate,
}

/// A job is a boxed closure that is `Send` and has a `'static` lifetime
type Job = Box<dyn FnOnce() + Send + 'static>;

/// Struct representing the thread pool
pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Message>>,
}

impl ThreadPool {
    /// Create a new ThreadPool with given size
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0, "Pool size must be > 0");

        let (sender, receiver) = mpsc::channel::<Message>();
        let receiver = Arc::new(Mutex::new(receiver));

        let mut workers = Vec::with_capacity(size);
        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }

        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }

    /// Execute a job on the thread pool
    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        if let Some(sender) = &self.sender {
            let job = Box::new(f);
            sender.send(Message::NewJob(job)).unwrap();
        }
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        println!("Main thread exiting, pool drops and joins all threads.");
        println!("Sending terminate message to all workers...");

        if let Some(sender) = self.sender.take() {
            for _ in &self.workers {
                sender.send(Message::Terminate).unwrap();
            }
        }

        for worker in &mut self.workers {
            println!("Shutting down worker {}", worker.id);
            if let Some(handle) = worker.thread.take() {
                handle.join().unwrap();
            }
        }
    }
}

/// Struct representing a worker in the pool
struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    /// Create a new worker with given id and shared job receiver
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Message>>>) -> Worker {
        let thread = thread::spawn(move || loop {
            let message = receiver.lock().unwrap().recv().unwrap();

            match message {
                Message::NewJob(job) => {
                    println!("Worker {} got a job; executing.", id);
                    job();
                }
                Message::Terminate => {
                    println!("Worker {} was told to terminate.", id);
                    break;
                }
            }
        });

        Worker {
            id,
            thread: Some(thread),
        }
    }
}

/// Simulated task to run in the pool
fn simulated_task(id: usize) {
    println!("Running task {}", id);
    thread::sleep(Duration::from_millis(300));
    println!("Task {} done!", id);
}

fn main() {
    let pool = ThreadPool::new(4);

    for i in 0..10 {
        pool.execute(move || simulated_task(i));
    }

    println!("All jobs submitted.");
    thread::sleep(Duration::from_secs(3));
}
