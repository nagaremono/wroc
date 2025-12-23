use std::{
    collections::HashMap,
    error::Error,
    fs::{self},
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::{self, PathBuf},
    thread,
    time::Duration,
};

use wroc::ThreadPool;

#[derive(Debug)]
enum StaticContent {
    Index,
    NotFound,
    Sleep,
}

const PORT: &str = "6969";
const OK_200: &str = "200 OK";
const PROTOCOL: &str = "HTTP/1.1";
const STATIC_DIR: &str = "static";
const THREAD_POOL_COUNT: usize = 4;

#[derive(Debug)]
struct Headers(HashMap<String, String>);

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

struct Response {
    status: Status,
    headers: Headers,
    body: String,
    whole: String,
}

#[derive(Debug)]
struct Request {
    headers: Headers,
    path: String,
    body: Option<String>,
}

impl Request {
    fn from_stream(stream: &TcpStream) -> Request {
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

    fn from_string(str: &str) -> Request {
        let mut split = str.split("\r\n");

        let _request_line = split.next().expect("empty request line");
        println!("after req line: {}", split.next().unwrap());

        todo!()
    }

    fn new(path: &str, headers: Headers, body: Option<String>) -> Request {
        Request {
            headers,
            path: path.to_string(),
            body,
        }
    }
}

impl Response {
    fn as_bytes(&self) -> &[u8] {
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

fn main() {
    let listener = TcpListener::bind(format!("127.0.0.1:{PORT}"))
        .unwrap_or_else(|_| panic!("unable to bind listener to port: {PORT}"));
    let pool = ThreadPool::new(THREAD_POOL_COUNT);

    for stream in listener.incoming() {
        let stream = stream.expect("connection failure");
        pool.execute(|| handle_connection(stream));
    }
}

fn handle_connection(mut stream: TcpStream) {
    let request = Request::from_stream(&stream);
    let response = match request.path.as_str() {
        "/" => IndexHandler::handle(&request),
        "/sleep" => SleepHandler::handle(&request),
        _ => NotFoundHandler::handle(&request),
    };

    let result = stream.write_all(response.as_bytes());
    if let Err(error) = result {
        panic!("error occured: {error}")
    }
}

fn _write_success(mut stream: TcpStream) -> Result<(), Box<dyn Error>> {
    let content = get_static_content(StaticContent::Index);
    let content_length = content.len();

    let mut headers = Headers::new();
    headers.insert(String::from("Content-Length"), content_length.to_string());
    headers.insert(
        String::from("Content-Type"),
        String::from("text/html; charset=utf-8"),
    );
    let response = Response::new(Status::Ok, headers, content);

    Ok(stream.write_all(response.as_bytes())?)
}

fn get_static_content(kind: StaticContent) -> String {
    let filepath = match kind {
        StaticContent::Index => PathBuf::from("index.html"),
        StaticContent::NotFound => PathBuf::from("not-found.html"),
        StaticContent::Sleep => PathBuf::from("after-sleep.html"),
    };

    let filepath =
        path::absolute(PathBuf::from(STATIC_DIR).join(filepath)).expect("path construction failed");
    let filepath_str = filepath.to_str().expect("path construction failed");

    fs::read_to_string(filepath_str).expect("index.html template file failed to open")
}

trait RouteHandler {
    fn handle(req: &Request) -> Response;
}

struct IndexHandler;

impl RouteHandler for IndexHandler {
    fn handle(_req: &Request) -> Response {
        let content = get_static_content(StaticContent::Index);
        let content_length = content.len();

        let mut headers = Headers::new();
        headers.insert(String::from("Content-Length"), content_length.to_string());
        headers.insert(
            String::from("Content-Type"),
            String::from("text/html; charset=utf-8"),
        );
        Response::new(Status::Ok, headers, content)
    }
}

struct NotFoundHandler;

impl RouteHandler for NotFoundHandler {
    fn handle(_req: &Request) -> Response {
        let content = get_static_content(StaticContent::NotFound);
        let content_length = content.len();

        let mut headers = Headers::new();
        headers.insert(String::from("Content-Length"), content_length.to_string());
        headers.insert(
            String::from("Content-Type"),
            String::from("text/html; charset=utf-8"),
        );
        Response::new(Status::Ok, headers, content)
    }
}

struct SleepHandler;

impl RouteHandler for SleepHandler {
    fn handle(req: &Request) -> Response {
        thread::sleep(Duration::from_secs(3));
        let content = get_static_content(StaticContent::Sleep);
        let content_length = content.len();

        let mut headers = Headers::new();
        headers.insert(String::from("Content-Length"), content_length.to_string());
        headers.insert(
            String::from("Content-Type"),
            String::from("text/html; charset=utf-8"),
        );
        Response::new(Status::Ok, headers, content)
    }
}
