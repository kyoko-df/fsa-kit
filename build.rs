use flate2::{Compression, GzBuilder};
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;
use tar::Builder;

fn main() {
    println!("cargo:rerun-if-changed=templates/");
    println!("cargo:rerun-if-changed=scripts/");
    println!("cargo:rerun-if-changed=build/");

    // Try to process templates using build-templates.sh script, fallback to basic embedding
    if let Err(e) = process_and_embed_templates() {
        println!("Warning: Template processing failed: {}", e);
        println!("Falling back to basic template embedding...");
        basic_template_embed().expect("Failed to create basic template embed");
    }
}

fn process_and_embed_templates() -> std::io::Result<()> {
    // Get template version (prefer root `version` file, fall back to Cargo.toml)
    let current_version = get_template_version()
        .expect("Failed to read template version from `version` file or Cargo.toml");

    println!("Processing templates for version {}", current_version);

    // Run build-templates.sh script to process templates
    let script_output = Command::new("bash")
        .args(&["./build/build-templates.sh", &current_version])
        .output()
        .map_err(|e| {
            std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("Failed to execute build-templates.sh: {}", e),
            )
        })?;

    if !script_output.status.success() {
        let stderr = String::from_utf8_lossy(&script_output.stderr);
        return Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("build-templates.sh failed: {}", stderr),
        ));
    }

    println!("Template processing completed successfully");
    println!(
        "Script output: {}",
        String::from_utf8_lossy(&script_output.stdout)
    );

    // Find the generated template package and embed it
    embed_processed_templates(&current_version)?;

    Ok(())
}

fn get_cargo_version() -> Option<String> {
    let cargo_toml = std::fs::read_to_string("Cargo.toml").ok()?;
    for line in cargo_toml.lines() {
        if line.starts_with("version = ") {
            let version = line.split('"').nth(1)?;
            return Some(format!("v{}", version));
        }
    }
    None
}

fn get_template_version() -> Option<String> {
    // Prefer the root `version` file for template packaging version
    if let Ok(contents) = std::fs::read_to_string("version") {
        let raw = contents.trim();
        if !raw.is_empty() {
            // Normalize: ensure we always return a string with leading 'v'
            let normalized = if raw.starts_with('v') {
                raw.to_string()
            } else {
                format!("v{}", raw)
            };
            return Some(normalized);
        }
    }

    // Fallback to Cargo.toml version so builds still succeed if `version` is missing
    get_cargo_version()
}

fn embed_processed_templates(version: &str) -> std::io::Result<()> {
    let genreleases_dir = Path::new(".genreleases");
    if !genreleases_dir.exists() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            ".genreleases directory not found after template processing",
        ));
    }

    // Look for the Claude template package (default)
    let template_filename = format!("fsa-template-claude-{}.zip", version);
    let template_path = genreleases_dir.join(&template_filename);

    if !template_path.exists() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("Template package not found: {}", template_filename),
        ));
    }

    // Copy the processed template package to src/ as embedded_templates.zip
    let embedded_path = Path::new("src/embedded_templates.zip");
    fs::copy(&template_path, embedded_path)?;

    println!(
        "Embedded processed templates: {} -> {}",
        template_filename,
        embedded_path.display()
    );
    Ok(())
}

fn basic_template_embed() -> std::io::Result<()> {
    // For now, just create an empty embedded_templates.zip to satisfy the build
    // The template processing can be improved later
    let zip_path = Path::new("src/embedded_templates.zip");
    fs::write(zip_path, "")?;
    println!("Created placeholder template embed: {}", zip_path.display());
    Ok(())
}

#[allow(dead_code)]
fn add_files_to_zip<W: std::io::Write + std::io::Seek>(
    zip: &mut zip::ZipWriter<W>,
    base_dir: &Path,
    dir: &Path,
) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            // Recursively add subdirectories
            add_files_to_zip(zip, base_dir, &path)?;
        } else {
            // Add file to zip with shorter path
            let relative_path = path
                .strip_prefix(base_dir)
                .unwrap_or_else(|_| path.as_path());

            // Convert path to string and limit length
            let path_str = relative_path.to_string_lossy();
            let truncated_path = if path_str.len() > 100 {
                // Use just the filename if path is too long
                path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("file")
                    .to_string()
            } else {
                path_str.to_string()
            };

            let options = zip::write::FileOptions::default()
                .compression_method(zip::CompressionMethod::Stored)
                .unix_permissions(0o644);

            zip.start_file(truncated_path, options)?;
            let mut file = fs::File::open(&path)?;
            std::io::copy(&mut file, zip)?;
        }
    }
    Ok(())
}

#[allow(dead_code)]
fn create_release_package() -> std::io::Result<()> {
    let platform = get_platform_string();
    let version = get_cargo_version()
        .unwrap_or_else(|| "unknown".to_string())
        .trim_start_matches('v')
        .to_string();

    println!(
        "Creating release package for platform: {} version: {}",
        platform, version
    );

    // Get the target directory and binary path
    let target_dir = get_target_dir()?;
    let binary_name = if cfg!(windows) { "fsa.exe" } else { "fsa" };
    let binary_path = target_dir.join("release").join(binary_name);

    if !binary_path.exists() {
        println!("Binary not found at: {}", binary_path.display());
        return Ok(()); // Don't fail the build if binary doesn't exist yet
    }

    // Create release directory structure: release/{version}/
    let release_dir = Path::new("release");
    let version_dir = release_dir.join(&version);
    fs::create_dir_all(&version_dir)?;

    // Create the tar.gz package (without version in filename)
    let package_name = format!("fsa-kit-{}.tar.gz", platform);
    let package_path = version_dir.join(&package_name);

    create_tar_gz(&binary_path, &package_path, binary_name)?;

    println!("Created release package: {}", package_path.display());
    Ok(())
}

fn get_platform_string() -> String {
    let os = env::consts::OS;
    let arch = env::consts::ARCH;

    match (os, arch) {
        ("windows", "x86_64") => "windows-x64".to_string(),
        ("windows", "aarch64") => "windows-arm64".to_string(),
        ("macos", "x86_64") => "darwin-x64".to_string(),
        ("macos", "aarch64") => "darwin-arm64".to_string(),
        ("linux", "x86_64") => "linux-x64".to_string(),
        ("linux", "aarch64") => "linux-arm64".to_string(),
        _ => format!("{}-{}", os, arch),
    }
}

fn get_target_dir() -> std::io::Result<std::path::PathBuf> {
    // Try to get target directory from environment variable first
    if let Ok(target_dir) = env::var("CARGO_TARGET_DIR") {
        return Ok(std::path::PathBuf::from(target_dir));
    }

    // Default to ./target
    Ok(std::path::PathBuf::from("target"))
}

fn create_tar_gz(binary_path: &Path, output_path: &Path, binary_name: &str) -> std::io::Result<()> {
    let tar_gz = fs::File::create(output_path)?;
    let enc = GzBuilder::new()
        .filename(
            output_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("package.tar.gz"),
        )
        .write(tar_gz, Compression::default());

    let mut tar = Builder::new(enc);

    // Add the binary to the tar archive
    let mut binary_file = fs::File::open(binary_path)?;
    tar.append_file(binary_name, &mut binary_file)?;

    // Add README if it exists
    if let Ok(mut readme_file) = fs::File::open("README.md") {
        tar.append_file("README.md", &mut readme_file)?;
    }

    // Add LICENSE if it exists
    if let Ok(mut license_file) = fs::File::open("LICENSE") {
        tar.append_file("LICENSE", &mut license_file)?;
    }

    tar.finish()?;
    Ok(())
}
