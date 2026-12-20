#[derive(Debug, clap::Subcommand)]
pub(crate) enum MarketplaceSubcommands {
    /// Search for plugins in the marketplace
    Search {
        /// Search query
        #[arg(value_name = "QUERY")]
        query: String,
        /// Maximum number of results to return
        #[clap(long, default_value_t = 10)]
        limit: u32,
    },
    /// Show details about a marketplace plugin
    Info {
        /// Name or ID of the plugin to show info for
        #[arg(value_name = "PLUGIN")]
        plugin: String,
    },
}
