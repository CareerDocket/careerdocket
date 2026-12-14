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
        let Some(donation_url) = &self.donation_url else {
            return Ok(());
        };

        match url::Url::parse(donation_url) {
            Ok(parsed) if parsed.scheme() == "https" && parsed.host_str().is_some_and(|host| !host.is_empty()) => {
                Ok(())
            }
            _ => Err(format!(
                "CAREERDOCKET_DONATION_URL must be a valid https:// URL with a host, got `{donation_url}`"
            )),
        }
    }
}
