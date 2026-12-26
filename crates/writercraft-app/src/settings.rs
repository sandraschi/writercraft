//! What the app remembers between runs: `settings.json` in the data folder.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use writercraft_core::desk::data_dir;
use writercraft_core::revision::FindingKind;

const RECENT: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProseFont {
    Georgia,
    Constantia,
    Palatino,
    Interface,
}

impl ProseFont {
    pub const ALL: [ProseFont; 4] = [
        Self::Georgia,
        Self::Constantia,
        Self::Palatino,
        Self::Interface,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Georgia => "Georgia",
            Self::Constantia => "Constantia",
            Self::Palatino => "Palatino Linotype",
            Self::Interface => "Interface font",
        }
    }
    /// File in the Windows font folder. The fonts belong to Windows and are not shipped.
    pub fn file(self) -> Option<&'static str> {
        match self {
            Self::Georgia => Some("georgia.ttf"),
            Self::Constantia => Some("constan.ttf"),
            Self::Palatino => Some("pala.ttf"),
            Self::Interface => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub recent: Vec<PathBuf>,
    pub reopen_last: bool,
    pub tab_bar: bool,
    pub status_bar: bool,
    /// Show the findings in the text.
    pub marks: bool,
    pub hidden_kinds: Vec<FindingKind>,
    pub prose_font: ProseFont,
    pub prose_size: f32,
    pub zoom: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            recent: Vec::new(),
            reopen_last: true,
            tab_bar: true,
            status_bar: true,
            marks: true,
            // Echoes and passives are many in any good text; they start switched off.
            hidden_kinds: vec![FindingKind::Echo, FindingKind::Passive],
            prose_font: ProseFont::Georgia,
            prose_size: 19.0,
            zoom: 1.0,
        }
    }
}

impl Settings {
    fn path() -> PathBuf {
        data_dir().join("settings.json")
    }

    pub fn load() -> Self {
        let mut s: Settings = std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        s.prose_size = s.prose_size.clamp(12.0, 36.0);
        s.zoom = s.zoom.clamp(0.5, 3.0);
        s
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::path();
        std::fs::create_dir_all(data_dir()).map_err(|e| e.to_string())?;
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn remember(&mut self, dir: &Path) {
        self.recent.retain(|p| p != dir);
        self.recent.insert(0, dir.to_path_buf());
        self.recent.truncate(RECENT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_projects_are_unique_and_newest_first() {
        let mut s = Settings::default();
        for i in 0..12 {
            s.remember(Path::new(&format!("p{}", i % 10)));
        }
        assert_eq!(s.recent.len(), RECENT);
        assert_eq!(s.recent[0], Path::new("p1"));
        assert_eq!(s.recent[2], Path::new("p9"));
    }

    #[test]
    fn an_old_settings_file_still_loads() {
        let s: Settings = serde_json::from_str(r#"{"zoom": 1.5}"#).expect("defaults fill in");
        assert_eq!(s.zoom, 1.5);
        assert!(s.tab_bar);
    }
}
