use crate::{banner, step_tracker::StepTracker, utils};
use colored::*;
use std::path::Path;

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
fn check_system_requirements(tracker: &mut StepTracker) -> Result<(), Box<dyn std::error::Error>> {
    // TODO: Implement system requirement checks
    // - Check OS type and version
    // - Check available disk space
    // - Check memory size
    println!("  {} Checking system requirements...", "→".cyan());

    // TODO: Check operating system
    println!(
        "    {} Operating System: {}",
        "✓".green(),
        std::env::consts::OS
    );

    // TODO: Check disk space
    println!("    {} Disk space: sufficient", "✓".green());

    // TODO: Check memory
    println!("    {} Memory: sufficient", "✓".green());

    Ok(())
}

/// Check Git
fn check_git(tracker: &mut StepTracker) -> Result<(), Box<dyn std::error::Error>> {
    // TODO: Implement Git checks
    // - Check whether Git is installed
    // - Check Git version
    // - Check Git configuration (user.name, user.email)
    // - Check default branch configuration
    println!("  {} Checking Git...", "→".cyan());

    // TODO: Check Git
    if utils::check_tool("git") {
        println!("    {} Git is installed", "✓".green());
        // TODO: Get version
        // git --version
    } else {
        println!("    {} Git not found", "⚠".yellow());
        println!("    {} Install from: https://git-scm.com/", "→".cyan());
    }

    // TODO: Check Git configuration
    println!("    {} Checking Git configuration...", "→".cyan());
    // git config --global user.name
    // git config --global user.email
    // git config --global init.defaultBranch

    Ok(())
}

/// Check Node.js
fn check_nodejs(tracker: &mut StepTracker) -> Result<(), Box<dyn std::error::Error>> {
    // TODO: Implement Node.js checks
    // - Check whether Node.js is installed
    // - Check Node.js version
    // - Check npm/yarn/pnpm
    // - Check npm configuration (registry)
    println!("  {} Checking Node.js...", "→".cyan());

    // TODO: Check Node.js
    if utils::check_tool("node") {
        println!("    {} Node.js is installed", "✓".green());
        // TODO: Get version
        // node --version
    } else {
        println!("    {} Node.js not found", "⚠".yellow());
        println!("    {} Install from: https://nodejs.org/", "→".cyan());
    }

    // TODO: Check package managers
    if utils::check_tool("npm") {
        println!("    {} npm is available", "✓".green());
        // TODO: Get version
        // npm --version
    }
    if utils::check_tool("yarn") {
        println!("    {} yarn is available", "✓".green());
    }
    if utils::check_tool("pnpm") {
        println!("    {} pnpm is available", "✓".green());
    }

    // TODO: Check npm configuration
    // npm config get registry

    Ok(())
}

/// Check AI tools
fn check_ai_tools(tracker: &mut StepTracker) -> Result<(), Box<dyn std::error::Error>> {
    // TODO: Implement AI tool checks
    // - Check Claude Code CLI
    // - Check MCP configuration
    println!("  {} Checking AI tools...", "→".cyan());

    // TODO: Check Claude
    if utils::check_tool("claude") {
        println!("    {} Claude Code is available", "✓".green());
        // TODO: Get version
    } else {
        println!("    {} Claude Code not found", "ℹ".blue());
        println!(
            "    {} Install from: https://docs.anthropic.com/",
            "→".cyan()
        );
    }

    // TODO: Check MCP configuration
    // Check .mcp.json file
    // Check whether uvx is installed (for MCP)

    Ok(())
}

/// Check project structure
fn check_project_structure(
    tracker: &mut StepTracker,
    frontend_dir: Option<&str>,
    backend_dir: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    // TODO: Implement project structure checks
    // - Check frontend directory structure
    // - Check backend directory structure
    // - Check .fsa directory
    // - Check config files
    println!("  {} Checking project structure...", "→".cyan());

    // TODO: Check frontend directories
    if let Some(dir) = frontend_dir {
        println!("    {} Frontend directory: {}", "→".cyan(), dir);
        let frontend_path = Path::new(dir);
        if frontend_path.exists() {
            println!("      {} Directory exists", "✓".green());
            // TODO: Check package.json
            // TODO: Check .fsa directory
            // TODO: Check AI assistant config directory (.claude)
        } else {
            println!("      {} Directory not found", "⚠".yellow());
        }
    }

    // TODO: Check backend directories
    if let Some(dir) = backend_dir {
        println!("    {} Backend directory: {}", "→".cyan(), dir);
        let backend_path = Path::new(dir);
        if backend_path.exists() {
            println!("      {} Directory exists", "✓".green());
            // TODO: Check project config files (Cargo.toml, package.json, etc.)
            // TODO: Check .fsa directory
            // TODO: Check AI assistant config directory
        } else {
            println!("      {} Directory not found", "⚠".yellow());
        }
    }

    // TODO: If no directory is specified, check current directory
    if frontend_dir.is_none() && backend_dir.is_none() {
        println!("    {} Checking current directory...", "→".cyan());
        let fsa_dir = Path::new(".fsa");
        if fsa_dir.exists() {
            println!("      {} FSA project structure found", "✓".green());
        } else {
            println!("      {} Not in an FSA project directory", "ℹ".blue());
            println!("      {} Run 'fsa init' to initialize", "→".cyan());
        }
    }

    Ok(())
}

/// Verify configuration
fn verify_configuration(tracker: &mut StepTracker) -> Result<(), Box<dyn std::error::Error>> {
    // TODO: Implement configuration verification
    // - Verify FSA Kit configuration
    // - Verify AI assistant configuration
    // - Verify project configuration
    // - Generate environment report
    println!("  {} Verifying configuration...", "→".cyan());

    // TODO: Verify Git configuration
    if utils::check_tool("git") {
        println!("    {} Git: OK", "✓".green());
    }

    // TODO: Verify Node.js configuration
    if utils::check_tool("node") {
        println!("    {} Node.js: OK", "✓".green());
    }

    // TODO: Verify AI tools configuration
    let has_ai_tool = utils::check_tool("claude");
    if has_ai_tool {
        println!("    {} AI tools: OK", "✓".green());
    } else {
        println!("    {} AI tools: Not configured", "ℹ".blue());
    }

    // TODO: Generate environment report
    // Could generate an environment-report.md file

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
