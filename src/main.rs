mod banner;
mod code;
mod commands;
mod config;
mod interactive;
mod step_tracker;
mod utils;

use clap::{Parser, Subcommand};
use console::style;

#[derive(Parser)]
#[command(name = "fsa")]
#[command(about = "Full-stack architecture toolkit for building modern applications")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new full-stack architecture project
    Init {
        /// Name of the new project directory
        project_name: Option<String>,

        /// AI assistant to use
        #[arg(long = "ai", value_delimiter = ',', value_parser = ["claude", "codex"])]
        ai_assistant: Option<String>,

        /// Development paradigm: none or custom paradigm (see templates/paradigms.json)
        #[arg(long = "paradigm")]
        paradigm: Option<String>,

        /// Skip AI assistant tool checks
        #[arg(long = "ignore-agent-tools")]
        ignore_agent_tools: bool,

        /// Frontend projects (comma-separated paths)
        /// The first path is the current frontend project, the rest are related projects
        /// Example: --frontend-projects ./frontend,../frontend-mobile,../frontend-admin
        #[arg(long = "frontend-projects", value_delimiter = ',')]
        frontend_projects: Option<Vec<String>>,

        /// Backend projects (comma-separated paths)
        /// The first path is the current backend project, the rest are related projects
        /// Example: --backend-projects ./backend,../backend-api,../backend-admin
        #[arg(long = "backend-projects", value_delimiter = ',')]
        backend_projects: Option<Vec<String>>,

        /// Force merge/overwrite when project already exists
        #[arg(long = "force")]
        force: bool,

        /// Skip SSL/TLS verification
        #[arg(long = "skip-tls")]
        skip_tls: bool,

        /// Show detailed diagnostic output
        #[arg(long = "debug")]
        debug: bool,
    },
    /// Check whether all required tools are installed
    Check,
    /// Check full-stack development environment setup
    Setup {
        /// Frontend directory to check
        #[arg(long = "frontend-dir")]
        frontend_dir: Option<String>,

        /// Backend directory to check
        #[arg(long = "backend-dir")]
        backend_dir: Option<String>,
    },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    // Create tokio runtime only when needed (for async commands)
    match cli.command {
        Some(Commands::Init {
            project_name,
            ai_assistant,
            paradigm,
            ignore_agent_tools,
            frontend_projects,
            backend_projects,
            force,
            skip_tls,
            debug,
        }) => {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            rt.block_on(commands::init::run(
                project_name,
                ai_assistant,
                paradigm,
                ignore_agent_tools,
                frontend_projects,
                backend_projects,
                force,
                skip_tls,
                debug,
            ))?;
        }
        Some(Commands::Check) => {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            rt.block_on(commands::check::run())?;
        }
        Some(Commands::Setup {
            frontend_dir,
            backend_dir,
        }) => {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            rt.block_on(commands::setup::run(frontend_dir, backend_dir))?;
        }
        None => {
            banner::show_banner();
            println!("{}", style("Run 'fsa --help' for usage instructions").dim());
        }
    }

    Ok(())
}
