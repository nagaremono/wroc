use std::{collections::HashMap, error::Error, fmt::Display};

use crate::{Request, Response, handler::Method};

#[derive(Debug)]
pub struct AddError {}

impl Error for AddError {}

impl Display for AddError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "failure to add route handler")
    }
}

type Handler = Box<dyn Fn(Request) -> Response>;

struct Entry {
    _method: Method,
    _route: String,
    handler: Handler,
}

pub struct Router {
    entries: HashMap<String, Entry>,
}

impl Router {
    pub fn new() -> Router {
        Router {
            entries: HashMap::new(),
        }
    }

    fn get_handler_key(method: &Method, path: &str) -> String {
        format!("{method}::{}", path)
    }

    pub fn add_handler(
        &mut self,
        method: Method,
        path: &str,
        handler: Handler,
    ) -> Result<(), AddError> {
        let key = Router::get_handler_key(&method, path);
        let e = Entry {
            _method: method,
            _route: path.to_string(),
            handler,
        };
        self.entries.insert(key, e);

        Ok(())
    }

    pub fn get_handler(&self, method: Method, path: &str) -> Option<&Handler> {
        let key = Router::get_handler_key(&method, path);
        let handler = self.entries.get(&key);

        handler.map(|h| &h.handler)
    }
}
