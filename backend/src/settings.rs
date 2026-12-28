use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SmoothingAlgorithm {
    None,
    KeepAll,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub default_mobile: bool,
    pub smoothing: SmoothingAlgorithm,
}

impl Settings {
    pub(crate) fn db_key() -> &'static str {
        "settings"
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            default_mobile: false,
            smoothing: SmoothingAlgorithm::None,
        }
    }
}
