use std::{
    fmt::Display,
    fs,
    path::{self, PathBuf},
    thread,
    time::Duration,
};

use crate::{Headers, Request, Response, Status};

const STATIC_DIR: &str = "static";

#[derive(PartialEq, Eq, Hash, Clone, Debug)]
pub enum Method {
    GET,
    POST,
    PUT,
    PATCH,
    DELETE,
    UPDATE,
    WILDCARD,
}

impl Display for Method {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Method::GET => "GET",
            Method::POST => "POST",
            Method::PUT => "PUT",
            Method::PATCH => "PATCH",
            Method::DELETE => "DELETE",
            Method::UPDATE => "UPDATE",
            Method::WILDCARD => "WILDCARD",
        };

        write!(f, "{s}")
    }
}

impl From<&str> for Method {
    fn from(value: &str) -> Self {
        match value {
            "GET" => Method::GET,
            "POST" => Method::POST,
            "PUT" => Method::PUT,
            "PATCH" => Method::PATCH,
            "DELETE" => Method::DELETE,
            "UPDATE" => Method::UPDATE,
            "WILDCARD" => Method::WILDCARD,
            _ => Method::WILDCARD,
        }
    }
}

pub fn index(_req: Request) -> Response {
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

pub fn not_found(_req: Request) -> Response {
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

pub fn sleep(_req: Request) -> Response {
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

pub fn not_found_handler(_req: Request) -> Response {
    Response::new(Status::NotFound, Headers::new(), String::new())
}

pub fn bad_request_handler(_req: Request) -> Response {
    Response::new(Status::BadRequest, Headers::new(), String::new())
}

#[derive(Debug)]
enum StaticContent {
    Index,
    NotFound,
    Sleep,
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
