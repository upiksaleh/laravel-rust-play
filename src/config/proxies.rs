use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Proxies {
    /// The load balancers or reverse proxies whose `X-Forwarded-*` headers to trust, such as
    /// `10.0.0.0/8`, or `*` for any address.
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub trusted: Vec<String>,
}
