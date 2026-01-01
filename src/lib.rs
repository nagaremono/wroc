use std::{
    collections::HashMap,
    error::Error,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex, mpsc},
    thread::{self, JoinHandle},
};

use crate::{
    handler::{IndexHandler, NotFoundHandler, RouteHandler, SleepHandler},
    router::Router,
};

pub mod handler;
pub mod router;

const OK_200: &str = "200 OK";
const PROTOCOL: &str = "HTTP/1.1";
const THREAD_POOL_COUNT: usize = 4;

pub struct Server {
    port: String,
    router: Router,
    listener: Option<TcpListener>,
}

impl Server {
    pub fn new(port: &str, router: Router) -> Server {
        Server {
            port: String::from(port),
            router,
            listener: None,
        }
    }

    pub fn start(&mut self) -> Result<(), Box<dyn Error>> {
        let listener = TcpListener::bind(format!("127.0.0.1:{}", self.port))
            .unwrap_or_else(|_| panic!("Unable to bind listener to port: {}", self.port));

        let pool = ThreadPool::new(THREAD_POOL_COUNT);

        for stream in listener.incoming() {
            let stream = stream.expect("connection failure");
            pool.execute(|| handle_connection(stream));
        }

        Ok(())
    }

    pub fn port(&self) -> &str {
        &self.port
    }
}

fn handle_connection(mut stream: TcpStream) {
    let request = Request::from_stream(&stream);
    let response = match request.path() {
        "/" => IndexHandler::handle(&request),
        "/sleep" => SleepHandler::handle(&request),
        _ => NotFoundHandler::handle(&request),
    };

    let result = stream.write_all(response.as_bytes());
    if let Err(error) = result {
        panic!("error occured: {error}")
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

#[derive(Debug)]
pub struct Headers(HashMap<String, String>);

impl Headers {
    fn as_string(&self) -> String {
        let mut res = String::new();
        for (key, val) in self.0.iter() {
            res.push_str(&format!("{key}: {val}\r\n"));
        }

        res
    }

    fn new() -> Headers {
        Headers(HashMap::new())
    }

    fn insert(&mut self, key: String, value: String) -> Option<String> {
        self.0.insert(key, value)
    }
}

#[derive(Debug)]
enum Status {
    Ok,
}

impl Status {
    fn to_status_num(&self) -> u32 {
        match self {
            Status::Ok => 200,
        }
    }

    fn to_status_string(&self) -> &'static str {
        match self {
            Status::Ok => OK_200,
        }
    }
}

#[derive(Debug)]
pub struct Response {
    status: Status,
    headers: Headers,
    body: String,
    whole: String,
}

impl Response {
    pub fn as_bytes(&self) -> &[u8] {
        self.whole.as_bytes()
    }

    fn as_string(&self) -> &str {
        &self.whole
    }

    fn new(status: Status, headers: Headers, body: String) -> Response {
        let status_str = status.to_status_string();
        let headers_str = headers.as_string();
        let content = &body;
        let whole = format!("{PROTOCOL} {status_str}\r\n{headers_str}\r\n{content}\r\n\r\n");

        Response {
            status,
            headers,
            body,
            whole,
        }
    }
}

#[derive(Debug)]
pub struct Request {
    headers: Headers,
    path: String,
    body: Option<String>,
}

impl Request {
    pub fn from_stream(stream: &TcpStream) -> Request {
        let buf_reader = BufReader::new(stream);
        let mut http_request = buf_reader
            .lines()
            .map(|result| result.unwrap())
            .take_while(|line| !line.is_empty());

        let request_line = http_request.next().expect("empty request line");
        let mut first = request_line.split(" ");
        let _method = first.next();
        let path = first.next().expect("path parsing failed").to_string();
        let _protocol = first.next();

        let mut headers = Headers::new();

        while let Some(l) = http_request.next()
            && !l.is_empty()
        {
            let mut l = l.split(":");
            let key = l.next().expect("empty header key");
            let value = l.next().expect("empty header value");

            headers.insert(key.to_string(), value.to_string());
        }

        let body = http_request.next();

        Request {
            headers,
            path,
            body,
        }
    }

    pub fn new(path: &str, headers: Headers, body: Option<String>) -> Request {
        Request {
            headers,
            path: path.to_string(),
            body,
        }
    }

    pub fn path(&self) -> &str {
        &self.path
    }
}
