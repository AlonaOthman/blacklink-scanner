//! Local HTTP API CLI args.
use clap::Args;

/// Local HTTP API server options (loopback by default).
#[derive(Args, Debug, Clone)]
pub struct ApiArgs {
    /// Bind address host:port (default 127.0.0.1:8787). Non-loopback requires --allow-non-loopback.
    #[arg(long, default_value = "127.0.0.1:8787")]
    pub bind: String,
    /// Optional bearer token. Env fallback: BLACKLINK_API_TOKEN.
    #[arg(long)]
    pub token: Option<String>,
    /// Allow binding non-loopback interfaces (dangerous; trusted network only).
    #[arg(long, default_value_t = false)]
    pub allow_non_loopback: bool,
    /// Default scan profile for POST /api/v1/scan when body omits profile.
    #[arg(long, default_value = "incident")]
    pub profile: String,
}
