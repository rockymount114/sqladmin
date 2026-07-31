use serde::{Deserialize, Serialize};

/// Known Cumulative Update (CU) details.
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CuReleaseInfo {
    pub version: String,
    pub cu_name: String,
    pub build_number: String,
    pub release_date: String,
    pub kb_article: String,
    pub download_url: String,
    pub cve_list: Vec<String>,
}

/// Patch advisor diagnosis & recommendations for an instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchAdvisory {
    pub server_name: String,
    pub installed_version: String,
    pub installed_edition: String,
    pub current_build: String,
    pub installed_cu: String,
    pub latest_cu: String,
    pub latest_build: String,
    pub update_needed: bool,
    pub missing_cus_count: usize,
    pub cve_mitigations: Vec<String>,
    pub recommended_kb: String,
    pub download_link: String,
}
