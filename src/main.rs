use std::{
    io::Write,
    net::{TcpListener, TcpStream},
};

use wroc::handler::{IndexHandler, NotFoundHandler, RouteHandler, SleepHandler};
use wroc::{Request, ThreadPool};

const PORT: &str = "6969";
const THREAD_POOL_COUNT: usize = 4;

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
