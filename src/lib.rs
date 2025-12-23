use std::{
    error::Error,
    net::TcpListener,
    sync::{Arc, Mutex, mpsc},
    thread::{self, JoinHandle},
};

pub trait Handler {
    fn handle(&self, conn: Connection);
}

pub struct Server<T>
where
    T: Handler,
{
    port: String,
    handler: Option<T>,
    listener: Option<TcpListener>,
}

impl<T: Handler> Server<T> {
    pub fn new(port: &str, handler: T) -> Server<T> {
        Server {
            port: String::from(port),
            handler: Some(handler),
            listener: None,
        }
    }

    pub fn start(&mut self) -> Result<(), Box<dyn Error>> {
        let listener = TcpListener::bind(format!("127.0.0.1:{}", self.port))
            .unwrap_or_else(|_| panic!("Unable to bind listener to port: {}", self.port));

        self.listener = Some(listener);

        Ok(())
    }

    pub fn port(&self) -> &str {
        &self.port
    }
}

pub struct Connection;

impl Connection {
    pub fn new() -> Connection {
        Connection
    }

    pub fn handle(&self) {}
}

pub struct Worker {
    id: usize,
    handle: Option<JoinHandle<()>>,
}

impl Worker {
    pub fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let handle = thread::spawn(move || {
            loop {
                let recv_result = receiver.lock().expect("lock acquirement failed").recv();

                let Ok(job) = recv_result else {
                    println!("sender closed, closing receiver");
                    break;
                };

                println!("job received for {id}.");
                job();
            }
        });

        Worker {
            id,
            handle: Some(handle),
        }
    }

    // pub fn run<F>(&self, f: F)
    // where
    //     F: FnOnce() + Send + 'static,
    // {
    //     let res = self.handle.join();
    //
    //     // self.handle = thread::spawn(f);
    // }
}

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}

type Job = Box<dyn FnOnce() + Send + 'static>;

impl ThreadPool {
    pub fn new(count: usize) -> ThreadPool {
        assert!(count > 0, "thread count must be greater than zero.");

        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));
        let mut workers = Vec::with_capacity(count);

        for i in 0..count {
            workers.push(Worker::new(i, Arc::clone(&receiver)));
        }

        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);
        self.sender.as_ref().unwrap().send(job).expect("job failed");
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take());

        for worker in &mut self.workers {
            println!("closing worker-{}", worker.id);

            if let Some(handle) = worker.handle.take() {
                handle
                    .join()
                    .expect("failed to join worker back to main thread");
            }
        }
    }
}
