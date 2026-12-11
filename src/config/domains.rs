use std::collections::HashMap;

use laravel::config::Section;

/// Host names for every CareerDocket product. Hosts default to subdomains of the base domain.
#[derive(Debug, Clone, Section)]
pub struct DomainSettings {
    #[env("CAREERDOCKET_BASE_DOMAIN", default = "careerdocket.test")]
    pub base: String,
    #[env("CAREERDOCKET_WEBSITE_HOST")]
    pub website: Option<String>,
    #[env("CAREERDOCKET_ACCOUNTS_HOST")]
    pub accounts: Option<String>,
    #[env("CAREERDOCKET_APP_HOST")]
    pub app: Option<String>,
    #[env("CAREERDOCKET_ADMIN_HOST")]
    pub admin: Option<String>,
    #[env("CAREERDOCKET_AGENCY_HOST")]
    pub agency: Option<String>,
    #[env("CAREERDOCKET_JOBS_HOST")]
    pub jobs: Option<String>,
    #[env("CAREERDOCKET_EMPLOYERS_HOST")]
    pub employers: Option<String>,
    #[env("CAREERDOCKET_API_HOST")]
    pub api: Option<String>,
}

/// A first-party CareerDocket product that runs inside this application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Product {
    Website,
    Accounts,
    App,
    Admin,
    Agency,
    Jobs,
    Employers,
    Api,
}

impl Product {
    pub const ALL: [Self; 8] = [
        Self::Website,
        Self::Accounts,
        Self::App,
        Self::Admin,
        Self::Agency,
        Self::Jobs,
        Self::Employers,
        Self::Api,
    ];

    /// Products with routes today. The others are reserved: their hosts are defined and validated,
    /// but they serve nothing until they're built...
    pub const IMPLEMENTED: [Self; 4] = [Self::Website, Self::Accounts, Self::App, Self::Admin];

    pub fn is_implemented(self) -> bool {
        Self::IMPLEMENTED.contains(&self)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Website => "CareerDocket",
            Self::Accounts => "CareerDocket Accounts",
            Self::App => "CareerDocket",
            Self::Admin => "CareerDocket Administration",
            Self::Agency => "CareerDocket Agency",
            Self::Jobs => "CareerDocket Jobs",
            Self::Employers => "CareerDocket Employers",
            Self::Api => "CareerDocket API",
        }
    }

    fn subdomain(self) -> Option<&'static str> {
        match self {
            Self::Website => None,
            Self::Accounts => Some("accounts"),
            Self::App => Some("app"),
            Self::Admin => Some("admin"),
            Self::Agency => Some("agency"),
            Self::Jobs => Some("jobs"),
            Self::Employers => Some("employers"),
            Self::Api => Some("api"),
        }
    }
}

impl DomainSettings {
    pub fn current() -> Self {
        laravel::config().section::<Self>().clone()
    }

    pub fn host(&self, product: Product) -> String {
        let configured = match product {
            Product::Website => &self.website,
            Product::Accounts => &self.accounts,
            Product::App => &self.app,
            Product::Admin => &self.admin,
            Product::Agency => &self.agency,
            Product::Jobs => &self.jobs,
            Product::Employers => &self.employers,
            Product::Api => &self.api,
        };

        match (configured, product.subdomain()) {
            (Some(host), _) => host.to_ascii_lowercase(),
            (None, Some(subdomain)) => format!("{subdomain}.{}", self.base).to_ascii_lowercase(),
            (None, None) => self.base.to_ascii_lowercase(),
        }
    }

    pub fn www_host(&self) -> String {
        format!("www.{}", self.base).to_ascii_lowercase()
    }

    /// The product a first-party host belongs to.
    pub fn product_for_host(&self, host: &str) -> Option<Product> {
        let host = host.to_ascii_lowercase();

        Product::ALL.into_iter().find(|product| self.host(*product) == host)
    }

    pub fn trusted_hosts(&self) -> Vec<String> {
        let mut hosts: Vec<String> = Product::ALL.into_iter().map(|product| self.host(product)).collect();

        hosts.push(self.www_host());
        hosts.push(self.base.to_ascii_lowercase());

        hosts.sort();
        hosts.dedup();
        hosts
    }
}

impl DomainSettings {
    /// The product a request's `Host` belongs to, ignoring any port and a trailing dot.
    pub fn product_for_request_host(&self, host: &str) -> Option<Product> {
        normalize_host(host).and_then(|host| self.product_for_host(&host))
    }

    /// The scheme and authority of a product, keeping the scheme and port of `reference`, which is
    /// an origin such as `http://app.careerdocket.test:8000`...
    pub fn origin(&self, product: Product, reference: &str) -> String {
        let (scheme, authority) = reference.split_once("://").unwrap_or(("https", reference));
        let port = authority
            .rsplit_once(':')
            .map(|(_, port)| port)
            .filter(|port| port.chars().all(|c| c.is_ascii_digit()));

        match port {
            Some(port) => format!("{scheme}://{}:{port}", self.host(product)),
            None => format!("{scheme}://{}", self.host(product)),
        }
    }

    /// Checks every configured host, so a misconfigured deployment fails at startup instead of
    /// routing requests to the wrong product.
    pub fn validate(&self) -> Result<(), DomainError> {
        validate_hostname("CAREERDOCKET_BASE_DOMAIN", &self.base)?;

        let overrides = [
            ("CAREERDOCKET_WEBSITE_HOST", &self.website),
            ("CAREERDOCKET_ACCOUNTS_HOST", &self.accounts),
            ("CAREERDOCKET_APP_HOST", &self.app),
            ("CAREERDOCKET_ADMIN_HOST", &self.admin),
            ("CAREERDOCKET_AGENCY_HOST", &self.agency),
            ("CAREERDOCKET_JOBS_HOST", &self.jobs),
            ("CAREERDOCKET_EMPLOYERS_HOST", &self.employers),
            ("CAREERDOCKET_API_HOST", &self.api),
        ];
        for (variable, value) in overrides {
            if let Some(host) = value {
                validate_hostname(variable, host)?;
            }
        }

        let mut owners: HashMap<String, Product> = HashMap::new();
        for product in Product::ALL {
            let host = self.host(product);
            if let Some(other) = owners.insert(host.clone(), product) {
                return Err(DomainError::Duplicate {
                    host,
                    first: other,
                    second: product,
                });
            }
        }

        let www = self.www_host();
        if let Some(product) = owners.get(&www) {
            return Err(DomainError::ConflictsWithWww {
                host: www,
                product: *product,
            });
        }

        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum DomainError {
    #[error("{variable} must be a host name such as `careerdocket.org`, not `{value}`: {reason}")]
    InvalidHost {
        variable: &'static str,
        value: String,
        reason: &'static str,
    },
    #[error("{first:?} and {second:?} both resolve to `{host}`; every product needs its own host")]
    Duplicate {
        host: String,
        first: Product,
        second: Product,
    },
    #[error("{product:?} resolves to `{host}`, which is reserved for redirecting to the website")]
    ConflictsWithWww { host: String, product: Product },
}

/// Lowercases a `Host` value and removes its port and any trailing dot, or `None` when it isn't a
/// plausible host name...
pub fn normalize_host(host: &str) -> Option<String> {
    let host = host.trim();
    let host = match host.rsplit_once(':') {
        Some((name, port)) if !name.contains(':') && port.chars().all(|c| c.is_ascii_digit()) => name,
        _ => host,
    };
    let host = host.strip_suffix('.').unwrap_or(host).to_ascii_lowercase();

    (!host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')).then_some(host)
}

fn validate_hostname(variable: &'static str, value: &str) -> Result<(), DomainError> {
    let invalid = |reason| DomainError::InvalidHost {
        variable,
        value: value.to_owned(),
        reason,
    };

    if value.trim().is_empty() {
        return Err(invalid("it is empty"));
    }
    if value.contains("://") {
        return Err(invalid("give the host name without a scheme"));
    }
    if value.contains(['/', '?', '#']) {
        return Err(invalid("give the host name without a path"));
    }
    if value.contains(':') {
        return Err(invalid("give the host name without a port"));
    }
    if value.len() > 253 {
        return Err(invalid("it is longer than 253 characters"));
    }

    for label in value.split('.') {
        let valid = !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        if !valid {
            return Err(invalid(
                "each dot-separated label must be 1-63 letters, digits or inner hyphens",
            ));
        }
    }

    Ok(())
}
