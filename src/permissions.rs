use crate::settings::{PermissionPolicy, PermissionsConfig};
use serde::{Deserialize, Serialize};

/// Device/site permission categories configurable in Feather.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionKind {
    Camera,
    Microphone,
    CameraAndMicrophone,
    Geolocation,
    Notifications,
    Other,
}

impl PermissionKind {
    /// Human-readable label shown in permission prompt banners.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Camera => "Camera",
            Self::Microphone => "Microphone (Audio)",
            Self::CameraAndMicrophone => "Camera & Microphone",
            Self::Geolocation => "Location",
            Self::Notifications => "Notifications",
            Self::Other => "Device Permission",
        }
    }

    /// Evaluate the configured policy for this permission category.
    #[must_use]
    pub fn evaluate(self, cfg: PermissionsConfig) -> PermissionPolicy {
        match self {
            Self::Camera => cfg.camera,
            Self::Microphone => cfg.microphone,
            Self::CameraAndMicrophone => {
                if cfg.camera == PermissionPolicy::Deny || cfg.microphone == PermissionPolicy::Deny {
                    PermissionPolicy::Deny
                } else if cfg.camera == PermissionPolicy::Allow
                    && cfg.microphone == PermissionPolicy::Allow
                {
                    PermissionPolicy::Allow
                } else {
                    PermissionPolicy::Ask
                }
            }
            Self::Geolocation => cfg.geolocation,
            Self::Notifications => cfg.notifications,
            Self::Other => PermissionPolicy::Ask,
        }
    }

    /// Parse a short key (`camera`, `microphone`, `camera_and_microphone`, `geolocation`, `notifications`).
    #[must_use]
    pub fn from_key(key: &str) -> Self {
        match key {
            "camera" => Self::Camera,
            "microphone" => Self::Microphone,
            "camera_and_microphone" => Self::CameraAndMicrophone,
            "geolocation" => Self::Geolocation,
            "notifications" => Self::Notifications,
            _ => Self::Other,
        }
    }

    /// Evaluate per-origin permissions first, falling back to `global` when the site entry is `Ask`.
    #[must_use]
    pub fn evaluate_for_origin(
        self,
        origin: &str,
        global: PermissionsConfig,
        site_overrides: &std::collections::BTreeMap<String, PermissionsConfig>,
    ) -> PermissionPolicy {
        if let Some(site) = site_overrides.get(origin) {
            let p = self.evaluate(*site);
            if p != PermissionPolicy::Ask {
                return p;
            }
        }
        self.evaluate(global)
    }

    /// Apply a site-level decision (`Allow` or `Deny`) for this permission kind.
    pub fn apply_to(self, cfg: &mut PermissionsConfig, policy: PermissionPolicy) {
        match self {
            Self::Camera => cfg.camera = policy,
            Self::Microphone => cfg.microphone = policy,
            Self::CameraAndMicrophone => {
                cfg.camera = policy;
                cfg.microphone = policy;
            }
            Self::Geolocation => cfg.geolocation = policy,
            Self::Notifications => cfg.notifications = policy,
            Self::Other => {}
        }
    }
}

/// Prompt payload serialized to the injected Feather chrome banner.
#[derive(Debug, Clone, Serialize)]
pub struct PermissionPromptPayload {
    pub request_id: u64,
    pub tab_id: u64,
    pub kind: PermissionKind,
    pub kind_label: String,
    pub origin: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permission_policy_evaluation() {
        let cfg = PermissionsConfig {
            camera: PermissionPolicy::Allow,
            microphone: PermissionPolicy::Deny,
            geolocation: PermissionPolicy::Ask,
            notifications: PermissionPolicy::Deny,
        };
        assert_eq!(PermissionKind::Camera.evaluate(cfg), PermissionPolicy::Allow);
        assert_eq!(
            PermissionKind::Microphone.evaluate(cfg),
            PermissionPolicy::Deny
        );
        assert_eq!(
            PermissionKind::CameraAndMicrophone.evaluate(cfg),
            PermissionPolicy::Deny
        );
        assert_eq!(
            PermissionKind::Geolocation.evaluate(cfg),
            PermissionPolicy::Ask
        );
        assert_eq!(
            PermissionKind::Notifications.evaluate(cfg),
            PermissionPolicy::Deny
        );
    }
}
