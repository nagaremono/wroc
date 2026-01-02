use std::{collections::HashMap, error::Error, fmt::Display};

use crate::{Headers, Request, Response, Status, handler::Method};

#[derive(Debug)]
pub struct AddError {}

impl Error for AddError {}

impl Display for AddError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "failure to add route handler")
    }
}

struct Entry {
    _method: Method,
    _route: String,
    handler: fn(Request) -> Response,
}

pub struct Router {
    entries: HashMap<String, Entry>,
}

fn not_found_handler(_req: Request) -> Response {
    Response::new(Status::NotFound, Headers::new(), String::new())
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
        handler: fn(Request) -> Response,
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

    pub fn get_handler(&self, method: Method, path: &str) -> Option<fn(Request) -> Response> {
        let key = Router::get_handler_key(&method, path);
        let entry = self.entries.get(&key);
        let handler = entry.map(|h| h.handler).unwrap_or(not_found_handler);
        // let handler = entry.unwrap_or(not_found_handler);

        // let handler = Arc::clone(&self.entries.get(&key).unwrap()).handler;

        // handler.map(|h| Some(handler))
        Some(handler)
    }
}
