//! Scan and batch CLI args.
use clap::Args;

#[derive(Args)]
pub struct ScanArgs {
    /// Target URL.
    pub url: String,

    /// Built-in scan profile: quick | incident | deep | offline.
    /// Explicit flags still override profile defaults.
    #[arg(long, default_value = "incident")]
    pub profile: String,

    /// Optional on-disk TOML profile overlay (partial fields on a base profile).
    #[arg(long = "profile-file")]
    pub profile_file: Option<String>,

    /// Exit with code 2 when any open High/Critical finding exists (default).
    /// Use --fail-on-any-finding to exit non-zero on any open finding.
    #[arg(long)]
    pub fail_on_any_finding: bool,

    /// Confirm you are authorized to scan the target(s). Recorded in policy_audit.
    #[arg(long = "i-am-authorized")]
    pub i_am_authorized: bool,

    /// Maximum crawl depth.
    #[arg(short, long, default_value = "5")]
    pub depth: usize,

    /// Worker count.
    #[arg(short, long, default_value = "20")]
    pub concurrency: usize,

    /// Page timeout in seconds.
    #[arg(short, long, default_value = "10")]
    pub timeout: u64,

    /// Maximum pages.
    #[arg(long, default_value = "50000")]
    pub max_pages: usize,

    /// Page request retry count.
    #[arg(long, default_value = "1")]
    pub retries: usize,

    /// Delay between page requests in milliseconds.
    #[arg(long, default_value = "0")]
    pub delay_ms: u64,

    /// SQLite scan state database path.
    #[arg(long)]
    pub state_db: Option<String>,

    /// Resume queued pages from the scan state database.
    #[arg(long)]
    pub resume: bool,

    /// Quick mode: depth 2.
    #[arg(long)]
    pub quick: bool,

    /// Render pages with local Edge/Chrome Headless before extracting links.
    #[arg(long)]
    pub render_js: bool,

    /// Dynamic render timeout in seconds.
    #[arg(long, default_value = "12")]
    pub render_timeout: u64,

    /// Declarative extract-pack JSON (blacklink.extract-pack.v1). Repeatable. Live scan parity with `extract --extract-pack`.
    #[arg(long = "extract-pack")]
    pub extract_pack: Vec<String>,

    /// Report output path.
    #[arg(short, long)]
    pub output: Option<String>,

    /// Write an incident-response worksheet as Markdown.
    #[arg(long)]
    pub ir_output: Option<String>,

    /// Output format: terminal / json / html / sarif / all.
    #[arg(long, default_value = "terminal")]
    pub format: String,

    /// HTTP(S) proxy.
    #[arg(long)]
    pub proxy: Option<String>,

    /// Disable heuristic checks.
    #[arg(long)]
    pub no_heuristic: bool,

    /// Enable only these heuristic modules (comma-separated IDs).
    /// IDs: suspicious_tld,direct_ip,long_domain,high_entropy,suspicious_port,userinfo,url_obfuscation,suspicious_keywords,placement
    /// Aliases: tld,ip,entropy,port,keywords,hidden
    #[arg(long = "heuristic-modules", value_name = "LIST")]
    pub heuristic_modules: Option<String>,

    /// Disable specific heuristic modules (comma-separated IDs; wins over --heuristic-modules).
    #[arg(long = "disable-heuristic-modules", value_name = "LIST")]
    pub disable_heuristic_modules: Option<String>,

    /// Declarative heuristic-pack JSON (blacklink.heuristic-pack.v1). Repeatable.
    #[arg(long = "heuristic-pack")]
    pub heuristic_pack: Vec<String>,

    /// Optional HMAC key file for heuristic-pack verification. Env: BLACKLINK_HPACK_SIGNING_KEY / BLACKLINK_TIP_SIGNING_KEY.
    #[arg(long = "heuristic-pack-signing-key")]
    pub heuristic_pack_signing_key: Option<String>,

    /// Require valid HMAC signature on every --heuristic-pack (enterprise gate).
    #[arg(long = "require-heuristic-pack-signature", default_value_t = false)]
    pub require_heuristic_pack_signature: bool,

    /// Disable DNS resolution for IP/CIDR threat matching.
    #[arg(long)]
    pub no_dns: bool,

    /// DNS lookup timeout in seconds.
    #[arg(long, default_value = "3")]
    pub dns_timeout: u64,

    /// Maximum DNS lookups per scan.
    #[arg(long, default_value = "1000")]
    pub max_dns_lookups: usize,

    /// Disable external redirect final-target verification.
    #[arg(long)]
    pub no_external_verify: bool,

    /// Allow following external redirects into private/link-local/loopback targets (off by default).
    #[arg(long)]
    pub allow_private_redirects: bool,
    /// Disable TLS leaf-certificate enrichment on HTTPS verify targets.
    #[arg(long, default_value_t = false)]
    pub no_tls_enrich: bool,

    /// External link verification timeout in seconds.
    #[arg(long, default_value = "5")]
    pub external_timeout: u64,

    /// Maximum external link verifications per scan.
    #[arg(long, default_value = "300")]
    pub max_external_checks: usize,

    /// Compare scan result with an existing .blbase baseline.
    #[arg(long)]
    pub baseline: Option<String>,

    /// Save this scan result as a .blbase baseline.
    #[arg(long)]
    pub save_baseline: Option<String>,

    /// Enterprise allowlist .blallow file.
    #[arg(long)]
    pub allowlist: Option<String>,

    /// URL query dedup policy: smart / path / full.
    #[arg(long, default_value = "smart")]
    pub query_policy: String,

    /// Do not follow redirects.
    #[arg(long)]
    pub no_redirect: bool,

    /// Ignore robots.txt.
    #[arg(long)]
    pub ignore_robots: bool,

    /// Ignore static resources.
    #[arg(long)]
    pub ignore_static: bool,
}

#[derive(Args)]
pub struct BatchArgs {
    /// File containing one target URL per line.
    pub file: String,

    /// Built-in scan profile: quick | incident | deep | offline.
    #[arg(long, default_value = "incident")]
    pub profile: String,

    /// Optional on-disk TOML profile overlay.
    #[arg(long = "profile-file")]
    pub profile_file: Option<String>,

    /// Fail batch when any open finding exists (not only High/Critical).
    #[arg(long)]
    pub fail_on_any_finding: bool,

    /// Confirm you are authorized to scan the target(s). Recorded in policy_audit.
    #[arg(long = "i-am-authorized")]
    pub i_am_authorized: bool,

    /// Output directory. When omitted, batch scans only print terminal results.
    #[arg(short, long)]
    pub output: Option<String>,

    /// Output format.
    #[arg(long, default_value = "terminal")]
    pub format: String,

    /// Maximum crawl depth.
    #[arg(long, default_value = "3")]
    pub depth: usize,

    /// Maximum pages per target.
    #[arg(long, default_value = "50000")]
    pub max_pages: usize,

    /// Worker count.
    #[arg(long, default_value = "20")]
    pub concurrency: usize,

    /// Page timeout in seconds.
    #[arg(long, default_value = "10")]
    pub timeout: u64,

    /// Page request retry count.
    #[arg(long, default_value = "1")]
    pub retries: usize,

    /// Delay between page requests in milliseconds.
    #[arg(long, default_value = "0")]
    pub delay_ms: u64,

    /// URL query dedup policy: smart / path / full.
    #[arg(long, default_value = "smart")]
    pub query_policy: String,

    /// Disable DNS resolution for IP/CIDR threat matching.
    #[arg(long)]
    pub no_dns: bool,

    /// Disable external redirect final-target verification.
    #[arg(long)]
    pub no_external_verify: bool,

    /// Allow following external redirects into private/link-local targets.
    #[arg(long)]
    pub allow_private_redirects: bool,
    /// Disable TLS leaf-certificate enrichment on HTTPS verify targets.
    #[arg(long, default_value_t = false)]
    pub no_tls_enrich: bool,

    /// External link verification timeout in seconds.
    #[arg(long, default_value = "5")]
    pub external_timeout: u64,

    /// Maximum external link verifications per target.
    #[arg(long, default_value = "300")]
    pub max_external_checks: usize,

    /// Ignore robots.txt.
    #[arg(long)]
    pub ignore_robots: bool,

    /// Disable heuristic checks.
    #[arg(long)]
    pub no_heuristic: bool,

    /// Enable only these heuristic modules (comma-separated IDs).
    #[arg(long = "heuristic-modules", value_name = "LIST")]
    pub heuristic_modules: Option<String>,

    /// Disable specific heuristic modules (comma-separated IDs).
    #[arg(long = "disable-heuristic-modules", value_name = "LIST")]
    pub disable_heuristic_modules: Option<String>,

    /// Declarative heuristic-pack JSON (blacklink.heuristic-pack.v1). Repeatable.
    #[arg(long = "heuristic-pack")]
    pub heuristic_pack: Vec<String>,

    /// Optional HMAC key file for heuristic-pack verification.
    #[arg(long = "heuristic-pack-signing-key")]
    pub heuristic_pack_signing_key: Option<String>,

    /// Require valid HMAC signature on every --heuristic-pack.
    #[arg(long = "require-heuristic-pack-signature", default_value_t = false)]
    pub require_heuristic_pack_signature: bool,

    /// Declarative extract-pack JSON (blacklink.extract-pack.v1). Repeatable. Live scan parity.
    #[arg(long = "extract-pack")]
    pub extract_pack: Vec<String>,

    /// Ignore static resource links.
    #[arg(long)]
    pub ignore_static: bool,
}

impl Default for ScanArgs {
    fn default() -> Self {
        Self {
            url: String::new(),
            profile: "incident".to_string(),
            profile_file: None,
            fail_on_any_finding: false,
            i_am_authorized: false,
            depth: 5,
            concurrency: 20,
            timeout: 10,
            max_pages: 50000,
            retries: 1,
            delay_ms: 0,
            state_db: None,
            resume: false,
            quick: false,
            render_js: false,
            render_timeout: 12,
            extract_pack: Vec::new(),
            output: None,
            ir_output: None,
            format: "terminal".to_string(),
            proxy: None,
            no_heuristic: false,
            heuristic_modules: None,
            disable_heuristic_modules: None,
            heuristic_pack: Vec::new(),
            heuristic_pack_signing_key: None,
            require_heuristic_pack_signature: false,
            no_dns: false,
            dns_timeout: 3,
            max_dns_lookups: 1000,
            no_external_verify: false,
            allow_private_redirects: false,
            no_tls_enrich: false,
            external_timeout: 5,
            max_external_checks: 300,
            baseline: None,
            save_baseline: None,
            allowlist: None,
            query_policy: "smart".to_string(),
            no_redirect: false,
            ignore_robots: false,
            ignore_static: false,
        }
    }
}
