use super::MethodOutcome;
use std::io::{Read, Write};
use std::net::TcpStream;

/// TCP parçalama stratejileri
#[derive(Clone, Copy)]
enum Strategy {
    /// 1 bayt + kalan
    FirstByte,
    /// 2 bayt + kalan
    TwoBytes,
    /// 5 bayt + kalan
    FiveBytes,
    /// 10 bayt + kalan
    TenBytes,
    /// İki parça (yarıdan)
    Half,
    /// Üç parça (üçte bir + üçte bir + kalan)
    Thirds,
    /// Ters sıra — son parça önce (sıra numarası çakışması)
    Reverse,
}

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

    let strategies = [
        ("1 bayt", Strategy::FirstByte),
        ("2 bayt", Strategy::TwoBytes),
        ("5 bayt", Strategy::FiveBytes),
        ("10 bayt", Strategy::TenBytes),
        ("yarı", Strategy::Half),
        ("üçte bir", Strategy::Thirds),
        ("ters sıra", Strategy::Reverse),
    ];

    for (name, strategy) in strategies {
        match try_strategy(&addr, domain, strategy) {
            Ok(()) => {
                return MethodOutcome {
                    success: true,
                    detail: format!("TCP split başarılı ({})", name),
                }
            }
            Err(e) => {
                log::debug!("Strateji '{}' başarısız: {}", name, e);
            }
        }
    }

    MethodOutcome {
        success: false,
        detail: "Tüm TCP split stratejileri başarısız".into(),
    }
}

fn try_strategy(
    addr: &std::net::SocketAddr,
    domain: &str,
    strategy: Strategy,
) -> Result<(), String> {
    let mut stream = TcpStream::connect_timeout(addr, std::time::Duration::from_secs(5))
        .map_err(|e| format!("TCP: {}", e))?;

    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));

    let hello = build_minimal_hello(domain);

    match strategy {
        Strategy::Reverse => {
            // Ters sıra: son parça önce (TCP sıra numarası çakışması)
            // Not: TCP sıra numaraları doğal akışta ilerler, bu yüzden
            // gerçek "ters sıra" için ham socket gerekir. Burada
            // son iki parçayı ters göndermeyi deniyoruz.
            let half = hello.len() / 2;
            let (p1, p2) = hello.split_at(half);
            // Önce p2'nin ikinci yarısı, sonra p1, sonra p2'nin ilk yarısı
            let p2_half = p2.len() / 2;
            let (p2a, p2b) = p2.split_at(p2_half);
            stream.write_all(p2b).map_err(|e| format!("Yazma: {}", e))?;
            stream.flush().map_err(|e| format!("Flush: {}", e))?;
            std::thread::sleep(std::time::Duration::from_millis(10));
            stream.write_all(p1).map_err(|e| format!("Yazma: {}", e))?;
            stream.flush().map_err(|e| format!("Flush: {}", e))?;
            std::thread::sleep(std::time::Duration::from_millis(10));
            stream.write_all(p2a).map_err(|e| format!("Yazma: {}", e))?;
            stream.flush().map_err(|e| format!("Flush: {}", e))?;
        }
        _ => {
            let splits = compute_splits(&hello, strategy);
            let mut prev = 0;
            for (i, &split) in splits.iter().enumerate() {
                if split <= prev || split >= hello.len() {
                    continue;
                }
                stream
                    .write_all(&hello[prev..split])
                    .map_err(|e| format!("Yazma ({}): {}", i, e))?;
                stream.flush().map_err(|e| format!("Flush: {}", e))?;
                std::thread::sleep(std::time::Duration::from_millis(10));
                prev = split;
            }
            if prev < hello.len() {
                stream
                    .write_all(&hello[prev..])
                    .map_err(|e| format!("Son parça: {}", e))?;
                stream.flush().map_err(|e| format!("Son flush: {}", e))?;
            }
        }
    }

    let mut buf = [0u8; 5];
    match stream.read_exact(&mut buf) {
        Ok(_) if buf[0] == 0x16 => Ok(()),
        Ok(_) => Err(format!("TLS değil: {:?}", buf)),
        Err(e) => Err(format!("Yanıt yok: {}", e)),
    }
}

fn compute_splits(hello: &[u8], strategy: Strategy) -> Vec<usize> {
    match strategy {
        Strategy::FirstByte => vec![1],
        Strategy::TwoBytes => vec![2],
        Strategy::FiveBytes => vec![5],
        Strategy::TenBytes => vec![10],
        Strategy::Half => vec![hello.len() / 2],
        Strategy::Thirds => vec![hello.len() / 3, 2 * hello.len() / 3],
        Strategy::Reverse => vec![], // özel işlem
    }
}

fn build_minimal_hello(sni: &str) -> Vec<u8> {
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
