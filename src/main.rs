use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
const ADDR: &str = "0.0.0.0:3000";

fn route(request: &str) -> (&'static str, &'static str) {
    if request.starts_with("GET /health ") {
        ("200 OK", "OK")
    } else {
        ("404 Not Found", "Not Found")
    }
}

fn handle(mut stream: TcpStream) {
    let mut buf = [0u8; 1024];
    let n = stream.read(&mut buf).unwrap_or(0);
    let request = String::from_utf8_lossy(&buf[..n]);

    println!("Request: {}", request.lines().next().unwrap_or(""));

    let (status, body) = route(&request);

    let response = format!(
        "HTTP/1.1 {}\r\nContent-Length: {}\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\n{}",
        status,
        body.len(),
                           body
    );
    let _ = stream.write_all(response.as_bytes());

    println!("RESPONDED");
}

fn main() {
    let listener = TcpListener::bind(ADDR).unwrap();
    println!("Listening on http://{}", ADDR);

    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            handle(stream);
        }
    }
}





#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_returns_ok() {
        let (status, body) = route("GET /health HTTP/1.1\r\n\r\n");
        assert_eq!(status, "200 OK");
        assert_eq!(body, "OK");
    }

    #[test]
    fn unknown_path_returns_404() {
        let (status, _) = route("GET /nope HTTP/1.1\r\n\r\n");
        assert_eq!(status, "404 Not Found");
    }
}
