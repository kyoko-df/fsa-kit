use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

pub fn ai_choices() -> IndexMap<&'static str, &'static str> {
    let mut choices = IndexMap::new();
    choices.insert("claude", "Claude Code");
    choices.insert("codex", "Codex (OpenAI)");
    choices
}

pub fn frontend_paradigm_choices() -> IndexMap<&'static str, &'static str> {
    let mut choices = IndexMap::new();
    choices.insert("none", "No development paradigm");
    // Custom paradigms can be added via paradigms.json configuration
    choices
}

pub fn backend_paradigm_choices() -> IndexMap<&'static str, &'static str> {
    let mut choices = IndexMap::new();
    choices.insert("none", "No development paradigm");
    // Custom paradigms can be added via paradigms.json configuration
    choices
}

pub fn agent_folder_map() -> IndexMap<&'static str, &'static str> {
    let mut map = IndexMap::new();
    map.insert("claude", ".claude/");
    map.insert("codex", ".codex/");
    map
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectInfo {
    pub name: String,
    pub project_type: String, // "frontend" or "backend"
    pub local_path: String,
    pub remote_url: Option<String>,
    pub frontend_paths: Vec<String>, // Array of paths to other frontend projects
    pub backend_paths: Vec<String>,  // Array of paths to other backend projects
    pub ai_agent: String, // Selected AI agent
    pub paradigm: Option<String>, // Current project's development paradigm
    pub created_at: String,
    pub updated_at: String,
}

impl ProjectInfo {
    pub fn new(
        name: String,
        project_type: String,
        local_path: String,
        remote_url: Option<String>,
        frontend_paths: Vec<String>,
        backend_paths: Vec<String>,
        ai_agent: String,
        paradigm: Option<String>,
    ) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        Self {
            name,
            project_type,
            local_path,
            remote_url,
            frontend_paths,
            backend_paths,
            ai_agent,
            paradigm,
            created_at: now.clone(),
            updated_at: now,
        }
    }

    /// Create a new frontend project with backend projects
    pub fn new_frontend(
        name: String,
        local_path: String,
        backend_paths: Vec<String>,
        ai_agent: String,
        paradigm: Option<String>,
    ) -> Self {
        Self::new(
            name,
            "frontend".to_string(),
            local_path,
            None,
            vec![],
            backend_paths,
            ai_agent,
            paradigm,
        )
    }

    /// Create a new backend project with frontend projects
    pub fn new_backend(
        name: String,
        local_path: String,
        frontend_paths: Vec<String>,
        ai_agent: String,
        paradigm: Option<String>,
    ) -> Self {
        Self::new(
            name,
            "backend".to_string(),
            local_path,
            None,
            frontend_paths,
            vec![],
            ai_agent,
            paradigm,
        )
    }

    pub fn update_timestamp(&mut self) {
        self.updated_at = chrono::Utc::now().to_rfc3339();
    }

    pub fn save_to_file(
        &self,
        project_path: &std::path::Path,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let agent_map = agent_folder_map();
        let fsa_dir = if let Some(folder) = agent_map.get(self.ai_agent.as_str()) {
            project_path.join(folder).join(".fsa")
        } else {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("Unsupported ai_agent: {}", self.ai_agent),
            )));
        };
        std::fs::create_dir_all(&fsa_dir)?;

        let info_file = fsa_dir.join("project-info.json");
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(info_file, content)?;

        Ok(())
    }
}
