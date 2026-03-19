use crate::{
    banner, code,
    config::{self, ProjectInfo},
    interactive::{self, strip_ansi_codes},
    step_tracker::StepTracker,
    utils,
};
use anyhow::Result;
use colored::*;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Convert directory path string to PathBuf, handling both relative and absolute paths
fn to_path_buf(dir_str: &str) -> PathBuf {
    let path = Path::new(dir_str);
    if path.is_absolute() {
        PathBuf::from(dir_str)
    } else {
        // Handle relative paths from current directory
        env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}

/// Extract directory name for display purposes
fn extract_dir_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string())
}

/// Ensure directory exists, prompting user to create if it doesn't
fn ensure_directory_exists(path: &Path, project_type: &str) -> Result<()> {
    if path.exists() {
        println!(
            "{} {} directory located at: {}",
            "✓".green(),
            project_type.cyan(),
            path.display()
        );
        return Ok(());
    }

    println!(
        "{} {} directory not found: {}",
        "⚠".yellow(),
        project_type.cyan(),
        path.display()
    );

    if atty::is(atty::Stream::Stdin) {
        let create_dir =
            interactive::confirm(&format!("Do you want to create the {} directory?", project_type), true)?;

        if create_dir {
            fs::create_dir_all(path).map_err(|e| {
                anyhow::anyhow!(
                    "Failed to create {} directory '{}': {}",
                    project_type,
                    path.display(),
                    e
                )
            })?;
            println!(
                "{} {} directory created: {}",
                "✓".green(),
                project_type.cyan(),
                path.display()
            );
        } else {
            return Err(anyhow::anyhow!(
                "{} directory is required. Please create it manually or allow creation.",
                project_type
            ));
        }
    } else {
        return Err(anyhow::anyhow!(
            "{} directory '{}' does not exist. Please create it manually.",
            project_type,
            path.display()
        ));
    }

    Ok(())
}

pub async fn run(
    project_name: Option<String>,
    ai_assistant: Option<String>,
    paradigm: Option<String>,
    ignore_agent_tools: bool,
    frontend_projects: Option<Vec<String>>,
    backend_projects: Option<Vec<String>>,
    force: bool,
    skip_tls: bool,
    _debug: bool,
) -> Result<()> {
    banner::show_banner();

    // Use interactive selection if no projects specified
    let (frontend_projects, backend_projects) =
        if frontend_projects.is_none() && backend_projects.is_none() {
            if atty::is(atty::Stream::Stdin) {
                interactive::select_project_directories()?
            } else {
                return Err(anyhow::anyhow!(
                    "In non-interactive mode, you must provide at least one of --frontend-projects or --backend-projects"
                ));
            }
        } else {
            (frontend_projects, backend_projects)
        };

    let current_dir = env::current_dir()?;
    let base_project_name = project_name.unwrap_or_else(|| "fsa-project".to_string());

    // Convert all project paths to PathBuf, trimming whitespace
    let frontend_paths: Vec<PathBuf> = frontend_projects
        .as_ref()
        .map(|projects| projects.iter().map(|s| to_path_buf(s.trim())).collect())
        .unwrap_or_default();

    let backend_paths: Vec<PathBuf> = backend_projects
        .as_ref()
        .map(|projects| projects.iter().map(|s| to_path_buf(s.trim())).collect())
        .unwrap_or_default();

    // Use first frontend and backend paths for display
    let frontend_path = frontend_paths.first().cloned();
    let backend_path = backend_paths.first().cloned();

    // Check if all specified directories exist and prompt to create if they don't
    for (idx, path) in frontend_paths.iter().enumerate() {
        ensure_directory_exists(path, &format!("frontend-{}", idx + 1))?;
    }

    for (idx, path) in backend_paths.iter().enumerate() {
        ensure_directory_exists(path, &format!("backend-{}", idx + 1))?;
    }

    // Show setup info
    println!("{}", "FSA Kit Project Setup".cyan());
    println!();
    println!("{:<15} {}", "Base name", base_project_name.green());
    println!(
        "{:<15} {}",
        "Working path",
        current_dir.display().to_string().dimmed()
    );

    if !frontend_paths.is_empty() {
        println!(
            "{:<15} {} projects",
            "Frontend",
            frontend_paths.len().to_string().cyan()
        );
        for (idx, path) in frontend_paths.iter().enumerate() {
            println!(
                "{:<15}   {}. {}",
                "",
                idx + 1,
                path.display().to_string().dimmed()
            );
        }
    }

    if !backend_paths.is_empty() {
        println!(
            "{:<15} {} projects",
            "Backend",
            backend_paths.len().to_string().cyan()
        );
        for (idx, path) in backend_paths.iter().enumerate() {
            println!(
                "{:<15}   {}. {}",
                "",
                idx + 1,
                path.display().to_string().dimmed()
            );
        }
    }
    println!();

    // Git initialization is always skipped by default

    // AI assistant selection
    let selected_ai_agent = if let Some(ai) = ai_assistant {
        let ai_choices = config::ai_choices();
        if !ai_choices.contains_key(ai.as_str()) {
            return Err(anyhow::anyhow!(
                "Invalid AI assistant '{}'. Please choose from: {}",
                ai,
                ai_choices.keys().cloned().collect::<Vec<_>>().join(", ")
            ));
        }
        ai
    } else {
        let ai_choices = config::ai_choices();
        interactive::select_ai_agent(&ai_choices, "Select your AI assistant:", None)?
    };

    // Check agent tools unless ignored
    if !ignore_agent_tools {
        check_agent_tool(&selected_ai_agent)?;
    }

    // Development paradigm selection for frontend and backend
    let (frontend_paradigm, backend_paradigm) = if let Some(paradigm) = paradigm {
        // For command line specified paradigm, validate against both frontend and backend choices
        let frontend_choices = config::frontend_paradigm_choices();
        let backend_choices = config::backend_paradigm_choices();

        if !frontend_choices.contains_key(paradigm.as_str())
            && !backend_choices.contains_key(paradigm.as_str())
        {
            return Err(anyhow::anyhow!(
                "Invalid paradigm '{}'. Frontend options: {}, Backend options: {}",
                paradigm,
                frontend_choices
                    .keys()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", "),
                backend_choices
                    .keys()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        // Use the same paradigm for both frontend and backend if specified via command line
        (paradigm.clone(), paradigm)
    } else {
        let mut frontend_paradigm = "none".to_string(); // Default for frontend
        let mut backend_paradigm = "none".to_string(); // Default for backend

        if atty::is(atty::Stream::Stdin) {
            // Select paradigm for frontend if frontend project exists
            if frontend_path.is_some() {
                let frontend_choices = config::frontend_paradigm_choices();
                frontend_paradigm = interactive::select_with_arrows(
                    &frontend_choices,
                    "Select frontend development paradigm:",
                    Some("none"),
                )?;
            }

            // Select paradigm for backend if backend project exists
            if backend_path.is_some() {
                let backend_choices = config::backend_paradigm_choices();
                backend_paradigm = interactive::select_with_arrows(
                    &backend_choices,
                    "Select backend development paradigm:",
                    Some("none"),
                )?;
            }
        }

        (frontend_paradigm, backend_paradigm)
    };

    println!("{} {}", "Selected AI assistant:".cyan(), selected_ai_agent);
    if frontend_path.is_some() {
        println!("{} {}", "Frontend paradigm:".cyan(), frontend_paradigm);
    }
    if backend_path.is_some() {
        println!("{} {}", "Backend paradigm:".cyan(), backend_paradigm);
    }
    println!();

    // Initialize projects with progress tracking
    let mut tracker = StepTracker::new("Initializing FSA Kit project".to_string());

    // Pre-completed steps
    tracker.add("precheck", "Check required tools");
    tracker.complete("precheck", Some("done"));

    tracker.add("ai-select", "Select AI assistant");
    tracker.complete("ai-select", Some(&selected_ai_agent));

    // Upcoming steps
    for (key, label) in [
        ("frontend", "Set up frontend project"),
        ("backend", "Set up backend project"),
        ("chmod", "Ensure scripts are executable"),
        ("final", "Complete"),
    ] {
        tracker.add(key, label);
    }

    tracker.render();

    // Setup all frontend projects
    for (idx, path) in frontend_paths.iter().enumerate() {
        let project_label = if frontend_paths.len() > 1 {
            format!("frontend-{}", idx + 1)
        } else {
            "frontend".to_string()
        };
        tracker.start(&project_label, Some("setting up"));

        // Collect other frontend projects
        let mut other_frontend_projects = Vec::new();
        for (i, p) in frontend_paths.iter().enumerate() {
            if i != idx {
                other_frontend_projects.push(p.to_string_lossy().to_string());
            }
        }

        // Collect all backend projects
        let mut all_backend_projects = Vec::new();
        for p in backend_paths.iter() {
            all_backend_projects.push(p.to_string_lossy().to_string());
        }

        setup_individual_project(
            path,
            &format!("{}-frontend", base_project_name),
            "frontend",
            &selected_ai_agent,
            &frontend_paradigm,
            skip_tls,
            force,
            &frontend_paradigm,
            &backend_paradigm,
            other_frontend_projects,
            all_backend_projects,
        )
        .await?;
        tracker.complete(&project_label, Some("completed"));
    }

    // Setup all backend projects
    for (idx, path) in backend_paths.iter().enumerate() {
        let project_label = if backend_paths.len() > 1 {
            format!("backend-{}", idx + 1)
        } else {
            "backend".to_string()
        };
        tracker.start(&project_label, Some("setting up"));

        // Collect all frontend projects
        let mut all_frontend_projects = Vec::new();
        for p in frontend_paths.iter() {
            all_frontend_projects.push(p.to_string_lossy().to_string());
        }

        // Collect other backend projects
        let mut other_backend_projects = Vec::new();
        for (i, p) in backend_paths.iter().enumerate() {
            if i != idx {
                other_backend_projects.push(p.to_string_lossy().to_string());
            }
        }

        setup_individual_project(
            path,
            &format!("{}-backend", base_project_name),
            "backend",
            &selected_ai_agent,
            &backend_paradigm,
            skip_tls,
            force,
            &frontend_paradigm,
            &backend_paradigm,
            all_frontend_projects,
            other_backend_projects,
        )
        .await?;
        tracker.complete(&project_label, Some("completed"));
    }

    // Ensure scripts are executable for all created projects
    tracker.start("chmod", None);
    let mut total_updated = 0;
    let mut total_failures = 0;

    for path in frontend_paths.iter().chain(backend_paths.iter()) {
        if let Ok((updated, failures)) = utils::ensure_executable_scripts(path) {
            total_updated += updated;
            total_failures += failures.len();
        }
    }

    if total_failures == 0 {
        tracker.complete("chmod", Some(&format!("{} scripts updated", total_updated)));
    } else {
        tracker.error(
            "chmod",
            Some(&format!(
                "{} updated, {} failed",
                total_updated, total_failures
            )),
        );
    }

    tracker.complete("final", Some("project ready"));
    tracker.render();

    println!();
    println!("{}", "Project is ready.".bold().green());

    // Show security notice
    show_security_notice(&selected_ai_agent);

    // Show next steps
    show_next_steps_for_projects(
        &frontend_path,
        &backend_path,
        &selected_ai_agent,
        &frontend_paradigm,
        &backend_paradigm,
        &current_dir,
    );

    Ok(())
}

fn check_agent_tool(ai_assistant: &str) -> Result<()> {
    let (tool, install_url) = match ai_assistant {
        "claude" => (
            "claude",
            "https://docs.anthropic.com/en/docs/claude-code/setup",
        ),
        "codex" => ("codex", "https://github.com/openai/codex"),
        _ => return Ok(()), // Skip check for unknown agents
    };

    if !utils::check_tool(tool) {
        return Err(anyhow::anyhow!(
            "{} not found\nInstall URL: {}\n{} is required to continue this project type.\n\nTip: Use --ignore-agent-tools to skip this check",
            ai_assistant,
            install_url,
            config::ai_choices().get(ai_assistant).unwrap_or(&ai_assistant)
        ));
    }

    Ok(())
}

async fn setup_individual_project(
    project_path: &Path,
    project_name: &str,
    project_type: &str,
    ai_assistant: &str,
    paradigm: &str,
    skip_tls: bool,
    _force: bool, // Force parameter is no longer used for existing projects
    frontend_paradigm: &str,
    backend_paradigm: &str,
    related_frontend_projects: Vec<String>,
    related_backend_projects: Vec<String>,
) -> Result<()> {
    // Check if project directory exists (it should at this point)
    if !project_path.exists() {
        return Err(anyhow::anyhow!(
            "Project directory '{}' does not exist. This tool is designed for existing projects.",
            project_path.display()
        ));
    }

    // Download template only if paradigm is not "none"
    let (zip_path, _metadata) = code::download_template_from_code(ai_assistant, skip_tls).await?;

    // Extract template to agent-specific directory
    extract_template(&zip_path, project_path, ai_assistant)?;

    // Cleanup
    if zip_path.exists() {
        let _ = fs::remove_file(&zip_path);
    }

    // Create/update project info in .fsa directory

    // Determine the paradigm for this project
    let current_paradigm = if project_type == "frontend" {
        frontend_paradigm
    } else {
        backend_paradigm
    };

    // Use ProjectInfo::new to set both frontend_paths and backend_paths
    let project_info = ProjectInfo::new(
        project_name.to_string(),
        project_type.to_string(),
        project_path.to_string_lossy().to_string(),
        None,
        related_frontend_projects,
        related_backend_projects,
        ai_assistant.to_string(),
        Some(strip_ansi_codes(current_paradigm)),
    );

    project_info
        .save_to_file(project_path)
        .map_err(|e| anyhow::anyhow!("Failed to save project info: {}", e))?;

    Ok(())
}

/// Extract a template ZIP file with merge support
///
/// # Arguments
/// * `zip_path` - Path to the ZIP file to extract
/// * `project_path` - Root path of the project
/// * `ai_assistant` - Name of the AI assistant (determines agent folder)
///
/// # Behavior
/// 1. Check if agent directory already exists in project
/// 2. If exists: use merge mode (skip existing files in agent directory)
/// 3. If not exists: use replace mode (overwrite all)
fn extract_template(zip_path: &Path, project_path: &Path, ai_assistant: &str) -> Result<()> {
    // Create project directory if it doesn't exist
    fs::create_dir_all(project_path)?;

    // Get agent folder map
    let agent_map = config::agent_folder_map();
    let agent_folder = agent_map.get(ai_assistant).unwrap_or(&".fsa");
    let agent_path = project_path.join(agent_folder);

    // Check if agent directory already exists in project root
    let agent_exists = agent_path.exists();

    if agent_exists {
        // Agent directory exists: use merge mode (skip existing files)
        utils::merge_zip_extract(zip_path, project_path)?;
    } else {
        // Agent directory doesn't exist: use replace mode (overwrite all)
        let options = utils::ZipExtractOptions {
            skip_existing: false,
        };
        utils::merge_zip_extract_with_options(zip_path, project_path, &options)?;
    }

    Ok(())
}

fn show_security_notice(ai_assistant: &str) {
    let agent_folder_map = config::agent_folder_map();
    if let Some(&agent_folder) = agent_folder_map.get(ai_assistant) {
        println!();
        println!("{}", "Agent Folder Security".yellow().bold());
        println!(
            "Some agents may store credentials, auth tokens, or other sensitive private files in agent folders."
        );
        println!(
            "Consider adding {} to .gitignore to prevent accidental credential leakage from {}.",
            agent_folder.cyan(),
            ai_assistant
        );
    }
}

fn show_next_steps_for_projects(
    frontend_dir: &Option<PathBuf>,
    backend_dir: &Option<PathBuf>,
    ai_assistant: &str,
    frontend_paradigm: &str,
    backend_paradigm: &str,
    current_dir: &Path,
) {
    println!();
    println!("{}", "Next steps".cyan().bold());

    let mut step_num = 1;

    // Show navigation to created projects
    if let Some(frontend_path) = frontend_dir {
        let relative_path = if let Ok(rel_path) = frontend_path.strip_prefix(current_dir) {
            rel_path.to_string_lossy()
        } else {
            frontend_path.to_string_lossy()
        };
        println!(
            "{}. Enter frontend project: {}",
            step_num,
            format!("cd {}", relative_path).cyan()
        );
        step_num += 1;
    }

    if let Some(backend_path) = backend_dir {
        let relative_path = if let Ok(rel_path) = backend_path.strip_prefix(current_dir) {
            rel_path.to_string_lossy()
        } else {
            backend_path.to_string_lossy()
        };
        println!(
            "{}. Enter backend project: {}",
            step_num,
            format!("cd {}", relative_path).cyan()
        );
        step_num += 1;
    }

    // Add Codex-specific setup step if needed
    if ai_assistant == "codex" {
        if let Some(frontend_path) = frontend_dir {
            let codex_path = frontend_path.join(".codex");
            let cmd = if cfg!(windows) {
                format!("setx CODEX_HOME \"{}\"", codex_path.display())
            } else {
                format!("export CODEX_HOME=\"{}\"", codex_path.display())
            };
            println!(
                "{}. Set frontend {} environment variable: {}",
                step_num,
                "CODEX_HOME".cyan(),
                cmd.cyan()
            );
            step_num += 1;
        }

        if let Some(backend_path) = backend_dir {
            let codex_path = backend_path.join(".codex");
            let cmd = if cfg!(windows) {
                format!("setx CODEX_HOME \"{}\"", codex_path.display())
            } else {
                format!("export CODEX_HOME=\"{}\"", codex_path.display())
            };
            println!(
                "{}. Set backend {} environment variable: {}",
                step_num,
                "CODEX_HOME".cyan(),
                cmd.cyan()
            );
            step_num += 1;
        }
    }

    // Show paradigm-specific instructions for each project type
    if frontend_dir.is_some() && backend_dir.is_some() && frontend_paradigm == backend_paradigm {
        // Both projects use the same paradigm
        show_paradigm_instructions(frontend_paradigm, step_num, "both projects");
    } else {
        // Different paradigms for frontend and backend, or only one project exists
        if let Some(frontend_path) = frontend_dir {
            if backend_dir.is_some() {
                println!(
                    "{}. Frontend project ({}):",
                    step_num,
                    extract_dir_name(frontend_path)
                );
            }
            show_paradigm_instructions(&frontend_paradigm, step_num, "frontend project");
            step_num += 1;
        }

        if let Some(backend_path) = backend_dir {
            if frontend_dir.is_some() {
                println!(
                    "{}. Backend project ({}):",
                    step_num,
                    extract_dir_name(backend_path)
                );
            }
            show_paradigm_instructions(&backend_paradigm, step_num, "backend project");
            step_num += 1;
        }
    }

    if ai_assistant == "codex" {
        println!();
        println!("{}", "Slash Commands in Codex".yellow().bold());
        println!("{}", "Important note:".yellow().bold());
        println!();
        println!("Custom prompts in Codex do not support arguments yet. You may need to manually specify cross-project notes in each project's prompt files under {}.", ".codex/prompts/".cyan());
        println!();
        println!(
            "For more details, see: {}",
            "https://github.com/openai/codex/issues/2890".cyan()
        );
    }
}

fn show_paradigm_instructions(paradigm: &str, step_num: usize, project_type: &str) {
    let paradigm_clean = paradigm.trim();

    println!();
    println!(
        "{}. {} (Development paradigm: {})",
        step_num,
        "Start with the full-stack workflow".cyan().bold(),
        paradigm_clean.yellow()
    );
    println!();

    match paradigm_clean {
        "none" => {
            println!(
                "   {} {}",
                "Free development mode".cyan().bold(),
                "(No specific development paradigm)".dimmed()
            );
            println!();
            println!("   You selected no development paradigm, and the project has been initialized with base setup.");
            println!("   You can use any preferred development approach and toolchain.");
            println!();
            println!("   Recommended workflow:");
            println!(
                "   {}.1 {} - Analyze requirements and generate implementation guidance",
                step_num,
                "/fsa.analyze".cyan()
            );
            println!("   {}.2 Start implementation", step_num);
        }
        "spec" => {
            println!(
                "   {} {}",
                "Spec-driven development mode".cyan().bold(),
                "(End-to-end delivery workflow)".dimmed()
            );
            println!();
            println!("   A complete spec-driven process suitable for projects requiring structured end-to-end flow.");
            println!();
            println!("   {} Full-stack workflow:", "Recommended".green().bold());
            println!(
                "   {}.1 {} - Analyze full-stack requirements and generate frontend/backend reports",
                step_num,
                "/fsa.analyze".cyan()
            );
            println!("        • Automatically split frontend/backend responsibilities");
            println!("        • Collect inputs required by the Spec paradigm");
            println!("        • Use MCP to read existing codebases");
            println!(
                "   {}.3 {} - Generate spec.md and plan.md",
                step_num,
                "/fsa.plan".cyan()
            );
            println!("        • Based on Spec templates");
            println!("        • Includes detailed specifications and implementation plan");
            println!("        • MCP-enhanced: extract existing code patterns");
            println!();
            println!("   {} Generated documents:", "Output".green());
            println!("   • spec.md - Specification document");
            println!("   • plan.md - Implementation plan");
            println!("   • One analysis report for frontend and backend each");
        }
        _ => {
            // Unknown paradigm, show generic message
            println!("   {} Project is ready", "✓".green());
            println!();
            println!("   Recommended workflow:");
            println!("   {}.1 {} - Analyze requirements", step_num, "/fsa.analyze".cyan());
            println!("   {}.3 {} - Generate implementation plan", step_num, "/fsa.plan".cyan());
        }
    }

    println!();
    println!("   {} Full-stack capabilities:", "💡".cyan());
    println!("   • Automatically generate analysis and paradigm docs for frontend and backend");
    println!("   • Coordinate API contracts and data models");
    println!("   • Synchronize updates across repositories");
    println!("   • MCP integration: enrich implementation context from existing codebases");
}
