use crate::{
    banner,
    step_tracker::StepTracker,
    utils,
};
use colored::*;
use std::path::Path;

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    banner::show_banner();
    println!("{}", "Checking installed tools...".bold());
    println!();

    let mut tracker = StepTracker::new("Checking available tools".to_string());

    // Add all tools to check
    let tools = [
        ("git", "Git version control"),
        ("claude", "Claude Code"),
        ("codex", "Codex (OpenAI)"),
    ];

    for (tool, description) in &tools {
        tracker.add(tool, description);
    }

    let mut any_available = false;
    let mut git_ok = false;

    // Check each tool
    for (tool, _) in &tools {
        if utils::check_tool(tool) {
            tracker.complete(tool, Some("available"));
            any_available = true;
            if *tool == "git" {
                git_ok = true;
            }
        } else {
            tracker.error(tool, Some("not found"));
        }
    }

    tracker.render();

    println!();
    println!("{}", "FSA Kit CLI is ready!".bold().green());

    if !git_ok {
        println!("{}", "Tip: Install git for version control workflows".dimmed());
    }

    if !any_available {
        println!("{}", "Tip: Install an AI assistant for the best experience".dimmed());
    }

    println!();
    println!("{}", "Checking project structure...".bold());

    let fsa_dir = Path::new(".fsa");
    let analysis_dir = fsa_dir.join("analysis");
    let technical_solution = analysis_dir.join("technical-solution.md");
    let expected_analysis_docs = [
        "requirements.md",
        "01-requirement-split.md",
        "02-reference-code.md",
        "03-implementation-summary.md",
        "analysis-report.md",
    ];

    if fsa_dir.exists() {
        println!("{} {}", "✓".green(), "Found FSA project structure");
        if !analysis_dir.exists() {
            println!("{} {}", "ℹ".yellow(), "Analysis directory not found");
            println!("  {}", "Run /analyze to generate analysis documents".dimmed());
        } else {
            let found_docs: Vec<&str> = expected_analysis_docs
                .iter()
                .copied()
                .filter(|name| analysis_dir.join(name).exists())
                .collect();
            let missing_docs: Vec<&str> = expected_analysis_docs
                .iter()
                .copied()
                .filter(|name| !analysis_dir.join(name).exists())
                .collect();

            if found_docs.is_empty() {
                println!("{} {}", "ℹ".yellow(), "No analysis documents generated yet");
                println!("  {}", "Run /analyze to generate analysis documents".dimmed());
            } else {
                println!(
                    "{} Found analysis documents: {}",
                    "✓".green(),
                    found_docs.join(", ")
                );
            }

            if !missing_docs.is_empty() {
                println!(
                    "{} Missing analysis documents: {}",
                    "ℹ".yellow(),
                    missing_docs.join(", ")
                );
            }

            if technical_solution.exists() {
                println!("{} {}", "✓".green(), "Found legacy technical-solution.md");
            }
        }
    } else {
        println!("{} {}", "ℹ".yellow(), "Not in an FSA project directory");
        println!("  {}", "Run 'fsa init' to initialize the project".dimmed());
    }

    Ok(())
}
