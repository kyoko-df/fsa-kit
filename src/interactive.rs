use colored::*;
use indexmap::IndexMap;
use inquire::{Autocomplete, Confirm, Select, Text};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Path autocompleter for directory paths
#[derive(Default, Clone)]
struct PathCompleter;

impl Autocomplete for PathCompleter {
    fn get_suggestions(&mut self, input: &str) -> Result<Vec<String>, inquire::CustomUserError> {
        let mut suggestions = Vec::new();

        // Handle empty input - show current directory contents
        if input.is_empty() {
            if let Ok(entries) = fs::read_dir(".") {
                for entry in entries.flatten() {
                    if let Ok(file_type) = entry.file_type() {
                        if file_type.is_dir() {
                            if let Some(name) = entry.file_name().to_str() {
                                suggestions.push(format!("./{}", name));
                            }
                        }
                    }
                }
            }
            return Ok(suggestions);
        }

        // Split by comma to handle multiple paths
        let parts: Vec<&str> = input.split(',').collect();
        let current_input = parts.last().unwrap_or(&"").trim();

        // If current input is empty after comma, suggest relative paths
        if current_input.is_empty() {
            return Ok(vec!["./".to_string(), "../".to_string()]);
        }

        // Determine the directory to search and the prefix to match
        let (search_dir, prefix) = if current_input.contains('/') {
            let path = Path::new(current_input);
            let parent = path.parent().unwrap_or(Path::new("."));
            let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            (parent.to_path_buf(), file_name.to_string())
        } else {
            (PathBuf::from("."), current_input.to_string())
        };

        // Read directory and find matching entries
        if let Ok(entries) = fs::read_dir(&search_dir) {
            for entry in entries.flatten() {
                if let Ok(file_type) = entry.file_type() {
                    if file_type.is_dir() {
                        if let Some(name) = entry.file_name().to_str() {
                            if name.starts_with(&prefix) || prefix.is_empty() {
                                let suggestion = if search_dir == Path::new(".") {
                                    format!("./{}", name)
                                } else {
                                    let base = search_dir.to_string_lossy();
                                    format!("{}/{}", base, name)
                                };
                                suggestions.push(suggestion);
                            }
                        }
                    }
                }
            }
        }

        // Sort suggestions
        suggestions.sort();

        // Limit to 10 suggestions to avoid overwhelming the user
        suggestions.truncate(10);

        Ok(suggestions)
    }

    fn get_completion(
        &mut self,
        input: &str,
        highlighted_suggestion: Option<String>,
    ) -> Result<inquire::autocompletion::Replacement, inquire::CustomUserError> {
        // If there's a highlighted suggestion, use it for completion
        if let Some(suggestion) = highlighted_suggestion {
            // Handle multiple paths separated by commas
            let parts: Vec<&str> = input.split(',').collect();
            if parts.len() > 1 {
                // Replace only the last part
                let mut new_parts: Vec<String> = parts[..parts.len() - 1]
                    .iter()
                    .map(|s| s.trim().to_string())
                    .collect();
                new_parts.push(suggestion);
                return Ok(inquire::autocompletion::Replacement::Some(
                    new_parts.join(", "),
                ));
            } else {
                return Ok(inquire::autocompletion::Replacement::Some(suggestion));
            }
        }

        // If no highlighted suggestion, try to find common prefix for all suggestions
        let suggestions = self.get_suggestions(input)?;
        if suggestions.is_empty() {
            return Ok(inquire::autocompletion::Replacement::None);
        }

        // If only one suggestion, use it directly
        if suggestions.len() == 1 {
            let suggestion = &suggestions[0];
            let parts: Vec<&str> = input.split(',').collect();
            if parts.len() > 1 {
                let mut new_parts: Vec<String> = parts[..parts.len() - 1]
                    .iter()
                    .map(|s| s.trim().to_string())
                    .collect();
                new_parts.push(suggestion.clone());
                return Ok(inquire::autocompletion::Replacement::Some(
                    new_parts.join(", "),
                ));
            } else {
                return Ok(inquire::autocompletion::Replacement::Some(
                    suggestion.clone(),
                ));
            }
        }

        // Multiple suggestions - find common prefix
        let first = &suggestions[0];
        let mut common_prefix = first.clone();

        for suggestion in &suggestions[1..] {
            let mut new_prefix = String::new();
            for (c1, c2) in common_prefix.chars().zip(suggestion.chars()) {
                if c1 == c2 {
                    new_prefix.push(c1);
                } else {
                    break;
                }
            }
            common_prefix = new_prefix;
            if common_prefix.is_empty() {
                break;
            }
        }

        // Only use common prefix if it's longer than current input
        let current_input = input.split(',').last().unwrap_or("").trim();
        if common_prefix.len() > current_input.len() {
            let parts: Vec<&str> = input.split(',').collect();
            if parts.len() > 1 {
                let mut new_parts: Vec<String> = parts[..parts.len() - 1]
                    .iter()
                    .map(|s| s.trim().to_string())
                    .collect();
                new_parts.push(common_prefix);
                return Ok(inquire::autocompletion::Replacement::Some(
                    new_parts.join(", "),
                ));
            } else {
                return Ok(inquire::autocompletion::Replacement::Some(common_prefix));
            }
        }

        Ok(inquire::autocompletion::Replacement::None)
    }
}

/// Strip ANSI escape sequences from a string
pub fn strip_ansi_codes(input: &str) -> String {
    let mut result = String::new();
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            // Skip ANSI escape sequence
            if let Some(&'[') = chars.peek() {
                chars.next(); // skip '['
                              // Skip until we find a non-parameter character
                while let Some(&next_ch) = chars.peek() {
                    if next_ch.is_ascii_alphabetic() || next_ch == '@' {
                        chars.next(); // skip the final character
                        break;
                    }
                    chars.next(); // skip parameter characters
                }
            }
        } else {
            result.push(ch);
        }
    }

    result
}

/// Detect if the input is a Git URL
fn is_git_url(input: &str) -> bool {
    input.starts_with("git@")
        || input.starts_with("https://github.com/")
        || input.starts_with("http://github.com/")
        || input.starts_with("git+ssh://")
        || input.starts_with("ssh://")
        || (input.contains("@") && input.contains(":"))
}

/// Extract directory name from Git URL
fn extract_repo_name_from_url(git_url: &str) -> String {
    // Remove .git suffix if present
    let url = git_url.trim_end_matches(".git");

    // For SSH URLs like git@github.com:user/repo
    if url.starts_with("git@") {
        if let Some(last_colon) = url.rfind(':') {
            let repo_path = &url[last_colon + 1..];
            if let Some(last_slash) = repo_path.rfind('/') {
                return repo_path[last_slash + 1..].to_string();
            } else {
                return repo_path.to_string();
            }
        }
    }

    // For HTTPS URLs
    if let Some(last_slash) = url.rfind('/') {
        return url[last_slash + 1..].to_string();
    }

    // Fallback
    url.to_string()
}

/// Clone Git repository to current directory and return the cloned directory path
fn clone_git_repository(git_url: &str) -> anyhow::Result<String> {
    let repo_name = extract_repo_name_from_url(git_url);
    let target_dir = Path::new(&repo_name);

    // Check if directory already exists
    if target_dir.exists() {
        return Err(anyhow::anyhow!(
            "Directory '{}' already exists. Please remove it or choose another location.",
            repo_name
        ));
    }

    println!("{}", "Cloning repository...".cyan());
    println!("{} {}", "URL:".dimmed(), git_url);
    println!("{} {}", "To:".dimmed(), repo_name);

    // Execute git clone
    let output = Command::new("git")
        .arg("clone")
        .arg(git_url)
        .arg(&repo_name)
        .output()
        .map_err(|e| anyhow::anyhow!("Failed to run git clone: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow::anyhow!("Git clone failed: {}", stderr.trim()));
    }

    // Get absolute path of cloned repository
    let absolute_path = std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(&repo_name);

    println!("{} {}", "✓ Repository cloned to".green(), absolute_path.display());

    Ok(absolute_path.to_string_lossy().to_string())
}

/// Normalize a directory path - converts relative paths to absolute paths and canonicalizes them
fn normalize_directory_path(path_str: &str) -> String {
    let path = Path::new(path_str);

    // Try to canonicalize the path to resolve ./ and ../ properly
    if let Ok(canonical_path) = path.canonicalize() {
        return canonical_path.to_string_lossy().to_string();
    }

    // If canonicalize fails (e.g., path doesn't exist yet), manually resolve
    if path.is_absolute() {
        path_str.to_string()
    } else {
        // Convert relative path to absolute path
        if let Ok(current_dir) = std::env::current_dir() {
            let absolute_path = current_dir.join(path);
            // Try to canonicalize the joined path
            if let Ok(canonical) = absolute_path.canonicalize() {
                canonical.to_string_lossy().to_string()
            } else {
                // Manually clean up ./ and ../ if canonicalize fails
                clean_path(&absolute_path)
            }
        } else {
            path_str.to_string()
        }
    }
}

/// Manually clean up path components like ./ and ../
fn clean_path(path: &Path) -> String {
    let mut components = Vec::new();

    for component in path.components() {
        match component {
            std::path::Component::CurDir => {
                // Skip current directory (.)
                continue;
            }
            std::path::Component::ParentDir => {
                // Go up one directory (..)
                if !components.is_empty() {
                    components.pop();
                }
            }
            _ => {
                components.push(component);
            }
        }
    }

    // Reconstruct the path
    let mut result = PathBuf::new();
    for component in components {
        result.push(component);
    }

    result.to_string_lossy().to_string()
}

/// Parse comma-separated input and process each path (Git URL or directory)
fn parse_project_paths(input: &str) -> anyhow::Result<Vec<String>> {
    let mut projects = Vec::new();

    // Split by comma and trim whitespace
    for path_str in input.split(',') {
        let trimmed = path_str.trim();
        if trimmed.is_empty() {
            continue;
        }

        // Check if it's a Git URL
        let project_path = if is_git_url(trimmed) {
            clone_git_repository(trimmed)?
        } else {
            normalize_directory_path(trimmed)
        };

        projects.push(project_path);
    }

    if projects.is_empty() {
        return Err(anyhow::anyhow!("At least one valid project path is required"));
    }

    Ok(projects)
}

/// Extract just the directory name from a path for display purposes
fn extract_dir_name(path_str: &str) -> String {
    let path = Path::new(path_str);
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(path_str)
        .to_string()
}

pub fn select_with_arrows(
    options: &IndexMap<&str, &str>,
    prompt: &str,
    default_key: Option<&str>,
) -> anyhow::Result<String> {
    let option_keys: Vec<&str> = options.keys().cloned().collect();

    // Create options for inquire with descriptions
    let select_options: Vec<String> = option_keys
        .iter()
        .map(|&key| {
            let description = options.get(key).unwrap_or(&"");
            format!("{} ({})", key.cyan(), description.dimmed())
        })
        .collect();

    let mut select = Select::new(prompt, select_options);

    // Set default if provided
    if let Some(default) = default_key {
        if let Some(default_index) = option_keys.iter().position(|&x| x == default) {
            select = select.with_starting_cursor(default_index);
        }
    }

    // Prompt user for selection
    let selected_option = select.prompt()?;

    // Extract the key from the selected option (strip ANSI colors)
    let selected_key = selected_option
        .split(' ')
        .next()
        .ok_or_else(|| anyhow::anyhow!("Invalid selection format"))?
        .trim_end_matches(')'); // Remove trailing ')' if present

    // Additional cleanup: strip any ANSI escape sequences
    let selected_key = strip_ansi_codes(&selected_key);

    Ok(selected_key.to_string())
}

/// Select a single AI agent
pub fn select_ai_agent(
    options: &IndexMap<&str, &str>,
    prompt: &str,
    default_keys: Option<Vec<&str>>,
) -> anyhow::Result<String> {
    let default_key = default_keys.as_ref().and_then(|keys| keys.first().copied());

    let selected = select_with_arrows(options, prompt, default_key)?;

    Ok(selected)
}

pub fn text_input(prompt: &str, default: Option<&str>) -> anyhow::Result<String> {
    let mut text = Text::new(prompt);

    if let Some(default_value) = default {
        text = text.with_default(default_value);
    }

    text.prompt()
        .map_err(|e| anyhow::anyhow!("Input error: {}", e))
}

pub fn confirm(prompt: &str, default: bool) -> anyhow::Result<bool> {
    inquire::Confirm::new(prompt)
        .with_default(default)
        .prompt()
        .map_err(|e| anyhow::anyhow!("Confirmation error: {}", e))
}

pub fn select_project_directories() -> anyhow::Result<(Option<Vec<String>>, Option<Vec<String>>)> {
    println!("{}", "Select project components to configure".cyan().bold());
    println!();

    let mut frontend_projects = Vec::new();
    let mut backend_projects = Vec::new();

    // Ask about Frontend projects
    let create_frontend = Confirm::new("Configure frontend projects?")
        .with_default(true)
        .prompt()?;

    if create_frontend {
        let dir_paths = Text::new("Frontend project paths (relative paths supported):")
            .with_default("./frontend")
            .with_placeholder("Example: ./frontend, ../web-ui, /Users/xxx/Develop/web-ui")
            .with_help_message("Supports relative and absolute paths, separated by commas")
            .with_autocomplete(PathCompleter::default())
            .prompt()?;

        frontend_projects = parse_project_paths(&dir_paths)?;
    }

    // Ask about Backend projects
    let create_backend = Confirm::new("Configure backend projects?")
        .with_default(true)
        .prompt()?;

    if create_backend {
        let dir_paths = Text::new("Backend project paths (relative paths supported):")
            .with_default("./backend")
            .with_placeholder("Example: ./backend, ../api-server, /Users/xxx/Develop/api-server")
            .with_help_message("Supports relative and absolute paths, separated by commas")
            .with_autocomplete(PathCompleter::default())
            .prompt()?;

        backend_projects = parse_project_paths(&dir_paths)?;
    }

    if frontend_projects.is_empty() && backend_projects.is_empty() {
        return Err(anyhow::anyhow!(
            "You must select at least one project to configure"
        ));
    }

    Ok((
        if frontend_projects.is_empty() {
            None
        } else {
            Some(frontend_projects)
        },
        if backend_projects.is_empty() {
            None
        } else {
            Some(backend_projects)
        },
    ))
}
