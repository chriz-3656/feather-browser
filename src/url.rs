use crate::settings::SearchEngine;
use std::fmt;
use std::net::Ipv4Addr;
use url::Url;

/// Errors returned when normalizing user address-bar input into a URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UrlError {
    /// Input was empty or whitespace-only.
    Empty,
    /// Input could not be parsed as a valid URL.
    InvalidUrl(String),
}

impl fmt::Display for UrlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "URL input cannot be empty"),
            Self::InvalidUrl(reason) => write!(f, "invalid URL: {reason}"),
        }
    }
}

impl std::error::Error for UrlError {}

/// Normalize address-bar input into a navigable [`Url`] using `DuckDuckGo` as the default search fallback.
///
/// # Errors
///
/// Returns [`UrlError::Empty`] if the input is blank, or [`UrlError::InvalidUrl`] if URL parsing fails.
pub fn normalize(input: &str) -> Result<Url, UrlError> {
    normalize_with_engine(input, SearchEngine::DuckDuckGo)
}

/// Normalize address-bar input into a navigable [`Url`] using `search_engine` for search fallback.
///
/// # Errors
///
/// Returns [`UrlError::Empty`] if the input is blank, or [`UrlError::InvalidUrl`] if URL parsing fails.
pub fn normalize_with_engine(input: &str, search_engine: SearchEngine) -> Result<Url, UrlError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(UrlError::Empty);
    }

    if has_explicit_scheme(trimmed) {
        return Url::parse(trimmed).map_err(|err| UrlError::InvalidUrl(err.to_string()));
    }

    if !trimmed.chars().any(char::is_whitespace) {
        if let Some(scheme) = bare_host_scheme(trimmed) {
            let candidate = format!("{scheme}{trimmed}");
            return Url::parse(&candidate).map_err(|err| UrlError::InvalidUrl(err.to_string()));
        }
    }

    search_engine.search_url(trimmed)
}

fn has_explicit_scheme(input: &str) -> bool {
    if input.contains("://") {
        return true;
    }
    let lower = input.to_ascii_lowercase();
    lower.starts_with("about:")
        || lower.starts_with("data:")
        || lower.starts_with("blob:")
        || lower.starts_with("mailto:")
}

fn bare_host_scheme(input: &str) -> Option<&'static str> {
    let authority = input.split(['/', '?', '#']).next()?;
    if authority.is_empty() || authority.contains('@') {
        return None;
    }

    let host = match authority.rsplit_once(':') {
        Some((h, port_str)) if !port_str.is_empty() => {
            if port_str.parse::<u16>().is_err() {
                return None;
            }
            h
        }
        None => authority,
        Some(_) => return None,
    };

    if host.eq_ignore_ascii_case("localhost") || host.parse::<Ipv4Addr>().is_ok() {
        return Some("http://");
    }

    if is_valid_domain(host) {
        return Some("https://");
    }

    None
}

fn is_valid_domain(host: &str) -> bool {
    if !host.contains('.') || host.len() > 253 {
        return false;
    }

    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() < 2 {
        return false;
    }

    for label in &labels {
        if label.is_empty() || label.len() > 63 {
            return false;
        }
        if label.starts_with('-') || label.ends_with('-') {
            return false;
        }
        if !label
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return false;
        }
    }

    let tld = labels[labels.len() - 1];
    tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bare_host() {
        let url = normalize("example.com").expect("bare host should parse");
        assert_eq!(url.as_str(), "https://example.com/");
    }

    #[test]
    fn full_url() {
        let url = normalize("https://example.com/hello").expect("full url should parse");
        assert_eq!(url.as_str(), "https://example.com/hello");
    }

    #[test]
    fn with_path() {
        let url = normalize("example.com/docs/intro").expect("host with path should parse");
        assert_eq!(url.as_str(), "https://example.com/docs/intro");
    }

    #[test]
    fn with_query() {
        let url = normalize("example.com/search?q=feather&lang=en")
            .expect("host with query should parse");
        assert_eq!(url.as_str(), "https://example.com/search?q=feather&lang=en");
    }

    #[test]
    fn with_space() {
        let url = normalize("rust programming").expect("search query should parse");
        assert_eq!(url.as_str(), "https://duckduckgo.com/?q=rust+programming");
    }

    #[test]
    fn empty() {
        assert_eq!(normalize(""), Err(UrlError::Empty));
        assert_eq!(normalize("   \t\n "), Err(UrlError::Empty));
    }

    #[test]
    fn invalid_tld() {
        let numeric = normalize("foo.123").expect("numeric TLD should fall back to search");
        assert_eq!(numeric.as_str(), "https://duckduckgo.com/?q=foo.123");

        let single_char = normalize("foo.x").expect("single-char TLD should fall back to search");
        assert_eq!(single_char.as_str(), "https://duckduckgo.com/?q=foo.x");

        let bad_chars = normalize("foo.bar!").expect("invalid TLD chars should fall back to search");
        assert_eq!(bad_chars.as_str(), "https://duckduckgo.com/?q=foo.bar%21");
    }

    #[test]
    fn localhost() {
        let plain = normalize("localhost").expect("localhost should parse");
        assert_eq!(plain.as_str(), "http://localhost/");

        let with_port = normalize("localhost:8080/api").expect("localhost with port should parse");
        assert_eq!(with_port.as_str(), "http://localhost:8080/api");
    }
}
