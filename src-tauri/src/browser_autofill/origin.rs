use std::net::IpAddr;

use anyhow::{Result, ensure};
use url::Url;

/// Нормализованный origin вкладки браузера.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserOrigin {
    scheme: String,
    host: String,
    port: u16,
    canonical: String,
}

impl BrowserOrigin {
    /// Возвращаем нормализованные компоненты origin без исходного URL.
    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn scheme(&self) -> &str {
        &self.scheme
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// Каноническая сериализация origin без завершающего слеша.
    pub fn canonical_value(&self) -> &str {
        &self.canonical
    }
}

/// HTTP разрешён только для loopback-разработки.
fn is_loopback_host(host: &str) -> bool {
    if host.eq_ignore_ascii_case("localhost") {
        return true;
    }

    let normalized = host
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
        .unwrap_or(host);

    normalized
        .parse::<IpAddr>()
        .map(|address| address.is_loopback())
        .unwrap_or(false)
}

fn validate_transport(url: &Url) -> Result<()> {
    let host = url
        .host_str()
        .ok_or_else(|| anyhow::anyhow!("В URL отсутствует hostname"))?;

    match url.scheme() {
        "https" => Ok(()),
        "http" => {
            ensure!(
                is_loopback_host(host),
                "Autofill разрешён только через HTTPS; HTTP допускается только для localhost"
            );
            Ok(())
        }
        _ => anyhow::bail!("Autofill поддерживает только HTTPS и локальный HTTP"),
    }
}

/// Разбираем origin, полученный от браузера. Путь, query и fragment запрещены.
pub fn parse_browser_origin(value: &str) -> Result<BrowserOrigin> {
    ensure!(!value.is_empty(), "Origin не может быть пустым");
    ensure!(value.len() <= 2048, "Origin слишком длинный");

    let url = Url::parse(value).map_err(|error| anyhow::anyhow!("Некорректный origin: {error}"))?;

    ensure!(
        url.username().is_empty() && url.password().is_none(),
        "Origin не должен содержать учётные данные"
    );
    ensure!(
        url.path() == "/" && url.query().is_none() && url.fragment().is_none(),
        "Ожидается origin без пути, query и fragment"
    );
    validate_transport(&url)?;

    let host = url
        .host_str()
        .ok_or_else(|| anyhow::anyhow!("В origin отсутствует hostname"))?
        .to_ascii_lowercase();
    let port = url
        .port_or_known_default()
        .ok_or_else(|| anyhow::anyhow!("Не удалось определить порт origin"))?;

    Ok(BrowserOrigin {
        scheme: url.scheme().to_owned(),
        host,
        port,
        canonical: url.origin().ascii_serialization(),
    })
}

/// Сопоставляем URL записи с origin вкладки по точным hostname, схеме и порту.
/// Совпадение по суффиксу запрещено: поддомен злоумышленника не пройдёт проверку.
pub fn website_matches_origin(website: &str, origin: &BrowserOrigin) -> bool {
    if website.is_empty() || website.len() > 4096 {
        return false;
    }

    let Ok(url) = Url::parse(website) else {
        return false;
    };

    if !url.username().is_empty() || url.password().is_some() {
        return false;
    }

    if validate_transport(&url).is_err() {
        return false;
    }

    let Some(host) = url.host_str() else {
        return false;
    };
    let Some(port) = url.port_or_known_default() else {
        return false;
    };

    url.scheme() == origin.scheme && host.eq_ignore_ascii_case(&origin.host) && port == origin.port
}

#[cfg(test)]
mod tests {
    use super::{parse_browser_origin, website_matches_origin};

    #[test]
    fn matches_exact_https_origin_even_when_website_has_a_path() {
        let origin = parse_browser_origin("https://example.com").expect("valid origin");
        assert!(website_matches_origin(
            "https://example.com/login?from=vault",
            &origin
        ));
    }

    #[test]
    fn rejects_lookalike_and_parent_domains() {
        let origin = parse_browser_origin("https://example.com").expect("valid origin");
        assert!(!website_matches_origin(
            "https://example.com.attacker.test",
            &origin
        ));
        assert!(!website_matches_origin("https://sub.example.com", &origin));
    }

    #[test]
    fn rejects_scheme_and_port_mismatches() {
        let origin = parse_browser_origin("https://example.com").expect("valid origin");
        assert!(!website_matches_origin("http://example.com", &origin));
        assert!(!website_matches_origin("https://example.com:8443", &origin));
    }

    #[test]
    fn rejects_credentials_embedded_in_origin_or_website() {
        assert!(parse_browser_origin("https://user:pass@example.com").is_err());

        let origin = parse_browser_origin("https://example.com").expect("valid origin");
        assert!(!website_matches_origin(
            "https://user@example.com/login",
            &origin
        ));
    }

    #[test]
    fn rejects_non_loopback_http_origins() {
        assert!(parse_browser_origin("http://example.com").is_err());
        assert!(parse_browser_origin("http://192.0.2.10").is_err());
    }

    #[test]
    fn allows_http_only_for_loopback_development() {
        assert!(parse_browser_origin("http://localhost:3000").is_ok());
        assert!(parse_browser_origin("http://127.0.0.1:1420").is_ok());
        assert!(parse_browser_origin("http://[::1]:1420").is_ok());
    }

    #[test]
    fn rejects_non_origin_urls() {
        assert!(parse_browser_origin("https://example.com/login").is_err());
        assert!(parse_browser_origin("https://example.com?next=/login").is_err());
        assert!(parse_browser_origin("https://example.com#section").is_err());
        assert!(parse_browser_origin("javascript:alert(1)").is_err());
    }

    #[test]
    fn normalizes_hostname_case() {
        let origin = parse_browser_origin("https://EXAMPLE.COM").expect("valid origin");
        assert!(website_matches_origin("https://example.com/", &origin));
    }
}
