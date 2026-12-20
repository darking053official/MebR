use super::MethodOutcome;
use winreg::enums::*;
use winreg::RegKey;

pub fn run(_domain: &str) -> MethodOutcome {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(k) = hkcu
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Internet Settings")
    else {
        return MethodOutcome {
            success: false,
            detail: "Registry okunamadı".into(),
        };
    };

    let enabled: u32 = k.get_value("ProxyEnable").unwrap_or(0);
    if enabled == 0 {
        return MethodOutcome {
            success: false,
            detail: "Sistem proxy'si kapalı".into(),
        };
    }
    let server: String = k.get_value("ProxyServer").unwrap_or_default();
    MethodOutcome {
        success: true,
        detail: format!("Proxy aktif: {}", server),
    }
}
