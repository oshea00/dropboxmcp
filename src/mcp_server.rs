use std::path::Path;

use anyhow::Result;
use rmcp::{
    ErrorData as McpError, ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, Content, ServerCapabilities, ServerInfo},
    schemars, tool, tool_handler, tool_router,
    transport::stdio, ServiceExt,
};
use tracing_subscriber::{self, EnvFilter};

use crate::client::DropboxClient;

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct ListFolderParams {
    #[schemars(description = "Dropbox folder path (e.g. \"\" for root, \"/Documents\")")]
    pub path: String,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct DownloadFileParams {
    #[schemars(description = "Dropbox file path to download (e.g. \"/Documents/report.pdf\")")]
    pub path: String,
    #[schemars(description = "Local destination path (defaults to the filename from the Dropbox path)")]
    pub destination: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DropboxMcpServer {
    client: DropboxClient,
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl DropboxMcpServer {
    pub fn new(client: DropboxClient) -> Self {
        Self {
            client,
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "List the contents of a Dropbox folder. Returns entries with type, size, date, and path.")]
    async fn list_folder(
        &self,
        Parameters(params): Parameters<ListFolderParams>,
    ) -> Result<CallToolResult, McpError> {
        let entries = self.client.list_folder(&params.path).await.map_err(|e| {
            McpError::internal_error(format!("list_folder failed: {e}"), None)
        })?;

        let mut lines = Vec::new();
        for entry in &entries {
            let type_indicator = if entry.tag == "folder" { "d" } else { "f" };
            let size_str = match entry.size {
                Some(s) => format!("{s} bytes"),
                None => "-".to_string(),
            };
            let modified = entry.server_modified.as_deref().unwrap_or("-");
            let display = entry.path_display.as_deref().unwrap_or(&entry.name);
            lines.push(format!("{type_indicator}  {size_str:>12}  {modified:<20}  {display}"));
        }

        if lines.is_empty() {
            lines.push("(empty folder)".to_string());
        }

        Ok(CallToolResult::success(vec![Content::text(
            lines.join("\n"),
        )]))
    }

    #[tool(description = "Download a file from Dropbox to the local filesystem. Returns the local path and file size.")]
    async fn download_file(
        &self,
        Parameters(params): Parameters<DownloadFileParams>,
    ) -> Result<CallToolResult, McpError> {
        let destination = match &params.destination {
            Some(dest) => dest.clone(),
            None => Path::new(&params.path)
                .file_name()
                .map(|f| f.to_string_lossy().to_string())
                .unwrap_or_else(|| "download".to_string()),
        };

        let resp = self.client.download(&params.path).await.map_err(|e| {
            McpError::internal_error(format!("download failed: {e}"), None)
        })?;

        let bytes = resp.bytes().await.map_err(|e| {
            McpError::internal_error(format!("failed to read response body: {e}"), None)
        })?;

        let size = bytes.len();
        tokio::fs::write(&destination, &bytes).await.map_err(|e| {
            McpError::internal_error(format!("failed to write file: {e}"), None)
        })?;

        Ok(CallToolResult::success(vec![Content::text(format!(
            "Downloaded {} -> {} ({} bytes)",
            params.path, destination, size
        ))]))
    }
}

#[tool_handler]
impl ServerHandler for DropboxMcpServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions(
                "Dropbox MCP server. Tools: list_folder (list directory contents), download_file (download a file to local disk)."
                    .to_string(),
            )
    }
}

pub async fn run(token: Option<String>) -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive(tracing::Level::DEBUG.into()))
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    tracing::info!("Starting Dropbox MCP server");

    let client = match token {
        Some(t) => DropboxClient::new(t),
        None => DropboxClient::from_env()?,
    };

    let server = DropboxMcpServer::new(client);
    let service = server.serve(stdio()).await.inspect_err(|e| {
        tracing::error!("serving error: {:?}", e);
    })?;

    service.waiting().await?;
    Ok(())
}
