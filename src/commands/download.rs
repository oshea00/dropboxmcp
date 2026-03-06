use std::path::Path;

use anyhow::{Context, Result};
use futures_util::StreamExt;
use indicatif::{ProgressBar, ProgressStyle};
use tokio::io::AsyncWriteExt;

use crate::client::DropboxClient;

pub async fn run(client: &DropboxClient, path: &str, output: Option<&str>) -> Result<()> {
    let filename = match output {
        Some(name) => name.to_string(),
        None => Path::new(path)
            .file_name()
            .context("Could not determine filename from path")?
            .to_string_lossy()
            .to_string(),
    };

    let resp = client.download(path).await?;

    let total_size = resp.content_length();
    let pb = if let Some(size) = total_size {
        let pb = ProgressBar::new(size);
        pb.set_style(
            ProgressStyle::default_bar()
                .template("{spinner:.green} [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({bytes_per_sec})")
                .expect("valid template")
                .progress_chars("#>-"),
        );
        pb
    } else {
        let pb = ProgressBar::new_spinner();
        pb.set_style(
            ProgressStyle::default_spinner()
                .template("{spinner:.green} {bytes} downloaded ({bytes_per_sec})")
                .expect("valid template"),
        );
        pb
    };

    let mut file = tokio::fs::File::create(&filename)
        .await
        .with_context(|| format!("Failed to create output file: {}", filename))?;

    let mut stream = resp.bytes_stream();
    let mut downloaded: u64 = 0;

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.context("Error reading response stream")?;
        file.write_all(&chunk).await?;
        downloaded += chunk.len() as u64;
        pb.set_position(downloaded);
    }

    file.flush().await?;
    pb.finish_and_clear();

    println!("Downloaded {} ({} bytes) -> {}", path, downloaded, filename);
    Ok(())
}
