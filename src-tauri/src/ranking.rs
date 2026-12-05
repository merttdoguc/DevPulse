use chrono::Utc;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

use crate::db::{ArticleRecord, Interest, SourceRecord, UserPreferences};

#[derive(Debug, Clone, Serialize)]
pub struct RankedArticle {
    #[serde(flatten)]
    pub article: ArticleRecord,
    pub score: f64,
    pub match_reasons: Vec<String>,
}

pub struct RankingContext<'a> {
    pub prefs: &'a UserPreferences,
    pub interests: &'a [Interest],
    pub hidden_categories: &'a [String],
    pub followed_technologies: &'a [String],
    pub custom_keywords: &'a [String],
    pub sources: &'a [SourceRecord],
}

pub fn rank_articles(
    articles: Vec<ArticleRecord>,
    ctx: &RankingContext<'_>,
    personalized_only: bool,
) -> Vec<RankedArticle> {
    let now = Utc::now().timestamp();
    let hidden_set: HashSet<&str> = ctx.hidden_categories.iter().map(|s| s.as_str()).collect();
    let interest_map: HashMap<&str, &str> = ctx
        .interests
        .iter()
        .filter(|i| i.enabled)
        .map(|i| (i.category_id.as_str(), i.priority.as_str()))
        .collect();
    let source_pref: HashMap<&str, &str> = ctx
        .sources
        .iter()
        .map(|s| (s.id.as_str(), s.preference.as_str()))
        .collect();

    let techs_lower: Vec<String> = ctx
        .followed_technologies
        .iter()
        .map(|t| t.trim().to_lowercase())
        .filter(|t| !t.is_empty())
        .collect();
    let kws_lower: Vec<String> = ctx
        .custom_keywords
        .iter()
        .map(|k| k.trim().to_lowercase())
        .filter(|k| !k.is_empty())
        .collect();

    let mut ranked: Vec<RankedArticle> = Vec::with_capacity(articles.len());

    for art in articles {
        // Excluded source filter applies in both modes
        if source_pref.get(art.source_id.as_str()) == Some(&"excluded") {
            continue;
        }

        // Content language filter
        if ctx.prefs.content_language != "both" && art.language != ctx.prefs.content_language {
            continue;
        }

        // Hidden categories filter (in personalized mode, hide any article tagged with a hidden category)
        if personalized_only && art.categories.iter().any(|c| hidden_set.contains(c.as_str())) {
            continue;
        }

        let mut score = 0.0f64;
        let mut reasons: Vec<String> = Vec::new();

        // 1. Interest priority match
        let mut best_cat_score = 0.0f64;
        let mut extra_cat_count = 0usize;
        for cat in &art.categories {
            if let Some(&prio) = interest_map.get(cat.as_str()) {
                let w = match prio {
                    "high" => 40.0,
                    "medium" => 25.0,
                    _ => 12.0,
                };
                if w > best_cat_score {
                    if best_cat_score > 0.0 {
                        extra_cat_count += 1;
                    }
                    best_cat_score = w;
                } else {
                    extra_cat_count += 1;
                }
                if reasons.len() < 3 {
                    reasons.push(format!("cat:{cat}"));
                }
            }
        }
        score += best_cat_score + ((extra_cat_count as f64) * 8.0).min(24.0);

        // Prepare lowercased text once
        let title_l = art.title.to_lowercase();
        let body_l = format!(
            "{} {}",
            art.summary.as_deref().unwrap_or("").to_lowercase(),
            art.tags.join(" ").to_lowercase()
        );

        // 2. Followed technologies
        let mut tech_score = 0.0f64;
        for tech in &techs_lower {
            if contains_term(&title_l, tech) {
                tech_score += 22.0;
                if reasons.len() < 4 {
                    reasons.push(format!("tech:{tech}"));
                }
            } else if contains_term(&body_l, tech) {
                tech_score += 10.0;
                if reasons.len() < 4 {
                    reasons.push(format!("tech:{tech}"));
                }
            }
        }
        score += tech_score.min(44.0);

        // 3. Custom keywords
        let mut kw_score = 0.0f64;
        for kw in &kws_lower {
            if title_l.contains(kw.as_str()) {
                kw_score += 25.0;
                if reasons.len() < 4 {
                    reasons.push(format!("kw:{kw}"));
                }
            } else if body_l.contains(kw.as_str()) {
                kw_score += 12.0;
                if reasons.len() < 4 {
                    reasons.push(format!("kw:{kw}"));
                }
            }
        }
        score += kw_score.min(50.0);

        // 4. Followed source boost
        if source_pref.get(art.source_id.as_str()) == Some(&"followed") {
            score += 15.0;
            if reasons.len() < 4 {
                reasons.push("followed_source".to_string());
            }
        }

        // 5. Freshness decay (36h half-decay)
        let age_hours = ((now - art.published_at).max(0) as f64) / 3600.0;
        let freshness = 30.0 * (-age_hours / 36.0).exp();
        score += freshness;

        // 6. Unread tie-breaker
        if !art.is_read {
            score += 3.0;
        }

        ranked.push(RankedArticle {
            article: art,
            score: (score * 100.0).round() / 100.0,
            match_reasons: reasons,
        });
    }

    if personalized_only {
        ranked.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| b.article.published_at.cmp(&a.article.published_at))
                .then_with(|| b.article.id.cmp(&a.article.id))
        });
    } else {
        ranked.sort_by(|a, b| {
            b.article
                .published_at
                .cmp(&a.article.published_at)
                .then_with(|| b.article.id.cmp(&a.article.id))
        });
    }

    ranked
}

fn contains_term(haystack: &str, term: &str) -> bool {
    if term.len() <= 2 {
        // Short terms like "go", "c", "ai" require word boundaries
        haystack
            .split(|c: char| !c.is_alphanumeric() && c != '+' && c != '#')
            .any(|tok| tok == term)
    } else {
        haystack.contains(term)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dedup;

    fn make_article(id: &str, title: &str, cats: Vec<&str>, source_id: &str, age_hours: i64) -> ArticleRecord {
        let now = Utc::now().timestamp();
        ArticleRecord {
            id: id.into(),
            canonical_url: format!("https://example.com/{id}"),
            canonical_url_hash: dedup::url_hash(&format!("https://example.com/{id}")),
            title: title.into(),
            normalized_title: dedup::normalize_title(title),
            summary: None,
            source_id: source_id.into(),
            source_name: source_id.into(),
            language: "en".into(),
            categories: cats.into_iter().map(String::from).collect(),
            tags: vec![],
            published_at: now - age_hours * 3600,
            fetched_at: now,
            is_read: false,
            is_saved: false,
            duplicate_sources: vec![],
        }
    }

    #[test]
    fn high_priority_and_keyword_rank_above_unrelated() {
        let prefs = UserPreferences::default();
        let interests = vec![
            Interest { category_id: "ai".into(), priority: "high".into(), enabled: true },
            Interest { category_id: "frontend".into(), priority: "low".into(), enabled: true },
        ];
        let hidden = vec!["industry".to_string()];
        let techs = vec!["Rust".to_string()];
        let kws = vec!["Tauri".to_string()];
        let sources = vec![];

        let articles = vec![
            make_article("1", "General Frontend Tips", vec!["frontend"], "dev-community", 1),
            make_article("2", "Hidden Industry News", vec!["industry"], "webrazzi", 0),
            make_article("3", "Building AI Agents with Rust and Tauri", vec!["ai"], "github-blog", 2),
        ];

        let ctx = RankingContext {
            prefs: &prefs,
            interests: &interests,
            hidden_categories: &hidden,
            followed_technologies: &techs,
            custom_keywords: &kws,
            sources: &sources,
        };
        let ranked = rank_articles(articles, &ctx, true);
        assert_eq!(ranked.len(), 2); // hidden category excluded
        assert_eq!(ranked[0].article.id, "3");
        assert!(ranked[0].score > ranked[1].score);
    }
}
