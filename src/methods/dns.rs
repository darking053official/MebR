use super::MethodOutcome;
use winreg::enums::*;
use winreg::RegKey;

fn active_guid() -> Option<String> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let net = hklm
        .open_subkey(
            r"SYSTEM\CurrentControlSet\Control\Network\{4D36E972-E325-11CE-BFC1-08002BE10318}",
        )
        .ok()?;
    for guid in net.enum_keys().filter_map(|k| k.ok()) {
        if let Ok(conn) = net.open_subkey(format!(r"{}\Connection", guid)) {
            let name: String = conn.get_value("Name").unwrap_or_default();
            if name.contains("Wi-Fi") || name.contains("Ethernet") {
                return Some(guid);
            }
        }
    }
    None
}

pub fn run(domain: &str) -> MethodOutcome {
    let Some(guid) = active_guid() else {
        return MethodOutcome {
            success: false,
            detail: "Aktif adaptör bulunamadı".into(),
        };
    };

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let Ok(iface) = hklm.open_subkey_with_flags(
        format!(
            r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\{}",
            guid
        ),
        KEY_WRITE,
    ) else {
        return MethodOutcome {
            success: false,
            detail: "Registry açılamadı".into(),
        };
    };

    let _ = iface.set_value("NameServer", &"1.1.1.1,8.8.8.8");
    let _ = iface.set_value("EnableDHCP", &0u32);

    let _ = std::process::Command::new("ipconfig")
        .arg("/flushdns")
        .output();

    if let Ok(out) = std::process::Command::new("nslookup")
        .args([domain, "1.1.1.1"])
        .output()
    {
        let s = String::from_utf8_lossy(&out.stdout);
        if !s.contains("***") && s.contains("Address") {
            return MethodOutcome {
                success: true,
                detail: "DNS 1.1.1.1 / 8.8.8.8 ile çözüldü".into(),
            };
        }
    }

    MethodOutcome {
        success: false,
        detail: "DNS değişti ama çözümleme başarısız".into(),
    }
}

pub fn revert() {
    if let Some(guid) = active_guid() {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        if let Ok(iface) = hklm.open_subkey_with_flags(
            format!(
                r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\{}",
                guid
            ),
            KEY_WRITE,
        ) {
            let _ = iface.set_value("NameServer", &"");
            let _ = iface.set_value("EnableDHCP", &1u32);
            let _ = std::process::Command::new("ipconfig")
                .arg("/flushdns")
                .output();
        }
    }
}
