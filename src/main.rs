use wroc::Server;
use wroc::handler::{Method, index, sleep};
use wroc::router::Router;

const PORT: &str = "6969";

fn main() {
    let mut router = Router::new();
    let _r = router.add_handler(Method::GET, "/", index);
    let _r = router.add_handler(Method::GET, "/sleep", sleep);

    Server::listen(PORT, router);
}
