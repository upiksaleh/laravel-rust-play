use laravel::auth::social::Provider;
use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct AuthFeatures {
    /// Whether users can protect their accounts with an authenticator app.
    #[env("TWO_FACTOR_ENABLED", default = true)]
    pub two_factor: bool,

    /// The providers offered on the login page, such as `google,github`.
    #[env("SOCIAL_LOGIN_PROVIDERS", separator = ",")]
    pub social_providers: Vec<String>,
}

impl AuthFeatures {
    pub fn offers(&self, provider: &Provider) -> bool {
        self.social_providers.iter().any(|name| provider == name.as_str())
    }
}
