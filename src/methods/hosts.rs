use super::MethodOutcome;
use std::fs;
use std::path::PathBuf;

fn path() -> PathBuf {
    PathBuf::from(r"C:\Windows\System32\drivers\etc\hosts")
}

pub fn run(domain: &str) -> MethodOutcome {
    let url = format!(
        "https://cloudflare-dns.com/dns-query?name={}&type=A",
        domain
    );

    let Ok(client) = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
    else {
        return MethodOutcome {
            success: false,
            detail: "HTTP kurulamadı".into(),
        };
    };

    #[derive(serde::Deserialize)]
    struct R {
        #[serde(rename = "Answer")]
        a: Option<Vec<A>>,
    }

    #[derive(serde::Deserialize)]
    struct A {
        #[serde(rename = "type")]
        t: u16,
        data: String,
    }

    let Ok(resp) = client
        .get(&url)
        .header("accept", "application/dns-json")
        .send()
        .and_then(|r| r.json::<R>())
    else {
        return MethodOutcome {
            success: false,
            detail: "DoH başarısız".into(),
        };
    };

    let Some(ip) = resp
        .a
        .unwrap_or_default()
        .into_iter()
        .filter(|a| a.t == 1)
        .map(|a| a.data)
        .next()
    else {
        return MethodOutcome {
            success: false,
            detail: "IP yok".into(),
        };
    };

    let Ok(content) = fs::read_to_string(path()) else {
        return MethodOutcome {
            success: false,
            detail: "Hosts okunamadı".into(),
        };
    };

    let mut lines: Vec<_> = content
        .lines()
        .filter(|l| !l.contains(domain))
        .map(|s| s.to_string())
        .collect();
    lines.push(format!("{} {}", ip, domain));

    if fs::write(path(), lines.join("\n")).is_err() {
        return MethodOutcome {
            success: false,
            detail: "Hosts yazılamadı".into(),
        };
    }

    MethodOutcome {
        success: true,
        detail: format!("Hosts: {} → {}", domain, ip),
    }
}

pub fn revert() {
    // Hosts temizliği opsiyonel
}
