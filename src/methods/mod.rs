pub mod dns;
pub mod doh;
pub mod hosts;
pub mod proxy;
pub mod sni;
pub mod tcp;

pub struct MethodOutcome {
    pub success: bool,
    pub detail: String,
}

pub struct MethodDef {
    pub id: &'static str,
    pub name: &'static str,
    pub run: fn(&str) -> MethodOutcome,
}

#[derive(Debug, Clone)]
pub struct AppliedChange {
    pub method: String,
    pub detail: String,
}

pub const ALL_METHODS: &[MethodDef] = &[
    MethodDef {
        id: "dns",
        name: "DNS Değiştir (Cloudflare)",
        run: dns::run,
    },
    MethodDef {
        id: "doh",
        name: "DoH ile Çöz (Cloudflare)",
        run: doh::run,
    },
    MethodDef {
        id: "hosts",
        name: "Hosts Dosyası Güncelle",
        run: hosts::run,
    },
    MethodDef {
        id: "sni",
        name: "SNI Parçalama (DPI Bypass)",
        run: sni::run,
    },
    MethodDef {
        id: "tcp",
        name: "TCP Split (GoodbyeDPI)",
        run: tcp::run,
    },
    MethodDef {
        id: "proxy",
        name: "Proxy Tespit",
        run: proxy::run,
    },
];

pub fn revert_all() {
    dns::revert();
    hosts::revert();
}
