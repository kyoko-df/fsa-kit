use crate::{banner, step_tracker::StepTracker, utils};
use colored::*;
use std::path::PathBuf;
use std::path::Path;
use std::process::Command;

pub async fn run(
    frontend_dir: Option<String>,
    backend_dir: Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    banner::show_banner();
    println!(
        "{}",
        "Checking full-stack development environment...".bold()
    );
    println!();

    let mut tracker = StepTracker::new("Full-Stack Environment Check".to_string());

    // Add all check steps
    tracker.add("check-system", "Check system requirements");
    tracker.add("check-git", "Check Git");
    tracker.add("check-node", "Check Node.js");
    tracker.add("check-ai-tools", "Check AI tools");
    tracker.add("check-project", "Check project structure");
    tracker.add("verify", "Verify configuration");

    // Step 1: Check system requirements
    tracker.start("check-system", Some("checking"));
    check_system_requirements(&mut tracker)?;
    tracker.complete("check-system", Some("ok"));

    // Step 2: Check Git
    tracker.start("check-git", Some("checking"));
    check_git(&mut tracker)?;
    tracker.complete("check-git", Some("ok"));

    // Step 3: Check Node.js
    tracker.start("check-node", Some("checking"));
    check_nodejs(&mut tracker)?;
    tracker.complete("check-node", Some("ok"));

    // Step 4: Check AI tools
    tracker.start("check-ai-tools", Some("checking"));
    check_ai_tools(&mut tracker)?;
    tracker.complete("check-ai-tools", Some("ok"));

    // Step 5: Check project structure
    tracker.start("check-project", Some("checking"));
    check_project_structure(
        &mut tracker,
        frontend_dir.as_deref(),
        backend_dir.as_deref(),
    )?;
    tracker.complete("check-project", Some("ok"));

    // Step 6: Verify configuration
    tracker.start("verify", Some("verifying"));
    verify_configuration(&mut tracker)?;
    tracker.complete("verify", Some("ok"));

    tracker.render();

    println!();
    println!(
        "{}",
        "✓ Full-stack development environment check complete!"
            .bold()
            .green()
    );
    println!();
    show_next_steps(frontend_dir.as_deref(), backend_dir.as_deref());

    Ok(())
}

/// Check system requirements
fn check_system_requirements(_tracker: &mut StepTracker) -> Result<(), Box<dyn std::error::Error>> {
    println!("  {} Checking system requirements...", "→".cyan());

    println!(
        "    {} Operating System: {}",
        "✓".green(),
        std::env::consts::OS
    );

    let writable = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(".fsa_setup_write_check.tmp")
        .map(|_| {
            let _ = std::fs::remove_file(".fsa_setup_write_check.tmp");
            true
        })
        .unwrap_or(false);
    if writable {
        println!("    {} Workspace write permission: OK", "✓".green());
    } else {
        println!("    {} Workspace write permission: failed", "⚠".yellow());
    }

    if utils::check_tool("df") {
        if let Some(df_line) = command_output("df", &["-h", "."])
            .and_then(|out| out.lines().nth(1).map(|s| s.to_string()))
        {
            println!("    {} Disk status: {}", "✓".green(), df_line.trim());
        } else {
            println!("    {} Disk status: unable to read", "ℹ".blue());
        }
    } else {
        println!("    {} Disk status: 'df' unavailable", "ℹ".blue());
    }

    if utils::check_tool("sysctl") {
        let mem = command_output("sysctl", &["-n", "hw.memsize"]);
        if let Some(mem_bytes) = mem.and_then(|v| v.trim().parse::<u64>().ok()) {
            let gib = mem_bytes as f64 / 1024_f64 / 1024_f64 / 1024_f64;
            println!("    {} Memory: {:.1} GiB", "✓".green(), gib);
        } else {
            println!("    {} Memory: unable to read", "ℹ".blue());
        }
    } else {
        println!("    {} Memory check skipped", "ℹ".blue());
    }

    Ok(())
}

/// Check Git
fn check_git(_tracker: &mut StepTracker) -> Result<(), Box<dyn std::error::Error>> {
    println!("  {} Checking Git...", "→".cyan());

    if utils::check_tool("git") {
        let version = command_output("git", &["--version"]).unwrap_or_else(|| "unknown".to_string());
        println!("    {} {}", "✓".green(), version.trim());
    } else {
        println!("    {} Git not found", "⚠".yellow());
        println!("    {} Install from: https://git-scm.com/", "→".cyan());
        return Ok(());
    }

    let user_name = command_output("git", &["config", "--global", "--get", "user.name"])
        .unwrap_or_default();
    let user_email = command_output("git", &["config", "--global", "--get", "user.email"])
        .unwrap_or_default();
    let default_branch = command_output("git", &["config", "--global", "--get", "init.defaultBranch"])
        .unwrap_or_default();

    if user_name.trim().is_empty() {
        println!("    {} git user.name is not set", "⚠".yellow());
    } else {
        println!("    {} git user.name: {}", "✓".green(), user_name.trim());
    }

    if user_email.trim().is_empty() {
        println!("    {} git user.email is not set", "⚠".yellow());
    } else {
        println!("    {} git user.email: {}", "✓".green(), user_email.trim());
    }

    if default_branch.trim().is_empty() {
        println!("    {} git init.defaultBranch is not set", "ℹ".blue());
    } else {
        println!(
            "    {} git init.defaultBranch: {}",
            "✓".green(),
            default_branch.trim()
        );
    }

    Ok(())
}

/// Check Node.js
fn check_nodejs(_tracker: &mut StepTracker) -> Result<(), Box<dyn std::error::Error>> {
    println!("  {} Checking Node.js...", "→".cyan());

    if utils::check_tool("node") {
        let version = command_output("node", &["--version"]).unwrap_or_else(|| "unknown".to_string());
        println!("    {} Node.js {}", "✓".green(), version.trim());
    } else {
        println!("    {} Node.js not found", "⚠".yellow());
        println!("    {} Install from: https://nodejs.org/", "→".cyan());
    }

    if utils::check_tool("npm") {
        let npm_version = command_output("npm", &["--version"]).unwrap_or_else(|| "unknown".to_string());
        println!("    {} npm {}", "✓".green(), npm_version.trim());
        let registry = command_output("npm", &["config", "get", "registry"]).unwrap_or_default();
        if registry.trim().is_empty() {
            println!("    {} npm registry: unavailable", "ℹ".blue());
        } else {
            println!("    {} npm registry: {}", "✓".green(), registry.trim());
        }
    } else {
        println!("    {} npm not found", "ℹ".blue());
    }

    if utils::check_tool("yarn") {
        let yarn_version = command_output("yarn", &["--version"]).unwrap_or_else(|| "unknown".to_string());
        println!("    {} yarn {}", "✓".green(), yarn_version.trim());
    } else {
        println!("    {} yarn not found", "ℹ".blue());
    }

    if utils::check_tool("pnpm") {
        let pnpm_version = command_output("pnpm", &["--version"]).unwrap_or_else(|| "unknown".to_string());
        println!("    {} pnpm {}", "✓".green(), pnpm_version.trim());
    } else {
        println!("    {} pnpm not found", "ℹ".blue());
    }

    Ok(())
}

/// Check AI tools
fn check_ai_tools(_tracker: &mut StepTracker) -> Result<(), Box<dyn std::error::Error>> {
    println!("  {} Checking AI tools...", "→".cyan());

    if utils::check_tool("claude") {
        let version = command_output("claude", &["--version"]).unwrap_or_else(|| "available".to_string());
        println!("    {} Claude Code: {}", "✓".green(), version.trim());
    } else {
        println!("    {} Claude Code not found", "ℹ".blue());
        println!(
            "    {} Install from: https://docs.anthropic.com/",
            "→".cyan()
        );
    }

    if utils::check_tool("codex") {
        let version = command_output("codex", &["--version"]).unwrap_or_else(|| "available".to_string());
        println!("    {} Codex: {}", "✓".green(), version.trim());
    } else {
        println!("    {} Codex not found", "ℹ".blue());
    }

    let mcp_path = Path::new(".mcp.json");
    if mcp_path.exists() {
        println!("    {} Found .mcp.json", "✓".green());
    } else {
        println!("    {} .mcp.json not found", "ℹ".blue());
    }

    if utils::check_tool("uvx") {
        println!("    {} uvx is available", "✓".green());
    } else {
        println!("    {} uvx not found", "ℹ".blue());
    }

    Ok(())
}

/// Check project structure
fn check_project_structure(
    _tracker: &mut StepTracker,
    frontend_dir: Option<&str>,
    backend_dir: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("  {} Checking project structure...", "→".cyan());

    if let Some(dir) = frontend_dir {
        inspect_project_dir("Frontend", dir);
    }

    if let Some(dir) = backend_dir {
        inspect_project_dir("Backend", dir);
    }

    if frontend_dir.is_none() && backend_dir.is_none() {
        inspect_project_dir("Current", ".");
    }

    Ok(())
}

/// Verify configuration
fn verify_configuration(_tracker: &mut StepTracker) -> Result<(), Box<dyn std::error::Error>> {
    println!("  {} Verifying configuration...", "→".cyan());

    if utils::check_tool("git") {
        let has_name = command_output("git", &["config", "--global", "--get", "user.name"])
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false);
        let has_email = command_output("git", &["config", "--global", "--get", "user.email"])
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false);
        if has_name && has_email {
            println!("    {} Git identity: OK", "✓".green());
        } else {
            println!("    {} Git identity: incomplete", "⚠".yellow());
        }
    }

    if utils::check_tool("node") {
        println!("    {} Node.js runtime: OK", "✓".green());
    }

    let has_ai_tool = utils::check_tool("claude") || utils::check_tool("codex");
    if has_ai_tool {
        println!("    {} AI tools: at least one available", "✓".green());
    } else {
        println!("    {} AI tools: Not configured", "ℹ".blue());
    }

    let fsa_project_info = Path::new(".fsa").join("project-info.json");
    if fsa_project_info.exists() {
        println!("    {} .fsa/project-info.json: found", "✓".green());
    } else {
        println!("    {} .fsa/project-info.json: not found", "ℹ".blue());
    }

    Ok(())
}

/// Show next steps
fn show_next_steps(frontend_dir: Option<&str>, backend_dir: Option<&str>) {
    println!("{}", "Next Steps:".cyan().bold());
    println!();

    let mut step = 1;

    if frontend_dir.is_none() && backend_dir.is_none() {
        println!("{}. Initialize your project:", step);
        println!(
            "   {}",
            "fsa init --frontend-dir ./frontend --backend-dir ./backend".cyan()
        );
        step += 1;
    }

    if let Some(dir) = frontend_dir {
        println!("{}. Go to frontend directory:", step);
        println!("   {}", format!("cd {}", dir).cyan());
        step += 1;
    }

    if let Some(dir) = backend_dir {
        println!("{}. Go to backend directory:", step);
        println!("   {}", format!("cd {}", dir).cyan());
        step += 1;
    }

    println!("{}. Start development:", step);

    println!("   {}", "/fsa.analyze       # Analyze requirements".cyan());
    println!("   {}", "/fsa.plan          # Generate paradigm plan inputs".cyan());
    println!();

    println!("{}", "Documentation:".cyan().bold());
    println!("  📖 Quick Start: ./docs/getting-started.md");
    println!("  🎨 Workflow: ./docs/workflow-simple.md");
    println!("  📋 Commands: Run 'fsa --help'");
    println!();
}

fn command_output(command: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(command).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if stdout.is_empty() {
        return None;
    }
    Some(stdout)
}

fn inspect_project_dir(label: &str, dir: &str) {
    println!("    {} {} directory: {}", "→".cyan(), label, dir);
    let path = PathBuf::from(dir);
    if !path.exists() {
        println!("      {} Directory not found", "⚠".yellow());
        return;
    }

    if !path.is_dir() {
        println!("      {} Path is not a directory", "⚠".yellow());
        return;
    }

    println!("      {} Directory exists", "✓".green());

    let manifests = [
        "package.json",
        "Cargo.toml",
        "go.mod",
        "pyproject.toml",
        "pom.xml",
    ];

    let found_manifests: Vec<&str> = manifests
        .iter()
        .copied()
        .filter(|name| path.join(name).exists())
        .collect();

    if found_manifests.is_empty() {
        println!("      {} Build manifest: not found", "ℹ".blue());
    } else {
        println!(
            "      {} Build manifests: {}",
            "✓".green(),
            found_manifests.join(", ")
        );
    }

    if path.join(".fsa").exists() {
        println!("      {} .fsa directory found", "✓".green());
    } else {
        println!("      {} .fsa directory not found", "ℹ".blue());
    }

    let agent_dirs = [".claude", ".codex"];
    let found_agents: Vec<&str> = agent_dirs
        .iter()
        .copied()
        .filter(|name| path.join(name).exists())
        .collect();
    if found_agents.is_empty() {
        println!("      {} Agent config directory not found", "ℹ".blue());
    } else {
        println!(
            "      {} Agent config directories: {}",
            "✓".green(),
            found_agents.join(", ")
        );
    }
}
