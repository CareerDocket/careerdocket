use laravel::config::Section;

/// Settings for the public website.
#[derive(Debug, Clone, Section)]
pub struct WebsiteSettings {
    /// Where the website's "Donate" link points. Without it, the website shows no donation link at all.
    #[env("CAREERDOCKET_DONATION_URL")]
    pub donation_url: Option<String>,
}

impl WebsiteSettings {
    pub fn validate(&self) -> Result<(), String> {
        match &self.donation_url {
            Some(url) if Self::parse(url).is_none() => Err(format!(
                "CAREERDOCKET_DONATION_URL must be a full https:// URL with a host, got `{url}`"
            )),
            _ => Ok(()),
        }
    }

    /// The donation link to show, normalized by the URL parser, or `None` when donations aren't configured.
    pub fn donation_link(&self) -> Option<String> {
        self.donation_url.as_deref().and_then(Self::parse).map(String::from)
    }

    /// Accepts only a fully written `https://host/...` URL. The parser also accepts forms such as `https:host`, which a
    /// browser would treat as a path on the current site, so the written prefix is required too.
    fn parse(url: &str) -> Option<url::Url> {
        let parsed = url::Url::parse(url).ok()?;
        let has_host = parsed.host_str().is_some_and(|host| !host.is_empty());

        (url.starts_with("https://") && parsed.scheme() == "https" && has_host).then_some(parsed)
    }
}
