// Standalone probe compiled by tests/server.py on the Windows runner.
// Advance the elapsed time without a timing-sensitive sleep.
#![forbid(unsafe_code)]
#![allow(dead_code)]
use std::io::{self, Read, Write};
use std::net::TcpListener;
enum Transport {
    Off,
}
fn fail(message: &str) -> ! {
    panic!("{message}")
}
include!("../../src/runtime/transport.rs");

fn main() {
    for plain_once in [true, false] {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = socket.local_addr().unwrap();
        let mut listener = RequestListener::new(socket, plain_once);
        for _ in 0..2 {
            let mut peer = TcpStream::connect(address).unwrap();
            let mut stream = listener.accept(false).unwrap();
            let budget = Some(request_time());
            let configured = stream.socket.read_timeout().unwrap() == budget
                && stream.socket.write_timeout().unwrap() == budget;
            assert_eq!(stream.inherited, plain_once && configured);
            println!("plain_once={plain_once} inherited={}", stream.inherited);
            peer.write_all(b"ab").unwrap();
            stream.read_exact(&mut [0]).unwrap();
            stream.start -= Duration::from_secs(2);
            stream.read_exact(&mut [0]).unwrap();
            assert!(stream.socket.read_timeout().unwrap().unwrap() <= Duration::from_secs(8));
            stream.start -= request_time();
            assert_eq!(
                stream.read(&mut [0]).unwrap_err().kind(),
                io::ErrorKind::TimedOut
            );
            Connection::Plain(stream).send(b"ok", false).unwrap();
            let mut reply = Vec::new();
            peer.read_to_end(&mut reply).unwrap();
            assert_eq!(reply, b"ok");
        }
    }
}
