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
                detail: "DNS çözülemedi".into(),
            }
        }
    };

    let Ok(mut stream) =
        TcpStream::connect_timeout(&addr, std::time::Duration::from_secs(5))
    else {
        return MethodOutcome {
            success: false,
            detail: "TCP bağlantı kurulamadı".into(),
        };
    };
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));

    let hello = build_client_hello(domain);
    let split = find_sni_split(&hello);
    let (p1, p2) = hello.split_at(split);

    if stream.write_all(p1).is_err() {
        return MethodOutcome {
            success: false,
            detail: "Yazma hatası (1)".into(),
        };
    }
    let _ = stream.flush();
    std::thread::sleep(std::time::Duration::from_millis(50));
    if stream.write_all(p2).is_err() {
        return MethodOutcome {
            success: false,
            detail: "Yazma hatası (2)".into(),
        };
    }
    let _ = stream.flush();

    let mut buf = [0u8; 5];
    match stream.read_exact(&mut buf) {
        Ok(_) if buf[0] == 0x16 => MethodOutcome {
            success: true,
            detail: "TLS handshake başladı (SNI parçalı)".into(),
        },
        Ok(_) => MethodOutcome {
            success: false,
            detail: format!("TLS değil: {:?}", buf),
        },
        Err(e) => MethodOutcome {
            success: false,
            detail: format!("Yanıt yok: {}", e),
        },
    }
}

fn build_client_hello(sni: &str) -> Vec<u8> {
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
    let len = body.len();
    hs.push(((len >> 16) & 0xff) as u8);
    hs.push(((len >> 8) & 0xff) as u8);
    hs.push((len & 0xff) as u8);
    hs.extend_from_slice(&body);

    let mut rec = Vec::new();
    rec.push(0x16);
    rec.extend_from_slice(&[0x03, 0x01]);
    rec.extend_from_slice(&(hs.len() as u16).to_be_bytes());
    rec.extend_from_slice(&hs);
    rec
}

fn find_sni_split(hello: &[u8]) -> usize {
    let min_split = 10;
    let max_split = (hello.len() / 2).max(min_split);
    for i in 5..hello.len().saturating_sub(10) {
        if hello[i] == 0x00 && hello[i + 1] == 0x00 {
            let ext_len = u16::from_be_bytes([hello[i + 2], hello[i + 3]]) as usize;
            if ext_len > 5 && i + 4 + ext_len <= hello.len() {
                return (i + 2).clamp(min_split, max_split);
            }
        }
    }
    max_split
}
