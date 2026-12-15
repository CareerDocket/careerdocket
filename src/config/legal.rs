use laravel::config::Section;
use serde::Serialize;

/// Who operates this installation, as its legal documents name them. Each installation, the official one included,
/// sets its own; unset values are shown as not yet provided rather than filled in with a guess.
#[derive(Debug, Clone, Section)]
pub struct LegalSettings {
    /// The person or organization responsible for this installation.
    #[env("CAREERDOCKET_OPERATOR_NAME")]
    pub operator_name: Option<String>,
    /// Where to send privacy and legal questions: an email address or an `https://` URL.
    #[env("CAREERDOCKET_LEGAL_CONTACT")]
    pub legal_contact: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Operator {
    pub name: Option<String>,
    /// A `mailto:` or `https://` link.
    pub contact: Option<String>,
}

impl LegalSettings {
    pub fn validate(&self) -> Result<(), String> {
        if let Some(name) = &self.operator_name
            && (name.trim().is_empty() || name.len() > 200)
        {
            return Err("CAREERDOCKET_OPERATOR_NAME must be between 1 and 200 characters".to_string());
        }
        match &self.legal_contact {
            Some(contact) if Self::contact_link(contact).is_none() => Err(format!(
                "CAREERDOCKET_LEGAL_CONTACT must be an email address or a full https:// URL, got `{contact}`"
            )),
            _ => Ok(()),
        }
    }

    pub fn operator(&self) -> Operator {
        Operator {
            name: self.operator_name.as_deref().map(str::trim).map(String::from),
            contact: self.legal_contact.as_deref().and_then(Self::contact_link),
        }
    }

    fn contact_link(contact: &str) -> Option<String> {
        let contact = contact.trim();

        if contact.starts_with("https://") {
            let parsed = url::Url::parse(contact).ok()?;
            return parsed
                .host_str()
                .is_some_and(|host| !host.is_empty())
                .then(|| parsed.to_string());
        }

        let (local, domain) = contact.split_once('@')?;
        let plain =
            |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || "._+-".contains(c));

        (plain(local) && plain(domain) && domain.contains('.')).then(|| format!("mailto:{contact}"))
    }
}
