use tauri::{Runtime, plugin::Builder, plugin::TauriPlugin};

#[cfg(any(windows, test))]
mod client;
#[cfg(test)]
mod tests;
#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use client::{ActionResponder, Handle, QuitDecision, QuitResponder};
#[cfg(windows)]
pub use nexo_protocol::{AppInfo, MenuIcon, MenuItem as MenuItemWithMetadata, QuitReason};
#[cfg(windows)]
pub use windows::{Options, configured, current_user_sid, handle};

/// A menu item for the original callback and menu replacement APIs.
/// Use `MenuItemWithMetadata` to supply widget icons or groups.
#[cfg(any(windows, test))]
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MenuItem {
    pub id: String,
    pub label: String,
    pub enabled: bool,
    /// When present, the hub renders a checkbox item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked: Option<bool>,
}

#[cfg(any(windows, test))]
impl From<MenuItem> for nexo_protocol::MenuItem {
    fn from(item: MenuItem) -> Self {
        Self {
            id: item.id,
            label: item.label,
            enabled: item.enabled,
            checked: item.checked,
            icon: None,
            group: None,
        }
    }
}

/// Preserve the original, unconfigured no-op plugin.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("nexo").build()
}
