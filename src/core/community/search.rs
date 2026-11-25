//! Modrinth 只读搜索。

use serde::Deserialize;

#[derive(Clone)]
#[allow(dead_code)]
pub struct Project {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub icon_url: Option<String>,
    pub downloads: u64,
    pub project_type: String,
}

#[derive(Deserialize)]
struct SearchResponse {
    hits: Vec<Hit>,
}

#[derive(Deserialize)]
struct Hit {
    project_id: String,
    slug: String,
    title: String,
    description: String,
    icon_url: Option<String>,
    downloads: u64,
    project_type: String,
}

pub fn search_modrinth(query: &str, limit: usize) -> Result<Vec<Project>, String> {
    let url = format!(
        "https://api.modrinth.com/v2/search?query={}&limit={limit}&index=relevance",
        encode(query)
    );
    let mut response = ureq::get(&url)
        .header("User-Agent", "Elytra/0.1 (elytra-gpui)")
        .call()
        .map_err(|error| format!("failed to request Modrinth\n{error}"))?;
    let body: SearchResponse = response
        .body_mut()
        .read_json()
        .map_err(|error| format!("failed to parse Modrinth response\n{error}"))?;
    Ok(body
        .hits
        .into_iter()
        .map(|hit| Project {
            id: hit.project_id,
            slug: hit.slug,
            title: hit.title,
            description: hit.description,
            icon_url: hit.icon_url,
            downloads: hit.downloads,
            project_type: hit.project_type,
        })
        .collect())
}

fn encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}
