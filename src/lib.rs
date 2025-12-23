use std::{error::Error, net::TcpListener};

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
