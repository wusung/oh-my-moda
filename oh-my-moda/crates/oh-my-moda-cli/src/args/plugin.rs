use super::marketplace::MarketplaceSubcommands;

#[derive(Debug, clap::Subcommand)]
pub(crate) enum PluginCommands {
    /// Install a plugin
    Install {
        /// Name or URL of the plugin to install
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Specific version to install
        #[clap(long)]
        version: Option<String>,
        /// Force reinstallation
        #[clap(long, action = clap::ArgAction::SetTrue)]
        force: bool,
        /// Output the install result as JSON, including `commandPrinted` and
        /// `commandFailed` (REQ-121)
        #[clap(long, action = clap::ArgAction::SetTrue)]
        json: bool,
    },
    /// List installed plugins
    List {
        /// Show detailed information
        #[clap(long, action = clap::ArgAction::SetTrue)]
        verbose: bool,
    },
    /// Enable a plugin
    Enable {
        /// Name of the plugin to enable
        #[arg(value_name = "PLUGIN")]
        plugin: String,
    },
    /// Disable a plugin
    Disable {
        /// Name of the plugin to disable
        #[arg(value_name = "PLUGIN")]
        plugin: String,
    },
    /// Uninstall a plugin (alias: remove)
    #[command(alias = "remove")]
    Uninstall {
        /// Name of the plugin to uninstall
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Remove all associated data
        #[clap(long, action = clap::ArgAction::SetTrue)]
        purge: bool,
    },
    /// Update a plugin to the latest version
    Update {
        /// Name of the plugin to update (if omitted, updates all plugins)
        #[arg(value_name = "PLUGIN")]
        plugin: Option<String>,
        /// Force update even if already up to date
        #[clap(long, action = clap::ArgAction::SetTrue)]
        force: bool,
    },
    /// Validate a plugin or marketplace manifest at <path>
    Validate {
        /// Path of the plugin directory or marketplace manifest to validate
        #[arg(value_name = "PATH")]
        path: String,
        /// Treat warnings as errors (non-zero exit code when any warning is reported)
        #[clap(long, action = clap::ArgAction::SetTrue)]
        strict: bool,
    },
    /// Show detailed information about a plugin
    Details {
        /// Name of the plugin to show details for
        #[arg(value_name = "PLUGIN")]
        plugin: String,
    },
    /// Initialize a new plugin project
    Init {
        /// Name of the plugin
        #[arg(value_name = "NAME")]
        name: String,
        /// Directory to create the plugin in (defaults to ~/.claude/skills/)
        #[clap(long, value_name = "DIRECTORY")]
        directory: Option<String>,
        /// Description of the plugin
        #[clap(long)]
        description: Option<String>,
        /// Author of the plugin
        #[clap(long)]
        author: Option<String>,
    },
    /// Create a new plugin project (alias for init)
    New {
        /// Name of the plugin
        #[arg(value_name = "NAME")]
        name: String,
        /// Directory to create the plugin in (defaults to ~/.claude/skills/)
        #[clap(long, value_name = "DIRECTORY")]
        directory: Option<String>,
        /// Description of the plugin
        #[clap(long)]
        description: Option<String>,
        /// Author of the plugin
        #[clap(long)]
        author: Option<String>,
    },
    /// Run tests for a plugin (not supported yet)
    #[allow(dead_code)] // 參數只為相容保留（D-263）
    Test {
        /// Name of the plugin to test
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Run tests in verbose mode
        #[clap(long, action = clap::ArgAction::SetTrue)]
        verbose: bool,
    },
    /// Evaluate a plugin's performance or functionality (not supported yet)
    #[allow(dead_code)] // 參數只為相容保留（D-263）
    Eval {
        /// Name of the plugin to evaluate
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Target to evaluate against (e.g., a benchmark, a specific feature)
        #[clap(long)]
        target: Option<String>,
        /// Options for the evaluation
        #[clap(long)]
        options: Option<String>,
    },
    /// Manage plugin marketplace
    Marketplace {
        #[command(subcommand)]
        subcommand: MarketplaceSubcommands,
    },
    /// Remove automatically installed plugin dependencies (ommd never installs any)
    #[allow(dead_code)] // 參數只為相容保留（D-263）
    Prune {
        /// Skip confirmation prompt
        #[clap(long, action = clap::ArgAction::SetTrue)]
        yes: bool,
    },
    /// Restore a plugin from set-aside files (not supported yet)
    #[allow(dead_code)] // 參數只為相容保留（D-263）
    RestoreSetAside {
        /// Name of the plugin to restore
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Options for restoration
        #[clap(long)]
        options: Option<String>,
    },
    /// Tag a plugin version (not supported yet)
    #[allow(dead_code)] // 參數只為相容保留（D-263）
    Tag {
        /// Name of the plugin to tag
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Tag name to apply
        #[clap(long)]
        name: String,
        /// Options for tagging
        #[clap(long)]
        options: Option<String>,
    },
    /// Configure a plugin's settings (not supported yet)
    #[allow(dead_code)] // 參數只為相容保留（D-263）
    Configure {
        /// Name of the plugin to configure
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Options for configuration
        #[clap(long)]
        options: Option<String>,
    },
}
