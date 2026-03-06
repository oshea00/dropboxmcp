use anyhow::{Context, Result, bail};
use reqwest::Client;

use crate::models::*;

#[derive(Debug, Clone)]
pub struct DropboxClient {
    client: Client,
    token: String,
}

impl DropboxClient {
    pub fn new(token: String) -> Self {
        Self {
            client: Client::new(),
            token,
        }
    }

    pub fn from_env() -> Result<Self> {
        let token = std::env::var("DROPBOX_ACCESS_TOKEN")
            .context("DROPBOX_ACCESS_TOKEN environment variable not set")?;
        Ok(Self::new(token))
    }

    pub async fn list_folder(&self, path: &str) -> Result<Vec<Metadata>> {
        let url = "https://api.dropboxapi.com/2/files/list_folder";
        let req = ListFolderRequest {
            path: path.to_string(),
            recursive: None,
            include_mounted_folders: Some(true),
        };

        let resp = self
            .client
            .post(url)
            .bearer_auth(&self.token)
            .json(&req)
            .send()
            .await
            .context("Failed to send list_folder request")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            bail!("list_folder failed ({}): {}", status, body);
        }

        let mut result: ListFolderResponse = resp.json().await?;
        let mut entries = std::mem::take(&mut result.entries);

        while result.has_more {
            let cont_url = "https://api.dropboxapi.com/2/files/list_folder/continue";
            let cont_req = ListFolderContinueRequest {
                cursor: result.cursor,
            };

            let resp = self
                .client
                .post(cont_url)
                .bearer_auth(&self.token)
                .json(&cont_req)
                .send()
                .await
                .context("Failed to send list_folder/continue request")?;

            if !resp.status().is_success() {
                let status = resp.status();
                let body = resp.text().await.unwrap_or_default();
                bail!("list_folder/continue failed ({}): {}", status, body);
            }

            result = resp.json().await?;
            entries.append(&mut result.entries);
        }

        Ok(entries)
    }

    pub async fn download(&self, path: &str) -> Result<reqwest::Response> {
        let url = "https://content.dropboxapi.com/2/files/download";
        let arg = DownloadArg {
            path: path.to_string(),
        };
        let arg_json = serde_json::to_string(&arg)?;

        let resp = self
            .client
            .post(url)
            .bearer_auth(&self.token)
            .header("Dropbox-API-Arg", &arg_json)
            .send()
            .await
            .context("Failed to send download request")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            bail!("download failed ({}): {}", status, body);
        }

        Ok(resp)
    }
}
