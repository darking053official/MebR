use super::MethodOutcome;
use std::io::{Read, Write};
use std::net::TcpStream;

pub fn run(domain: &str) -> MethodOutcome {
    let addr = match std::net::ToSocketAddrs::to_socket_addrs(&(domain, 443))
        .ok()
        .and_then(|mut it| it.next())
    {
        Some(a) => a,
        None => {
            return MethodOutcome {
                success: false,
                detail: "DNS yok".into(),
            }
        }
    };

    for split_at in [1usize, 2, 5, 10] {
        let Ok(mut stream) =
            TcpStream::connect_timeout(&addr, std::time::Duration::from_secs(5))
        else {
            continue;
        };
        let _ = stream.set_nodelay(true);
        let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));

        let hello = build_minimal_hello(domain);
        if split_at >= hello.len() {
            continue;
        }
        let (p1, p2) = hello.split_at(split_at);

        if stream.write_all(p1).is_err() {
            continue;
        }
        let _ = stream.flush();
        std::thread::sleep(std::time::Duration::from_millis(10));
        if stream.write_all(p2).is_err() {
            continue;
        }
        let _ = stream.flush();

        let mut buf = [0u8; 5];
        if let Ok(_) = stream.read_exact(&mut buf) {
            if
