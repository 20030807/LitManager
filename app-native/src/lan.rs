use local_ip_address::list_afinet_netifas;
use qrcode::render::svg;
use qrcode::QrCode;
use serde::Serialize;
use std::net::IpAddr;

#[derive(Debug, Clone, Serialize)]
pub struct NetworkInterface {
    pub name: String,
    pub ip: String,
    pub is_preferred: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct LanInfo {
    pub enabled: bool,
    pub port: u16,
    pub active_ip: String,
    pub url: String,
    pub qr_svg: String,
    pub pin_enabled: bool,
    pub pin: String,
    pub interfaces: Vec<NetworkInterface>,
}

fn is_virtual_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    [
        "vethernet",
        "vmware",
        "virtualbox",
        "hyper-v",
        "wsl",
        "docker",
        "bluetooth",
        "loopback",
        "pseudo",
        "teredo",
        "isatap",
        "vbox",
        "npcap",
    ]
    .iter()
    .any(|k| lower.contains(k))
}

fn ip_score(name: &str, ip: &str) -> i32 {
    let mut score = 0;
    if ip.starts_with("192.168.") {
        score += 300;
    } else if ip.starts_with("10.") {
        score += 200;
    } else if ip.starts_with("172.") {
        if let Some(second) = ip.split('.').nth(1).and_then(|s| s.parse::<u8>().ok()) {
            if (16..=31).contains(&second) {
                score += 180;
            }
        }
    } else {
        score += 10;
    }

    let lower = name.to_lowercase();
    if lower.contains("wi-fi") || lower.contains("wifi") || lower.contains("wlan") || lower.contains("无线") {
        score += 60;
    } else if lower.contains("ethernet") || lower.contains("以太网") {
        score += 40;
    }

    if is_virtual_name(name) {
        score -= 250;
    }
    if lower.contains("clash") || lower.contains("meta") || lower.contains("tun") || lower.contains("tap") {
        score -= 200;
    }
    score
}

pub fn list_lan_interfaces() -> Vec<NetworkInterface> {
    let mut items: Vec<(i32, NetworkInterface)> = Vec::new();
    let mut seen = std::collections::HashSet::new();

    if let Ok(ifaces) = list_afinet_netifas() {
        for (name, ip) in ifaces {
            if let IpAddr::V4(v4) = ip {
                if v4.is_loopback() || v4.is_link_local() || v4.is_unspecified() {
                    continue;
                }
                let ip_str = v4.to_string();
                if seen.insert(ip_str.clone()) {
                    let s = ip_score(&name, &ip_str);
                    items.push((
                        s,
                        NetworkInterface {
                            name,
                            ip: ip_str,
                            is_preferred: false,
                        },
                    ));
                }
            }
        }
    }

    items.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.ip.cmp(&b.1.ip)));
    let mut out: Vec<NetworkInterface> = items.into_iter().map(|(_, iface)| iface).collect();
    if let Some(first) = out.first_mut() {
        first.is_preferred = true;
    }
    out
}

pub fn generate_qr_rgba(content: &str, scale: usize) -> Option<(usize, usize, Vec<u8>)> {
    let code = QrCode::new(content.as_bytes()).ok()?;
    let quiet = 4usize;
    let width = code.width();
    let total = width + quiet * 2;
    let px_size = total * scale;
    let mut buf = vec![255u8; px_size * px_size * 4];

    for y in 0..width {
        for x in 0..width {
            if code[(x, y)] == qrcode::Color::Dark {
                for dy in 0..scale {
                    let py = (y + quiet) * scale + dy;
                    for dx in 0..scale {
                        let px = (x + quiet) * scale + dx;
                        let idx = (py * px_size + px) * 4;
                        buf[idx] = 15;
                        buf[idx + 1] = 23;
                        buf[idx + 2] = 42;
                        buf[idx + 3] = 255;
                    }
                }
            }
        }
    }

    Some((px_size, px_size, buf))
}

pub fn generate_qr_svg(content: &str) -> Result<String, String> {
    let code = QrCode::new(content.as_bytes()).map_err(|e| e.to_string())?;
    let image = code
        .render::<svg::Color>()
        .min_dimensions(240, 240)
        .quiet_zone(true)
        .dark_color(svg::Color("#0f172a"))
        .light_color(svg::Color("#ffffff"))
        .build();
    Ok(image)
}

pub fn build_lan_info(
    enabled: bool,
    port: u16,
    preferred_ip: &str,
    pin_enabled: bool,
    pin: &str,
) -> LanInfo {
    let interfaces = list_lan_interfaces();
    let active_ip = if !preferred_ip.is_empty() && interfaces.iter().any(|i| i.ip == preferred_ip) {
        preferred_ip.to_string()
    } else {
        interfaces
            .first()
            .map(|i| i.ip.clone())
            .unwrap_or_else(|| "127.0.0.1".to_string())
    };

    let url = format!("http://{}:{}", active_ip, port);
    let qr_svg = generate_qr_svg(&url).unwrap_or_default();

    LanInfo {
        enabled,
        port,
        active_ip,
        url,
        qr_svg,
        pin_enabled,
        pin: pin.to_string(),
        interfaces,
    }
}
