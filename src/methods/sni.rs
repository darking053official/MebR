use super::MethodOutcome;
use std::io::{Read, Write};
use std::net::TcpStream;

/// SNI parçalama stratejileri
#[derive(Clone, Copy)]
enum Strategy {
    /// SNI başlangıcından 2 bayt sonra böl (mevcut)
    SniStart,
    /// SNI ortasından böl — alan adı ikiye ayrılır
    SniMiddle,
    /// SNI sonundan böl — alan adı tamamen ilk parçada
    SniEnd,
    /// 3 parçalı: SNI öncesi + SNI ortası + SNI sonrası
    TripleSplit,
    /// 1 bayt + kalan (en agresif)
    FirstByte,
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
                detail: "DNS çözülemedi".into(),
            }
        }
    };

    // Stratejileri sırayla dene
    let strategies = [
        ("SNI ortası", Strategy::SniMiddle),
        ("SNI başı", Strategy::SniStart),
        ("SNI sonu", Strategy::SniEnd),
        ("3'lü parça", Strategy::TripleSplit),
        ("1 bayt + kalan", Strategy::FirstByte),
    ];

    for (name, strategy) in strategies {
        match try_strategy(&addr, domain, strategy) {
            Ok(()) => {
                return MethodOutcome {
                    success: true,
                    detail: format!("SNI parçalama başarılı ({})", name),
                }
            }
            Err(e) => {
                log::debug!("Strateji '{}' başarısız: {}", name, e);
            }
        }
    }

    MethodOutcome {
        success: false,
        detail: "Tüm SNI parçalama stratejileri başarısız".into(),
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

    let hello = build_client_hello(domain);
    let splits = compute_splits(&hello, domain, strategy);

    if splits.is_empty() {
        return Err("Geçersiz split noktaları".into());
    }

    // Parçaları sırayla gönder, aralara gecikme koy
    let mut prev = 0;
    for (i, &split) in splits.iter().enumerate() {
        if split <= prev || split >= hello.len() {
            continue;
        }
        let part = &hello[prev..split];

        stream
            .write_all(part)
            .map_err(|e| format!("Yazma ({}): {}", i, e))?;
        stream.flush().map_err(|e| format!("Flush: {}", e))?;

        // Parçalar arası gecikme — çekirdeğin birleştirmesini önle
        let delay_ms = match i {
            0 => 10,
            1 => 20,
            _ => 5,
        };
        std::thread::sleep(std::time::Duration::from_millis(delay_ms));

        prev = split;
    }

    // Kalan parça
    if prev < hello.len() {
        stream
            .write_all(&hello[prev..])
            .map_err(|e| format!("Son parça: {}", e))?;
        stream.flush().map_err(|e| format!("Son flush: {}", e))?;
    }

    // TLS yanıtı bekle
    let mut buf = [0u8; 5];
    match stream.read_exact(&mut buf) {
        Ok(_) if buf[0] == 0x16 => Ok(()),
        Ok(_) => Err(format!("TLS değil: {:?}", buf)),
        Err(e) => Err(format!("Yanıt yok: {}", e)),
    }
}

/// Stratejiye göre split noktalarını hesapla
fn compute_splits(hello: &[u8], domain: &str, strategy: Strategy) -> Vec<usize> {
    let sni = find_sni_range(hello, domain);

    match strategy {
        Strategy::SniStart => {
            if let Some((start, _)) = sni {
                vec![(start + 2).min(hello.len() - 1)]
            } else {
                vec![hello.len() / 2]
            }
        }
        Strategy::SniMiddle => {
            if let Some((start, len)) = sni {
                // SNI ortası — alan adı ikiye ayrılır
                let mid = start + len / 2;
                vec![mid.max(10).min(hello.len() - 1)]
            } else {
                vec![hello.len() / 2]
            }
        }
        Strategy::SniEnd => {
            if let Some((start, len)) = sni {
                // SNI sonu — alan adı tamamen ilk parçada, sonrası ayrı
                let end = start + len;
                vec![end.min(hello.len() - 1)]
            } else {
                vec![hello.len() / 2]
            }
        }
        Strategy::TripleSplit => {
            if let Some((start, len)) = sni {
                // 3 parça: SNI öncesi | SNI ortası | SNI sonrası
                let mid = start + len / 2;
                let after = start + len + 2;
                vec![
                    start.max(10).min(hello.len() - 2),
                    mid.min(hello.len() - 1),
                    after.min(hello.len() - 1),
                ]
                .into_iter()
                .filter(|&x| x > 5 && x < hello.len())
                .collect()
            } else {
                vec![hello.len() / 3, 2 * hello.len() / 3]
            }
        }
        Strategy::FirstByte => vec![1],
    }
}

/// ClientHello içinde SNI'nın (başlangıç, uzunluk) aralığını bul
fn find_sni_range(hello: &[u8], _domain: &str) -> Option<(usize, usize)> {
    // SNI extension: 0x00 0x00 (server_name)
    for i in 5..hello.len().saturating_sub(10) {
        if hello[i] == 0x00 && hello[i + 1] == 0x00 {
            let ext_len = u16::from_be_bytes([hello[i + 2], hello[i + 3]]) as usize;
            if ext_len > 5 && i + 4 + ext_len <= hello.len() {
                // Extension içeriği: list_len (2 byte) + type (1 byte) + name_len (2 byte) + name
                let name_len_pos = i + 4 + 3; // list_len(2) + type(1)
                if name_len_pos + 2 <= hello.len() {
                    let name_len = u16::from_be_bytes([
                        hello[name_len_pos],
                        hello[name_len_pos + 1],
                    ]) as usize;
                    let name_start = name_len_pos + 2;
                    if name_start + name_len <= hello.len() {
                        return Some((name_start, name_len));
                    }
                }
            }
        }
    }
    None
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
