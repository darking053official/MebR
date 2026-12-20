use super::MethodOutcome;
use serde::Deserialize;

#[derive(Deserialize)]
struct DohResp {
    #[serde(rename = "Answer")]
    answer: Option<Vec<DohAnswer>>,
}

#[derive(Deserialize)]
struct DohAnswer {
    #[serde(rename = "type")]
    rtype: u16,
    data: String,
}

pub fn run(domain: &str) -> MethodOutcome {
    let url = format!(
        "https://cloudflare-dns.com/dns-query?name={}&type=A",
        domain
    );

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build();

    let Ok(client) = client else {
        return MethodOutcome {
            success: false,
            detail: "HTTP istemci kurulamadı".into(),
        };
    };

    let resp = client
        .get(&url)
        .header("accept", "application/dns-json")
        .send()
        .and_then(|r| r.json::<DohResp>());

    match resp {
        Ok(r) => {
            let ips: Vec<_> = r
                .answer
                .unwrap_or_default()
                .into_iter()
                .filter(|a| a.rtype == 1)
                .map(|a| a.data)
                .collect();
            if ips.is_empty() {
                MethodOutcome {
                    success: false,
                    detail: "IP bulunamadı".into(),
                }
            } else {
                MethodOutcome {
                    success: true,
                    detail: format!("DoH: {}", ips.join(", ")),
                }
            }
        }
        Err(e) => MethodOutcome {
            success: false,
            detail: format!("Hata: {}", e),
        },
    }
}
