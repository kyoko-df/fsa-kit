use anyhow::{Context, Result};
use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::Client;
use serde::Deserialize;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

// Embedded templates as a const byte array
const EMBEDDED_TEMPLATES: &[u8] = include_bytes!("embedded_templates.zip");

#[derive(Deserialize)]
pub struct CodeRelease {
    pub tag_name: String,
    pub assets: Vec<CodeAsset>,
}

#[derive(Deserialize)]
pub struct CodeAsset {
    pub name: String,
    pub browser_download_url: String,
    pub size: u64,
}

pub struct TemplateMetadata {
    pub filename: String,
    pub size: u64,
    pub release: String,
    pub asset_url: String,
}

pub async fn download_template_from_code(
    ai_assistant: &str,
    skip_tls: bool,
) -> Result<(PathBuf, TemplateMetadata)> {
    // First, try to download from remote
    match download_remote_template(ai_assistant, skip_tls).await {
        Ok(result) => Ok(result),
        Err(e) => {
            println!("⚠ {}", "Remote template download failed:".yellow());
            println!("  {}", e);
            println!(
                "{} {}",
                "📦".cyan(),
                "Falling back to embedded templates..."
            );

            // Fallback to embedded templates
            use_embedded_templates()
        }
    }
}

async fn download_remote_template(
    ai_assistant: &str,
    skip_tls: bool,
) -> Result<(PathBuf, TemplateMetadata)> {
    // Create HTTP client
    let mut client_builder = Client::builder();
    if skip_tls {
        client_builder = client_builder.danger_accept_invalid_certs(true);
    }
    let client = client_builder.build()?;

    // S3 configuration
    // @todo
    let s3_base_url = "";

    // Fetch latest template version from version file
    let template_version = get_latest_template_version(&s3_base_url)
        .await
        .context("Failed to fetch template version")?;

    println!(
        "{} {}",
        "📋",
        format!("Using template version: {}", template_version)
    );

    // Construct S3 URL based on pattern - templates are in template directory
    // Use standard template naming for all paradigms
    let template_name = format!("fsa-template-{}-v{}.zip", ai_assistant, template_version);
    let download_url = format!(
        "{}/template/{}/{}",
        s3_base_url, template_version, template_name
    );

    println!(
        "{} {}",
        "📥".cyan(),
        format!("Downloading template from S3: {}", template_name)
    );

    // Create temporary file in ~/.fsa/temp directory
    let home_dir = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("Cannot find home directory"))?;
    let temp_dir = home_dir.join(".fsa").join("temp");
    std::fs::create_dir_all(&temp_dir)
        .with_context(|| format!("Failed to create temp directory at: {}", temp_dir.display()))?;

    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let zip_path = temp_dir.join(format!(
        "fsa-kit-{}-{}-{}.zip",
        ai_assistant,
        std::process::id(),
        timestamp
    ));

    // Download with progress bar
    let request_builder = client.get(&download_url);

    let response = request_builder
        .send()
        .await
        .context("Failed to start download")?;

    if !response.status().is_success() {
        return Err(anyhow::anyhow!(
            "Download failed with {}",
            response.status()
        ));
    }

    let total_size = response.content_length().unwrap_or(0);
    let pb = ProgressBar::new(total_size);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} {msg}")
            .unwrap()
            .progress_chars("#>-"),
    );
    pb.set_message("Downloading...");

    let mut file = File::create(&zip_path)
        .with_context(|| format!("Failed to create temporary file at: {}", zip_path.display()))?;
    let mut downloaded = 0u64;
    let mut stream = response.bytes_stream();

    use futures_util::StreamExt;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        file.write_all(&chunk)?;
        downloaded += chunk.len() as u64;
        pb.set_position(downloaded);
    }

    pb.finish_with_message("Downloaded");

    // Get file size for metadata
    let file_size = std::fs::metadata(&zip_path)
        .context("Failed to get downloaded file size")?
        .len();

    let metadata = TemplateMetadata {
        filename: template_name.clone(),
        size: file_size,
        release: format!("v{}", template_version),
        asset_url: download_url.clone(),
    };

    // Return the path - file will persist in system temp directory
    Ok((zip_path, metadata))
}

// Fetch latest template version from version file
async fn get_latest_template_version(s3_base_url: &str) -> Result<String, anyhow::Error> {
    let version_url = format!("{}/template/version", s3_base_url);

    let client = Client::builder().build()?;
    let response = client
        .get(&version_url)
        .send()
        .await
        .context("Failed to fetch template version")?;

    if !response.status().is_success() {
        return Err(anyhow::anyhow!(
            "Failed to fetch template version: {}",
            response.status()
        ));
    }

    response
        .text()
        .await
        .context("Failed to parse template version response")
}

fn use_embedded_templates() -> Result<(PathBuf, TemplateMetadata)> {
    println!("✓ {}", "Using embedded default templates".green());

    // Create temporary file in ~/.fsa/temp directory
    let home_dir = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("Cannot find home directory"))?;
    let temp_dir = home_dir.join(".fsa").join("temp");
    std::fs::create_dir_all(&temp_dir)
        .with_context(|| format!("Failed to create temp directory at: {}", temp_dir.display()))?;

    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let zip_path = temp_dir.join(format!(
        "fsa-kit-embedded-{}-{}.zip",
        std::process::id(),
        timestamp
    ));

    let mut file = File::create(&zip_path).with_context(|| {
        format!(
            "Failed to create temporary file at: {}. Please check directory permissions.",
            zip_path.display()
        )
    })?;
    file.write_all(EMBEDDED_TEMPLATES)
        .context("Failed to write embedded templates to file")?;
    file.flush().context("Failed to flush file")?;

    let metadata = TemplateMetadata {
        filename: "embedded-templates.zip".to_string(),
        size: EMBEDDED_TEMPLATES.len() as u64,
        release: "embedded".to_string(),
        asset_url: "embedded://".to_string(),
    };

    Ok((zip_path, metadata))
}
