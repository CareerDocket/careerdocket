use std::fmt;
use std::str::FromStr;

use laravel::config::Section;

/// Which CareerDocket deployment this is, from `CAREERDOCKET_ENVIRONMENT`.
///
/// Separate from `APP_ENV`: beta, staging and demo run with `APP_ENV=production` so they behave like production,
/// while this setting says whether people's real records belong here.
#[derive(Debug, Clone, Section)]
pub struct DeploymentSettings {
    #[env("CAREERDOCKET_ENVIRONMENT")]
    pub environment: Deployment,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Deployment {
    /// Real accounts. Also the default, so a self-hosted install without the variable is treated as live.
    #[default]
    Production,
    /// Public testing of `develop` with fictional data.
    Beta,
    Staging,
    Demo,
    /// A developer's machine.
    Local,
}

impl Deployment {
    pub fn current() -> Self {
        laravel::config().section::<DeploymentSettings>().environment
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Production => "production",
            Self::Beta => "beta",
            Self::Staging => "staging",
            Self::Demo => "demo",
            Self::Local => "local",
        }
    }

    /// Whether search engines are invited to index this deployment. This is a request to crawlers, not access
    /// control: anything that must stay private needs authentication.
    pub fn is_indexable(self) -> bool {
        self == Self::Production
    }
}

impl fmt::Display for Deployment {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for Deployment {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "production" => Ok(Self::Production),
            "beta" => Ok(Self::Beta),
            "staging" => Ok(Self::Staging),
            "demo" => Ok(Self::Demo),
            "local" => Ok(Self::Local),
            _ => Err("expected production, beta, staging, demo or local".to_string()),
        }
    }
}
