use super::MethodOutcome;
use std::io::{Read, Write};
use std::net::TcpStream;

pub fn run(domain: &str) -> MethodOutcome {
    let addr = match std::net::ToSocketAddrs::to_socket_addrs(&(domain, 443))
        .ok().and_then(|mut it| it.next())
    {
        Some(a) => a,
        None => return MethodOutcome { success: false, detail: "DNS yok".into() },
    };

    // Birden fazla split noktası dene (1, 2, 5, 10)
    for split_at in [1usize, 2, 5, 10] {
        let Ok(mut stream) = TcpStream::connect_timeout(&addr, std::time::Duration::from_secs(5)) else {
            continue;
        };
        let _ = stream.set_nodelay(true);
        let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));

        let hello = build_minimal_hello(domain);
        if split_at >= hello.len() { continue; }
        let (p1, p2) = hello.split_at(split_at);

        if stream.write_all(p1).is_err() { continue; }
        let _ = stream.flush();
        std::thread::sleep(std::time::Duration::from_millis(10));
        if stream.write_all(p2).is_err() { continue; }
        let _ = stream.flush();

        let mut buf = [0u8; 5];
        if let Ok(_) = stream.read_exact(&mut buf) {
            if buf[0] == 0x16 {
                return MethodOutcome {
                    success: true,
                    detail: format!("TCP split@{} başarılı", split_at),
                };
            }
        }
    }

    MethodOutcome { success: false, detail: "Tüm split noktaları başarısız".into() }
}

fn build_minimal_hello(sni: &str) -> Vec<u8> {
    // Yukarıdaki sni.rs'deki build_client_hello ile aynı
    // (kod tekrarından kaçınmak için ortak bir util'e taşıyabilirsin)
    let sni_bytes = sni.as_bytes();
    let sni_len = sni_bytes.len();
    let mut sni_ext = Vec::new();
    sni_ext.extend_from_slice(&((sni_len + 5) as u16).to_be_bytes());
    sni_ext.extend_from_slice(&0x0000u16.to_be_bytes());
    sni_ext.extend_from_slice(&((sni_len + 3) as u16).to_be_bytes());
    sni_ext.push(0x00);
    sni_ext.extend_from_slice(&(sni_len as u16).to_be_bytes());
    sni_ext.extend_from_slice(sni_bytes);

    let mut ext = Vec::new();
    ext.extend_from_slice(&[0x00, 0x2b, 0x00, 0x03, 0x02, 0x03, 0x04]);
    ext.extend_from_slice(&sni_ext);

    let mut body = Vec::new();
    body.extend_from_slice(&[0x03, 0x03]);
    body.extend_from_slice(&[0u8; 32]);
    body.push(0x00);
    body.extend_from_slice(&[0x00, 0x02, 0x13, 0x01]);
    body.push(0x01);
    body.push(0x00);
    body.extend_from_slice(&(ext.len() as u16).to_be_bytes());
    body.extend_from_slice(&ext);

    let mut hs = Vec::new();
    hs.push(0x01);
    let l = body.len();
    hs.push(((l >> 16) & 0xff) as u8);
    hs.push(((l >> 8) & 0xff) as u8);
    hs.push((l & 0xff) as u8);
    hs.extend_from_slice(&body);

    let mut rec = Vec::new();
    rec.push(0x16);
    rec.extend_from_slice(&[0x03, 0x01]);
    rec.extend_from_slice(&(hs.len() as u16).to_be_bytes());
    rec.extend_from_slice(&hs);
    rec
}
