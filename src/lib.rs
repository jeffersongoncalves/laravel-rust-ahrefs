//! Ahrefs API v3 client for Laravel for Rust: Site Explorer (domain rating, backlinks, referring
//! domains, organic keywords, top pages) and Keywords Explorer (overview, matching terms, SERP
//! overview).

use std::fmt;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::client::{self, PendingRequest};
use serde_json::Value;

/// Package config, read from `AHREFS_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AhrefsConfig {
    /// `AHREFS_API_KEY`, sent as a bearer token.
    pub token: String,
    /// `AHREFS_BASE_URL`, default `https://api.ahrefs.com/v3`.
    pub base_url: String,
}

impl Default for AhrefsConfig {
    fn default() -> Self {
        Self {
            token: String::new(),
            base_url: "https://api.ahrefs.com/v3".into(),
        }
    }
}

/// A failed call.
#[derive(Debug)]
pub enum AhrefsError {
    /// Ahrefs refused the call: its `error` (or `message`), the HTTP status and the whole body.
    Api {
        status: u16,
        message: String,
        body: Value,
    },
    Http(client::Error),
}

impl fmt::Display for AhrefsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api { message, .. } => f.write_str(message),
            Self::Http(error) => write!(f, "Ahrefs request failed: {error}"),
        }
    }
}

impl std::error::Error for AhrefsError {}

pub type Result<T> = std::result::Result<T, AhrefsError>;

/// Optional filters shared by the calls; `None` fields aren't sent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Options {
    /// `exact`, `prefix`, `domain` or `subdomains`.
    pub mode: Option<String>,
    /// Two-letter country code.
    pub country: Option<String>,
    pub limit: Option<u32>,
}

/// Ahrefs API v3 client.
#[derive(Debug, Clone, Default)]
pub struct Ahrefs {
    config: AhrefsConfig,
}

#[allow(clippy::missing_errors_doc)]
impl Ahrefs {
    #[must_use]
    pub fn new(config: AhrefsConfig) -> Self {
        Self { config }
    }

    /// GET any endpoint; `None` values are left out.
    pub async fn get(&self, endpoint: &str, query: &[(&str, Option<String>)]) -> Result<Value> {
        let query: Vec<(&str, String)> = query
            .iter()
            .filter_map(|(key, value)| Some((*key, value.clone()?)))
            .collect();
        let response = PendingRequest::new()
            .base_url(self.config.base_url.trim_end_matches('/'))
            .token(&self.config.token)
            .accept_json()
            .get(endpoint)
            .query(query)
            .send()
            .await
            .map_err(AhrefsError::Http)?;
        let body: Value = response.json().unwrap_or(Value::Null);
        if response.failed() {
            let status = response.status().as_u16();
            let message = body["error"]
                .as_str()
                .or_else(|| body["message"].as_str())
                .map_or_else(
                    || format!("Ahrefs API error (HTTP {status})."),
                    str::to_owned,
                );
            return Err(AhrefsError::Api {
                status,
                message,
                body,
            });
        }
        Ok(body)
    }

    async fn site(
        &self,
        endpoint: &str,
        target: &str,
        options: &Options,
        country: bool,
    ) -> Result<Value> {
        self.get(
            endpoint,
            &[
                ("target", Some(target.to_owned())),
                ("mode", options.mode.clone()),
                ("country", options.country.clone().filter(|_| country)),
                ("limit", options.limit.map(|l| l.to_string())),
            ],
        )
        .await
    }

    pub async fn domain_rating(&self, target: &str) -> Result<Value> {
        self.get(
            "/site-explorer/domain-rating",
            &[("target", Some(target.to_owned()))],
        )
        .await
    }

    /// Uses `mode` and `limit`.
    pub async fn backlinks(&self, target: &str, options: &Options) -> Result<Value> {
        self.site("/site-explorer/backlinks", target, options, false)
            .await
    }

    /// Uses `mode` and `limit`.
    pub async fn ref_domains(&self, target: &str, options: &Options) -> Result<Value> {
        self.site("/site-explorer/refdomains", target, options, false)
            .await
    }

    /// Uses `mode`, `country` and `limit`.
    pub async fn organic_keywords(&self, target: &str, options: &Options) -> Result<Value> {
        self.site("/site-explorer/organic-keywords", target, options, true)
            .await
    }

    /// Uses `mode`, `country` and `limit`.
    pub async fn top_pages(&self, target: &str, options: &Options) -> Result<Value> {
        self.site("/site-explorer/top-pages", target, options, true)
            .await
    }

    pub async fn keyword_overview(
        &self,
        keywords: &[&str],
        country: Option<&str>,
    ) -> Result<Value> {
        self.get(
            "/keywords-explorer/overview",
            &[
                ("keywords", Some(keywords.join(","))),
                ("country", country.map(str::to_owned)),
            ],
        )
        .await
    }

    /// Matching terms for a keyword.
    pub async fn keyword_suggestions(
        &self,
        keyword: &str,
        country: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Value> {
        self.get(
            "/keywords-explorer/matching-terms",
            &[
                ("keyword", Some(keyword.to_owned())),
                ("country", country.map(str::to_owned)),
                ("limit", limit.map(|l| l.to_string())),
            ],
        )
        .await
    }

    pub async fn serp_overview(&self, keyword: &str, country: Option<&str>) -> Result<Value> {
        self.get(
            "/keywords-explorer/serp-overview",
            &[
                ("keyword", Some(keyword.to_owned())),
                ("country", country.map(str::to_owned)),
            ],
        )
        .await
    }
}

/// Reads `AHREFS_*` and registers a shared [`Ahrefs`] (`Inject<Ahrefs>`).
pub struct AhrefsServiceProvider;

impl ServiceProvider for AhrefsServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let defaults = AhrefsConfig::default();
        config.set(AhrefsConfig {
            token: env.get("AHREFS_API_KEY").unwrap_or_default(),
            base_url: env
                .get::<String>("AHREFS_BASE_URL")
                .filter(|v| !v.is_empty())
                .unwrap_or(defaults.base_url),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<AhrefsConfig>().clone();
        app.instance(Ahrefs::new(config));
    }
}
