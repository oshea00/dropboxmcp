use anyhow::Result;

use crate::client::DropboxClient;

pub async fn run(client: &DropboxClient, path: &str, long: bool) -> Result<()> {
    let entries = client.list_folder(path).await?;

    if long {
        let mut file_count = 0u64;
        let mut folder_count = 0u64;

        for entry in &entries {
            let type_indicator = if entry.tag == "folder" {
                folder_count += 1;
                "d"
            } else {
                file_count += 1;
                "f"
            };

            let size_str = match entry.size {
                Some(s) => format_size(s),
                None => "-".to_string(),
            };

            let modified = entry
                .server_modified
                .as_deref()
                .unwrap_or("-");

            let display_name = entry
                .path_display
                .as_deref()
                .unwrap_or(&entry.name);

            println!(
                "{:<2} {:>10}  {:<20}  {}",
                type_indicator, size_str, modified, display_name
            );
        }

        println!();
        println!(
            "{} file(s), {} folder(s), {} total",
            file_count,
            folder_count,
            file_count + folder_count
        );
    } else {
        for entry in &entries {
            let prefix = if entry.tag == "folder" { "d " } else { "  " };
            println!("{}{}", prefix, entry.name);
        }
    }

    Ok(())
}

fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * KB;
    const GB: u64 = 1024 * MB;

    if bytes >= GB {
        format!("{:.1} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}
