use wroc::Server;
use wroc::handler::{IndexHandler, NotFoundHandler, RouteHandler, SleepHandler};

const PORT: &str = "6969";

fn main() {
    let handlers: Vec<Box<dyn RouteHandler>> = vec![
        Box::new(IndexHandler),
        Box::new(NotFoundHandler),
        Box::new(SleepHandler),
    ];
    let mut server = Server::new(PORT, handlers);
    let result = server.start();
}
