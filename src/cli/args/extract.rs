//! Offline extract CLI args.
use clap::Args;

#[derive(Args)]
pub struct ExtractArgs {
    /// Local HTML or JavaScript fixture path.
    pub path: String,
    /// Base URL used to resolve relative links (default https://fixture.local/).
    #[arg(long, default_value = "https://fixture.local/")]
    pub base_url: String,
    /// Output format: text or json.
    #[arg(long, default_value = "text")]
    pub format: String,
    /// Only print external links.
    #[arg(long)]
    pub external_only: bool,
    /// Filter by source_tag substring (case-insensitive), e.g. server-injection / js-chunk.
    #[arg(long = "source-tag")]
    pub source_tag: Option<String>,
    /// Optional declarative extract-pack JSON (blacklink.extract-pack.v1). Repeatable.
    #[arg(long = "extract-pack")]
    pub extract_pack: Vec<String>,
}
