use sha2::{Digest, Sha256};
use std::collections::HashSet;
use url::Url;

const TRACKING_PARAMS: &[&str] = &[
    "utm_source",
    "utm_medium",
    "utm_campaign",
    "utm_term",
    "utm_content",
    "fbclid",
    "gclid",
    "ref",
    "source",
    "mc_cid",
    "mc_eid",
];

pub fn canonicalize_url(raw: &str) -> String {
    let Ok(mut parsed) = Url::parse(raw.trim()) else {
        return raw.trim().to_lowercase();
    };
    parsed.set_fragment(None);
    if let Some(host) = parsed.host_str() {
        let lower = host.to_lowercase();
        let stripped = lower.strip_prefix("www.").unwrap_or(&lower).to_string();
        let _ = parsed.set_host(Some(&stripped));
    }
    let filtered: Vec<(String, String)> = parsed
        .query_pairs()
        .filter(|(k, _)| !TRACKING_PARAMS.contains(&k.to_lowercase().as_str()))
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    if filtered.is_empty() {
        parsed.set_query(None);
    } else {
        let mut pairs = parsed.query_pairs_mut();
        pairs.clear();
        for (k, v) in filtered {
            pairs.append_pair(&k, &v);
        }
    }
    let mut s = parsed.to_string();
    if s.ends_with('/') && parsed.path().len() > 1 {
        s.pop();
    }
    s
}

pub fn url_hash(canonical: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(canonical.as_bytes());
    let result = hasher.finalize();
    result.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn normalize_title(title: &str) -> String {
    let mut out = String::with_capacity(title.len());
    let mut prev_space = true;
    for ch in title.chars() {
        if ch.is_alphanumeric() {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
            prev_space = false;
        } else if !prev_space {
            out.push(' ');
            prev_space = true;
        }
    }
    out.trim().to_string()
}

pub fn title_similarity(norm_a: &str, norm_b: &str) -> f64 {
    if norm_a == norm_b && !norm_a.is_empty() {
        return 1.0;
    }
    let tokens_a: HashSet<&str> = norm_a.split_whitespace().filter(|w| w.chars().count() >= 3).collect();
    let tokens_b: HashSet<&str> = norm_b.split_whitespace().filter(|w| w.chars().count() >= 3).collect();
    if tokens_a.is_empty() || tokens_b.is_empty() {
        return 0.0;
    }
    let intersection = tokens_a.intersection(&tokens_b).count();
    let union = tokens_a.union(&tokens_b).count();
    if union == 0 {
        0.0
    } else {
        intersection as f64 / union as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonicalizes_tracking_params_and_www() {
        let a = canonicalize_url("https://www.Example.com/post/rust-2026/?utm_source=hn&ref=top#comments");
        let b = canonicalize_url("https://example.com/post/rust-2026");
        assert_eq!(a, b);
        assert_eq!(url_hash(&a), url_hash(&b));
    }

    #[test]
    fn detects_similar_titles_across_sources() {
        let a = normalize_title("OpenAI Releases New Reasoning Model for Developers");
        let b = normalize_title("OpenAI releases new reasoning model for developers!");
        assert!(title_similarity(&a, &b) >= 0.78);

        let c = normalize_title("Linux Kernel 6.14 Adds New Scheduler Improvements");
        assert!(title_similarity(&a, &c) < 0.3);
    }
}
