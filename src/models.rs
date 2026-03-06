use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct ListFolderRequest {
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recursive: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_mounted_folders: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct ListFolderContinueRequest {
    pub cursor: String,
}

#[derive(Debug, Deserialize)]
pub struct ListFolderResponse {
    pub entries: Vec<Metadata>,
    pub cursor: String,
    pub has_more: bool,
}

#[derive(Debug, Deserialize)]
pub struct Metadata {
    #[serde(rename = ".tag")]
    pub tag: String,
    pub name: String,
    #[serde(default)]
    pub path_display: Option<String>,
    #[serde(default)]
    pub size: Option<u64>,
    #[serde(default)]
    pub server_modified: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DownloadArg {
    pub path: String,
}
