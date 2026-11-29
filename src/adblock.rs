use url::Url;

/// Built-in lightweight domain suffix list for common ad & tracker networks.
const AD_TRACKER_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "google-analytics.com",
    "googletagmanager.com",
    "googletagservices.com",
    "adservice.google.com",
    "pagead2.googlesyndication.com",
    "connect.facebook.net",
    "pixel.facebook.com",
    "analytics.twitter.com",
    "ads-twitter.com",
    "ads.linkedin.com",
    "px.ads.linkedin.com",
    "scorecardresearch.com",
    "taboola.com",
    "outbrain.com",
    "criteo.com",
    "criteo.net",
    "pubmatic.com",
    "rubiconproject.com",
    "quantserve.com",
    "hotjar.com",
    "mixpanel.com",
    "amplitude.com",
    "segment.io",
    "segment.com",
    "omtrdc.net",
    "moatads.com",
    "amazon-adsystem.com",
    "adnxs.com",
    "openx.net",
    "casalemedia.com",
    "adsrvr.org",
    "demdex.net",
    "krxd.net",
    "chartbeat.com",
    "newrelic.com",
    "clarity.ms",
    "bat.bing.com",
    "mc.yandex.ru",
    "tiktok.com/i18n/pixel",
    "sentry.io",
    "popads.net",
    "popcash.net",
    "propellerads.com",
    "adsterra.com",
    "effectivegatecpm.com",
    "onclickalgo.com",
    "exoclick.com",
    "trafficjunky.net",
    "juicyads.com",
    "mgid.com",
    "revcontent.com",
    "monetag.com",
    "interlinecustomr.com",
    "tsyndicate.com",
];

/// Path fragments commonly used for ad/tracking scripts & pixels.
const AD_PATH_TOKENS: &[&str] = &[
    "/pagead/",
    "/doubleclick/",
    "/ads.js",
    "/adservice/",
    "/fbevents.js",
    "/gtag/js",
    "/analytics.js",
    "/ga.js",
];

/// Returns `true` if `url_str` matches a known ad or tracker domain/path pattern.
#[must_use]
pub fn is_ad_or_tracker(url_str: &str) -> bool {
    let Ok(parsed) = Url::parse(url_str) else {
        return false;
    };
    let scheme = parsed.scheme();
    if scheme != "http" && scheme != "https" {
        return false;
    }
    let host = parsed.host_str().unwrap_or_default().to_ascii_lowercase();
    if host == "localhost" || host == "127.0.0.1" || host == "::1" {
        return false;
    }

    for blocked in AD_TRACKER_DOMAINS {
        if let Some((dom, path_prefix)) = blocked.split_once('/') {
            if host_matches_domain(&host, dom)
                && parsed
                    .path()
                    .to_ascii_lowercase()
                    .contains(&format!("/{path_prefix}"))
            {
                return true;
            }
        } else if host_matches_domain(&host, blocked) {
            return true;
        }
    }

    let path_lower = parsed.path().to_ascii_lowercase();
    AD_PATH_TOKENS.iter().any(|tok| path_lower.contains(tok))
}

fn host_matches_domain(host: &str, domain: &str) -> bool {
    host == domain
        || (host.len() > domain.len()
            && host.ends_with(domain)
            && host.as_bytes()[host.len() - domain.len() - 1] == b'.')
}

/// If `https_only` is enabled and `url_str` is an external `http://` URL (not localhost/loopback),
/// returns the upgraded `https://` URL string.
#[must_use]
pub fn upgrade_https_if_needed(url_str: &str, https_only: bool) -> Option<String> {
    if !https_only {
        return None;
    }
    let mut parsed = Url::parse(url_str).ok()?;
    if parsed.scheme() != "http" {
        return None;
    }
    let host = parsed.host_str()?.to_ascii_lowercase();
    if host == "localhost"
        || host == "127.0.0.1"
        || host == "::1"
        || host == "[::1]"
        || std::path::Path::new(&host)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("local"))
    {
        return None;
    }
    parsed.set_scheme("https").ok()?;
    Some(parsed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_known_ad_and_tracker_domains_and_paths() {
        assert!(is_ad_or_tracker("https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js"));
        assert!(is_ad_or_tracker("https://www.google-analytics.com/analytics.js"));
        assert!(is_ad_or_tracker("https://example.org/ads.js"));
        assert!(!is_ad_or_tracker("https://example.org/article"));
        assert!(!is_ad_or_tracker("http://127.0.0.1:8080/ads.js"));
    }

    #[test]
    fn upgrades_external_http_to_https_when_enabled() {
        assert_eq!(
            upgrade_https_if_needed("http://example.com/path?a=1", true).as_deref(),
            Some("https://example.com/path?a=1")
        );
        assert_eq!(
            upgrade_https_if_needed("http://127.0.0.1:8080/test", true),
            None
        );
        assert_eq!(
            upgrade_https_if_needed("http://localhost:3000/", true),
            None
        );
        assert_eq!(
            upgrade_https_if_needed("http://example.com/", false),
            None
        );
    }
}
