use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

fn main() {
    let socket = TcpListener::bind("127.0.0.1:0").unwrap();
    eprintln!("{}", socket.local_addr().unwrap());
    for stream in socket.incoming() {
        let mut stream = stream.unwrap();
        let mut reader = BufReader::new(&stream);
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let ok = line.starts_with("GET /health ");
        loop {
            line.clear();
            if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                break;
            }
        }
        let status = if ok { "200 OK" } else { "404 Not Found" };
        let body = r#"{"service":"vertice","ok":true}"#;
        write!(stream,"HTTP/1.1 {status}\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",body.len()).unwrap();
    }
}
