use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn handle(mut stream: TcpStream) {
    let mut buf = [0u8; 1024];
    let n = stream.read(&mut buf).unwrap_or(0);
    let request = String::from_utf8_lossy(&buf[..n]);

    let (status, body) = if request.starts_with("GET /health ") {
        ("200 OK", "OK")
    } else {
        ("404 Not Found", "Not Found")
    };

    let response = format!(
        "HTTP/1.1 {}\r\nContent-Length: {}\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\n{}",
        status,
        body.len(),
                           body
    );
    let _ = stream.write_all(response.as_bytes());
}

fn main() {
    let listener = TcpListener::bind("0.0.0.0:3000").unwrap();
    println!("Listening on http://0.0.0.0:3000");

    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            println!("Incoming GET /health request");
            handle(stream);
            println!("Responded GET /health request");
        }
    }
}
