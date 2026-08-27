pub mod ghostty;
pub mod kitty;
pub mod wezterm;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HookAction {
    InjectText,
    PassthroughKey,
    Noop,
    Error,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct HookResponse {
    pub action: HookAction,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl HookResponse {
    pub fn inject_text(text: impl Into<String>) -> Self {
        Self {
            action: HookAction::InjectText,
            text: Some(text.into()),
            message: None,
        }
    }

    pub fn passthrough_key() -> Self {
        Self {
            action: HookAction::PassthroughKey,
            text: None,
            message: None,
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            action: HookAction::Error,
            text: None,
            message: Some(message.into()),
        }
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}
