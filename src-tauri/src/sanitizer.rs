use std::net::IpAddr;
use url::{Host, Url};

/// Strip all HTML tags/scripts/styles and decode HTML entities into safe plain text.
pub fn sanitize_plain_text(raw: &str, max_chars: usize) -> String {
    if raw.trim().is_empty() {
        return String::new();
    }
    let stripped = ammonia::Builder::empty().clean(raw).to_string();
    let decoded = html_escape::decode_html_entities(&stripped).to_string();
    let normalized = decoded.split_whitespace().collect::<Vec<_>>().join(" ");
    if max_chars == 0 || normalized.chars().count() <= max_chars {
        return normalized;
    }
    let mut out: String = normalized.chars().take(max_chars.saturating_sub(1)).collect();
    if let Some(last_space) = out.rfind(' ') {
        if last_space > max_chars / 2 {
            out.truncate(last_space);
        }
    }
    out.push('…');
    out
}

/// Strictly allow only http:// and https:// URLs for opening in the user's browser.
pub fn validate_external_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("URL boş olamaz.".to_string());
    }
    if trimmed.len() > 2048 {
        return Err("URL çok uzun.".to_string());
    }
    let parsed = Url::parse(trimmed).map_err(|_| "Geçersiz URL formatı.".to_string())?;
    match parsed.scheme() {
        "http" | "https" => {
            if parsed.host_str().is_none() {
                return Err("URL bir alan adı içermelidir.".to_string());
            }
            if !parsed.username().is_empty() || parsed.password().is_some() {
                return Err("URL kimlik bilgisi içeremez.".to_string());
            }
            Ok(parsed.to_string())
        }
        other => Err(format!("İzin verilmeyen URL protokolü: {other}")),
    }
}

/// Validate a URL intended for server-side/background HTTP fetching (SSRF protection).
/// Blocks localhost, .local/.internal domains, loopback, private, link-local, and unspecified IPs.
pub fn validate_feed_url(raw: &str) -> Result<String, String> {
    let validated = validate_external_url(raw)?;
    let parsed = Url::parse(&validated).map_err(|_| "Geçersiz URL formatı.".to_string())?;
    check_public_host(&parsed)?;
    Ok(validated)
}

pub fn check_public_host(parsed: &Url) -> Result<(), String> {
    match parsed.host() {
        Some(Host::Domain(domain)) => {
            let d = domain.trim_end_matches('.').to_lowercase();
            if d == "localhost"
                || d.ends_with(".localhost")
                || d.ends_with(".local")
                || d.ends_with(".internal")
                || d.ends_with(".lan")
            {
                return Err("Yerel ağ veya localhost adreslerine izin verilmez.".to_string());
            }
            Ok(())
        }
        Some(Host::Ipv4(ip)) => {
            if is_disallowed_ip(IpAddr::V4(ip)) {
                return Err("Özel veya yerel IP adreslerine izin verilmez.".to_string());
            }
            Ok(())
        }
        Some(Host::Ipv6(ip)) => {
            if is_disallowed_ip(IpAddr::V6(ip)) {
                return Err("Özel veya yerel IPv6 adreslerine izin verilmez.".to_string());
            }
            Ok(())
        }
        None => Err("URL geçerli bir alan adı içermelidir.".to_string()),
    }
}

fn is_disallowed_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_unspecified()
                || v4.is_multicast()
                || (v4.octets()[0] == 100 && (v4.octets()[1] & 0b1100_0000) == 64) // CGNAT 100.64.0.0/10
        }
        IpAddr::V6(v6) => {
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (v6.segments()[0] & 0xfe00) == 0xfc00 // Unique local fc00::/7
                || (v6.segments()[0] & 0xffc0) == 0xfe80 // Link-local fe80::/10
                || v6.to_ipv4_mapped().map(|v4| is_disallowed_ip(IpAddr::V4(v4))).unwrap_or(false)
        }
    }
}

/// Escape text safely for XML templates (e.g., Windows Toast XML).
pub fn escape_xml(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if c.is_control() && c != '\n' && c != '\r' && c != '\t' => {}
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_xss_and_decodes_entities() {
        let input = r#"<p>Hello <b>World</b> &amp; <script>alert('xss')</script><img src=x onerror=alert(1)> Rust!</p>"#;
        let clean = sanitize_plain_text(input, 200);
        assert_eq!(clean, "Hello World & Rust!");
        assert!(!clean.contains("script"));
        assert!(!clean.contains("onerror"));
    }

    #[test]
    fn enforces_http_https_only() {
        assert!(validate_external_url("https://github.blog/2026-01-01-test").is_ok());
        assert!(validate_external_url("http://example.com/feed").is_ok());
        assert!(validate_external_url("javascript:alert(1)").is_err());
        assert!(validate_external_url("file:///C:/Windows/System32/cmd.exe").is_err());
        assert!(validate_external_url("data:text/html,<script>alert(1)</script>").is_err());
        assert!(validate_external_url("https://user:pass@example.com/feed").is_err());
    }

    #[test]
    fn blocks_ssrf_local_and_private_hosts() {
        assert!(validate_feed_url("https://github.blog/feed/").is_ok());
        assert!(validate_feed_url("http://127.0.0.1:8080/secret").is_err());
        assert!(validate_feed_url("http://localhost/admin").is_err());
        assert!(validate_feed_url("http://169.254.169.254/latest/meta-data/").is_err());
        assert!(validate_feed_url("http://192.168.1.1/rss").is_err());
        assert!(validate_feed_url("http://10.0.0.5/rss").is_err());
        assert!(validate_feed_url("http://[::1]/rss").is_err());
        assert!(validate_feed_url("http://service.internal/feed").is_err());
    }
}
