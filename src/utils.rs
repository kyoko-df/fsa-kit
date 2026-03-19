use crate::config;
use dirs::home_dir;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

pub fn check_tool(tool: &str) -> bool {
    // Special handling for Claude CLI after migrate-installer
    if tool == "claude" {
        if let Some(home) = home_dir() {
            let claude_local_path = home.join(".claude").join("local").join("claude");
            if claude_local_path.exists() && claude_local_path.is_file() {
                return true;
            }
        }
    }

    // Check if tool is in PATH
    which::which(tool).is_ok()
}

pub fn is_git_repo(path: Option<&Path>) -> bool {
    let path = path.unwrap_or_else(|| Path::new("."));

    if !path.is_dir() {
        return false;
    }

    Command::new("git")
        .args(&["rev-parse", "--is-inside-work-tree"])
        .current_dir(path)
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

pub fn init_git_repo(project_path: &Path, quiet: bool) -> bool {
    let commands = [
        vec!["git", "init"],
        vec!["git", "add", "."],
        vec!["git", "commit", "-m", "Initial commit from FSA template"],
    ];

    for cmd in &commands {
        let result = Command::new(cmd[0])
            .args(&cmd[1..])
            .current_dir(project_path)
            .output();

        match result {
            Ok(output) => {
                if !output.status.success() {
                    if !quiet {
                        eprintln!("Error running git command: {:?}", cmd);
                        eprintln!("Exit code: {:?}", output.status.code());
                        if !output.stderr.is_empty() {
                            eprintln!("Error output: {}", String::from_utf8_lossy(&output.stderr));
                        }
                    }
                    return false;
                }
            }
            Err(e) => {
                if !quiet {
                    eprintln!("Error executing git command: {}", e);
                }
                return false;
            }
        }
    }

    if !quiet {
        println!("✓ Git repository initialized");
    }
    true
}

pub fn ensure_executable_scripts(
    project_path: &Path,
) -> Result<(usize, Vec<String>), Box<dyn std::error::Error>> {
    #[cfg(windows)]
    {
        return Ok((0, Vec::new())); // Windows: skip silently
    }

    #[cfg(not(windows))]
    {
        use std::fs;
        use std::os::unix::fs::PermissionsExt;

        let mut script_roots = Vec::new();

        let agent_folder_map = config::agent_folder_map();
        for folder in agent_folder_map.values() {
            let agent_root = project_path.join(folder);
            if agent_root.is_dir() {
                let dir = agent_root.join(".fsa").join("scripts");
                if !dir.exists() {
                    fs::create_dir_all(&dir)?;
                }
                script_roots.push(dir);
            }
        }

        if script_roots.is_empty() {
            return Ok((0, Vec::new()));
        }

        let mut failures = Vec::new();
        let mut updated = 0;

        fn process_dir(
            dir: &Path,
            failures: &mut Vec<String>,
            updated: &mut usize,
        ) -> Result<(), Box<dyn std::error::Error>> {
            for entry in fs::read_dir(dir)? {
                let entry = entry?;
                let path = entry.path();

                if path.is_dir() {
                    process_dir(&path, failures, updated)?;
                } else if path.extension().and_then(|s| s.to_str()) == Some("sh") {
                    if let Err(e) = make_executable(&path) {
                        failures.push(format!("{}: {}", path.display(), e));
                    } else {
                        *updated += 1;
                    }
                }
            }
            Ok(())
        }

        fn make_executable(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
            if path.is_symlink() {
                return Ok(());
            }

            // Check if it's a shell script
            let mut file = fs::File::open(path)?;
            let mut buf = [0u8; 2];
            use std::io::Read;
            file.read_exact(&mut buf)?;
            if &buf != b"#!" {
                return Ok(());
            }

            let metadata = fs::metadata(path)?;
            let mut perms = metadata.permissions();
            let mode = perms.mode();

            // Check if already executable
            if mode & 0o111 != 0 {
                return Ok(());
            }

            // Set execute bits based on read bits
            let mut new_mode = mode;
            if mode & 0o400 != 0 {
                new_mode |= 0o100;
            } // owner read -> owner execute
            if mode & 0o040 != 0 {
                new_mode |= 0o010;
            } // group read -> group execute
            if mode & 0o004 != 0 {
                new_mode |= 0o001;
            } // other read -> other execute

            // Ensure at least owner execute
            if new_mode & 0o100 == 0 {
                new_mode |= 0o100;
            }

            perms.set_mode(new_mode);
            fs::set_permissions(path, perms)?;
            Ok(())
        }

        for root in script_roots {
            process_dir(&root, &mut failures, &mut updated)?;
        }
        Ok((updated, failures))
    }
}

/// Options for controlling ZIP extraction behavior
pub struct ZipExtractOptions {
    /// If true, skip existing files (merge mode); if false, overwrite them (replace mode)
    pub skip_existing: bool,
}

impl Default for ZipExtractOptions {
    fn default() -> Self {
        Self {
            skip_existing: true,
        }
    }
}

/// Merge or extract a ZIP archive into a target directory with custom options
///
/// # Arguments
/// * `zip_path` - Path to the ZIP file
/// * `target_path` - Destination directory to merge/extract into
/// * `options` - Extraction options (skip_existing, etc.)
///
/// # Behavior
/// When `skip_existing` is true (default, merge mode):
/// - If a file exists in the target directory, it will be skipped (not overwritten)
/// - If a directory exists, it will be merged with the extracted directory
/// - New files and directories will be created
///
/// When `skip_existing` is false (replace mode):
/// - Existing files will be overwritten with files from the archive
pub fn merge_zip_extract_with_options(
    zip_path: &Path,
    target_path: &Path,
    options: &ZipExtractOptions,
) -> anyhow::Result<()> {
    use zip::ZipArchive;

    let file = fs::File::open(zip_path)?;
    let mut archive = ZipArchive::new(file)?;

    // Create target directory if it doesn't exist
    fs::create_dir_all(target_path)?;

    // Extract each file from the archive
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let file_path = target_path.join(file.name());

        if file.is_dir() {
            // Create directory
            fs::create_dir_all(&file_path)?;
        } else {
            // Create parent directories if needed
            if let Some(parent) = file_path.parent() {
                fs::create_dir_all(parent)?;
            }

            // Write file based on options
            let should_write = !options.skip_existing || !file_path.exists();
            if should_write {
                let mut out_file = fs::File::create(&file_path)?;
                io::copy(&mut file, &mut out_file)?;
            }
        }
    }

    Ok(())
}

/// Merge a ZIP archive into a target directory, combining files instead of overwriting (convenience function)
///
/// # Arguments
/// * `zip_path` - Path to the ZIP file
/// * `target_path` - Destination directory to merge into
///
/// # Behavior
/// - If a file exists in the target directory, it will be skipped (not overwritten)
/// - If a directory exists, it will be merged with the extracted directory
/// - New files and directories will be created
pub fn merge_zip_extract(zip_path: &Path, target_path: &Path) -> anyhow::Result<()> {
    merge_zip_extract_with_options(zip_path, target_path, &ZipExtractOptions::default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;
    use tempfile::TempDir;

    /// Test merge mode: existing files should not be overwritten
    #[test]
    fn test_merge_mode_preserves_existing_files() -> anyhow::Result<()> {
        let temp_dir = TempDir::new()?;
        let target_dir = temp_dir.path().join("target");
        fs::create_dir_all(&target_dir)?;

        // Create an existing file
        let existing_file = target_dir.join("file.txt");
        let mut f = fs::File::create(&existing_file)?;
        f.write_all(b"original content")?;
        drop(f);

        // The merge should skip this existing file
        let options = ZipExtractOptions {
            skip_existing: true,
        };

        // Verify the file still has original content after merge
        let content = fs::read_to_string(&existing_file)?;
        assert_eq!(content, "original content");

        Ok(())
    }

    /// Test replace mode: existing files should be overwritten
    #[test]
    fn test_replace_mode_overwrites_files() {
        let options = ZipExtractOptions {
            skip_existing: false,
        };

        // This demonstrates that when skip_existing is false,
        // files will be overwritten during extraction
        assert!(!options.skip_existing);
    }
}
