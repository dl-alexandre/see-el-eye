use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "see-el-eye")]
#[command(about = "A CLI tool for analyzing code", long_about = None)]
#[command(version)]
pub struct Args {
    /// Output format: json or text
    #[arg(short, long, default_value = "text")]
    pub format: OutputFormat,

    /// Enable verbose logging
    #[arg(short, long)]
    pub verbose: bool,

    /// Enable caching
    #[arg(short, long)]
    pub cache: bool,

    /// Request timeout in seconds
    #[arg(short, long, default_value = "10")]
    pub timeout: u64,

    /// Enable explain mode with decision trace
    #[arg(long)]
    pub explain: bool,

    /// Filter output to only show specified ecosystem
    #[arg(long)]
    pub filter_ecosystem: Option<String>,

    /// Only show ecosystems with failed introspection
    #[arg(long)]
    pub only_failures: bool,

    /// Minimum confidence threshold (0.0-1.0)
    #[arg(long)]
    pub min_confidence: Option<f64>,

    /// Dry-run mode: skip cache writes and file system modifications
    #[arg(long)]
    pub dry_run: bool,

    /// Validate-only mode: run detection only, skip introspection
    #[arg(long)]
    pub validate_only: bool,

    /// Query JSON output using dot-notation path (e.g., "ecosystems[0].name")
    #[arg(long)]
    pub query: Option<String>,

    /// Select specific fields from output (comma-separated, e.g., "name,status")
    #[arg(long)]
    pub select: Option<String>,

    /// Watch mode: monitor for changes and reanalyze
    #[arg(long)]
    pub watch: bool,

    /// Path to analyze (defaults to current directory)
    #[arg(value_name = "PATH", default_value = ".")]
    pub path: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Print the JSON schema
    Schema,
    /// List all available plugins
    ListPlugins,
    /// Inspect a specific plugin by name or ID
    InspectPlugin {
        /// Plugin name or ID to inspect
        name: String,
    },
    /// Check CLI health and readiness
    HealthCheck,
    /// Cache management operations
    Cache {
        #[command(subcommand)]
        command: CacheCommand,
    },
    /// Batch operations on multiple paths
    Batch {
        /// File containing paths to analyze (one per line), or use stdin with "-"
        #[arg(short, long)]
        file: Option<String>,
        /// Compare results between paths
        #[arg(long)]
        compare: bool,
        /// Paths to analyze (if not using --file)
        paths: Vec<PathBuf>,
    },
    /// Export analysis results to file
    Export {
        /// Output file path
        #[arg(short, long)]
        output: PathBuf,
        /// Export format: json, yaml, or csv
        #[arg(short, long, default_value = "json")]
        format: ExportFormat,
        /// Path to analyze (defaults to current directory)
        path: Option<PathBuf>,
    },
    /// Import and compare with analysis results
    Import {
        /// Input file path
        #[arg(short, long)]
        input: PathBuf,
        /// Compare with current analysis
        #[arg(long)]
        compare: bool,
        /// Path to analyze (defaults to current directory)
        path: Option<PathBuf>,
    },
    /// Compare two exported results
    Diff {
        /// First file to compare
        file1: PathBuf,
        /// Second file to compare
        file2: PathBuf,
    },
    /// Plugin development tools
    Plugin {
        #[command(subcommand)]
        command: PluginCommand,
    },
    /// Generate integration files
    Generate {
        #[command(subcommand)]
        command: GenerateCommand,
    },
}

#[derive(Subcommand, Debug)]
pub enum GenerateCommand {
    /// Generate shell completions
    Completions {
        /// Shell type: bash, zsh, or fish
        shell: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum PluginCommand {
    /// Validate plugin YAML file
    Validate {
        /// Plugin file path
        file: PathBuf,
    },
    /// Test plugin against a project
    Test {
        /// Plugin file path
        plugin_file: PathBuf,
        /// Project path to test against
        project_path: PathBuf,
    },
    /// Generate plugin template
    Template {
        /// Ecosystem name (optional)
        ecosystem: Option<String>,
    },
}

#[derive(Subcommand, Debug)]
pub enum CacheCommand {
    /// Show cache statistics
    Stats,
    /// Inspect cached entries
    Inspect {
        /// Ecosystem name to filter by (optional)
        ecosystem: Option<String>,
    },
    /// Clear cache entries
    Clear {
        /// Ecosystem name to clear (optional, clears all if not specified)
        ecosystem: Option<String>,
    },
    /// Prune stale cache entries
    Prune {
        /// Remove entries older than this many days (removes all if not specified)
        #[arg(long)]
        older_than: Option<u64>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Json,
    Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Json,
    Yaml,
    Csv,
}

impl std::str::FromStr for ExportFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "json" => Ok(ExportFormat::Json),
            "yaml" | "yml" => Ok(ExportFormat::Yaml),
            "csv" => Ok(ExportFormat::Csv),
            _ => Err(format!(
                "Invalid export format '{}'. Use 'json', 'yaml', or 'csv'",
                s
            )),
        }
    }
}

impl std::str::FromStr for OutputFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "json" => Ok(OutputFormat::Json),
            "text" => Ok(OutputFormat::Text),
            _ => Err(format!(
                "Invalid output format '{}'. Use 'json' or 'text'",
                s
            )),
        }
    }
}

impl std::fmt::Display for OutputFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OutputFormat::Json => write!(f, "json"),
            OutputFormat::Text => write!(f, "text"),
        }
    }
}

pub fn parse_args() -> Args {
    Args::parse()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_format_parsing() {
        assert_eq!("json".parse::<OutputFormat>().unwrap(), OutputFormat::Json);
        assert_eq!("text".parse::<OutputFormat>().unwrap(), OutputFormat::Text);
        assert!("invalid".parse::<OutputFormat>().is_err());
    }
}
