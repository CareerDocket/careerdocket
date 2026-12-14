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
            Some(url)
                if !url.starts_with("https://")
                    || url.len() <= "https://".len()
                    || url.contains(char::is_whitespace) =>
            {
                Err(format!(
                    "CAREERDOCKET_DONATION_URL must be an https:// URL, got `{url}`"
                ))
            }
            _ => Ok(()),
        }
    }
}
