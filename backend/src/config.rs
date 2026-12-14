use reqwest::{
    Client, Url,
    header::{HeaderMap, HeaderValue},
    redirect::Policy,
};
use std::{env, time::Duration};

#[derive(Clone)]
pub struct Auth {
    pub base: String,
}

impl Auth {
    pub fn from_env() -> Result<Option<Self>, &'static str> {
        let url = env::var("SUPABASE_URL").unwrap_or_default();
        let key = env::var("SUPABASE_PUBLISHABLE_KEY").unwrap_or_default();
        if url.is_empty() && key.is_empty() {
            return Ok(None);
        }
        Self::new(&url, &key).map(Some)
    }

    pub fn new(origin: &str, key: &str) -> Result<Self, &'static str> {
        let url = Url::parse(origin).map_err(|_| "Expected a Supabase project URL")?;
        let local = matches!(url.host_str(), Some("127.0.0.1" | "[::1]" | "localhost"));
        if !(url.scheme() == "https" || local && url.scheme() == "http")
            || url.path() != "/"
            || url.query().is_some()
            || url.fragment().is_some()
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return Err("Use an HTTPS project origin or local development server");
        }
        if !key.starts_with("sb_publishable_") || key.len() <= 15 {
            return Err("Expected a Supabase publishable key");
        }
        let mut headers = HeaderMap::new();
        let mut value = HeaderValue::from_str(key).map_err(|_| "Invalid publishable key")?;
        value.set_sensitive(true);
        headers.insert("apikey", value);
        Client::builder()
            .redirect(Policy::none())
            .timeout(Duration::from_secs(8))
            .default_headers(headers)
            .build()
            .map_err(|_| "Auth client unavailable")?;
        Ok(Self {
            base: format!("{url}auth/v1"),
        })
    }
}
