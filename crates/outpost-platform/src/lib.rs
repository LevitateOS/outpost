#![forbid(unsafe_code)]

use std::{collections::BTreeMap, fmt, path::Path};

pub const PLATFORM_PROTOCOL_VERSION: u16 = 1;
pub const EXTENSION_MANIFEST_VERSION: i64 = 1;

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ApplicationId(String);

impl ApplicationId {
    pub fn parse(value: &str) -> Result<Self, ContractError> {
        let valid = !value.is_empty()
            && value.len() <= 255
            && value.split('.').count() >= 2
            && value.split('.').all(valid_identifier_component);
        valid
            .then(|| Self(value.to_owned()))
            .ok_or(ContractError::InvalidApplicationId)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn valid_identifier_component(value: &str) -> bool {
    !value.is_empty()
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '-' || character == '_'
        })
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct WorkspaceId(u32);

impl WorkspaceId {
    pub fn new(value: u32) -> Result<Self, ContractError> {
        (value > 0)
            .then_some(Self(value))
            .ok_or(ContractError::InvalidWorkspaceId)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Capability {
    Notifications,
    OpenFile,
    SaveFile,
    OpenUri,
    Camera,
    Microphone,
    ScreenCast,
    RemoteDesktop,
    Location,
}

impl Capability {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "notifications" => Some(Self::Notifications),
            "open-file" => Some(Self::OpenFile),
            "save-file" => Some(Self::SaveFile),
            "open-uri" => Some(Self::OpenUri),
            "camera" => Some(Self::Camera),
            "microphone" => Some(Self::Microphone),
            "screencast" => Some(Self::ScreenCast),
            "remote-desktop" => Some(Self::RemoteDesktop),
            "location" => Some(Self::Location),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Notifications => "notifications",
            Self::OpenFile => "open-file",
            Self::SaveFile => "save-file",
            Self::OpenUri => "open-uri",
            Self::Camera => "camera",
            Self::Microphone => "microphone",
            Self::ScreenCast => "screencast",
            Self::RemoteDesktop => "remote-desktop",
            Self::Location => "location",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortalRequest {
    pub id: u64,
    pub workspace: WorkspaceId,
    pub application: ApplicationId,
    pub capability: Capability,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PortalDecision {
    AllowOnce,
    Deny,
    Unavailable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RequestState {
    Pending,
    AllowedOnce,
    Denied,
    Unavailable,
}

#[derive(Default)]
pub struct PermissionBroker {
    requests: BTreeMap<u64, (PortalRequest, RequestState)>,
}

impl PermissionBroker {
    pub fn request(&mut self, request: PortalRequest) -> Result<(), ContractError> {
        if request.id == 0 {
            return Err(ContractError::InvalidRequestId);
        }
        if self.requests.contains_key(&request.id) {
            return Err(ContractError::DuplicateRequest);
        }
        self.requests
            .insert(request.id, (request, RequestState::Pending));
        Ok(())
    }

    pub fn resolve(
        &mut self,
        id: u64,
        decision: PortalDecision,
    ) -> Result<RequestState, ContractError> {
        let (_, state) = self
            .requests
            .get_mut(&id)
            .ok_or(ContractError::UnknownRequest)?;
        if *state != RequestState::Pending {
            return Err(ContractError::RequestAlreadyResolved);
        }
        *state = match decision {
            PortalDecision::AllowOnce => RequestState::AllowedOnce,
            PortalDecision::Deny => RequestState::Denied,
            PortalDecision::Unavailable => RequestState::Unavailable,
        };
        Ok(*state)
    }

    pub fn state(&self, id: u64) -> Option<RequestState> {
        self.requests.get(&id).map(|(_, state)| *state)
    }

    pub fn fail_pending_unavailable(&mut self) -> usize {
        let mut changed = 0;
        for (_, state) in self.requests.values_mut() {
            if *state == RequestState::Pending {
                *state = RequestState::Unavailable;
                changed += 1;
            }
        }
        changed
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExtensionManifest {
    pub id: ApplicationId,
    pub name: String,
    pub executable: String,
    pub capabilities: Vec<Capability>,
}

impl ExtensionManifest {
    pub fn parse(contents: &str) -> Result<Self, ContractError> {
        let document = parse_manifest_document(contents)?;
        let version = document
            .get("version")
            .and_then(|value| value.parse::<i64>().ok())
            .ok_or(ContractError::InvalidManifest)?;
        if version != EXTENSION_MANIFEST_VERSION {
            return Err(ContractError::UnsupportedManifestVersion);
        }
        let id = ApplicationId::parse(quoted_value(&document, "id")?)?;
        let name = document
            .get("name")
            .and_then(|value| unquote(value))
            .filter(|name| !name.trim().is_empty() && name.len() <= 80)
            .ok_or(ContractError::InvalidManifest)?
            .to_owned();
        let executable = document
            .get("executable")
            .and_then(|value| unquote(value))
            .filter(|path| Path::new(path).is_absolute())
            .ok_or(ContractError::InvalidManifest)?
            .to_owned();
        let values = array_values(
            document
                .get("capabilities")
                .ok_or(ContractError::InvalidManifest)?,
        )?;
        let mut capabilities = Vec::with_capacity(values.len());
        for value in values {
            let capability = Capability::parse(value).ok_or(ContractError::UnknownCapability)?;
            if capabilities.contains(&capability) {
                return Err(ContractError::DuplicateCapability);
            }
            capabilities.push(capability);
        }
        Ok(Self {
            id,
            name,
            executable,
            capabilities,
        })
    }
}

fn parse_manifest_document(contents: &str) -> Result<BTreeMap<String, String>, ContractError> {
    let mut document = BTreeMap::new();
    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once('=').ok_or(ContractError::InvalidManifest)?;
        let key = key.trim();
        let value = value.trim();
        if !matches!(
            key,
            "version" | "id" | "name" | "executable" | "capabilities"
        ) || value.is_empty()
            || document.insert(key.to_owned(), value.to_owned()).is_some()
        {
            return Err(ContractError::InvalidManifest);
        }
    }
    Ok(document)
}

fn unquote(value: &str) -> Option<&str> {
    let quote = value.chars().next()?;
    if !matches!(quote, '\'' | '"') || !value.ends_with(quote) || value.len() < 2 {
        return None;
    }
    let value = &value[1..value.len() - 1];
    (!value.contains(quote) && !value.contains('\\')).then_some(value)
}

fn quoted_value<'a>(
    document: &'a BTreeMap<String, String>,
    key: &str,
) -> Result<&'a str, ContractError> {
    document
        .get(key)
        .and_then(|value| unquote(value))
        .ok_or(ContractError::InvalidManifest)
}

fn array_values(value: &str) -> Result<Vec<&str>, ContractError> {
    let value = value
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
        .ok_or(ContractError::InvalidManifest)?
        .trim();
    if value.is_empty() {
        return Ok(Vec::new());
    }
    value
        .split(',')
        .map(|entry| unquote(entry.trim()).ok_or(ContractError::InvalidManifest))
        .collect()
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExtensionState {
    Disabled,
    Stopped,
    Starting,
    Running { pid: u32 },
    Failed { reason: String },
    Stopping,
}

pub struct ExtensionLifecycle {
    state: ExtensionState,
}

impl Default for ExtensionLifecycle {
    fn default() -> Self {
        Self {
            state: ExtensionState::Disabled,
        }
    }
}

impl ExtensionLifecycle {
    pub fn state(&self) -> &ExtensionState {
        &self.state
    }

    pub fn enable(&mut self) -> Result<(), ContractError> {
        self.transition(ExtensionState::Disabled, ExtensionState::Stopped)
    }

    pub fn begin_start(&mut self) -> Result<(), ContractError> {
        match self.state {
            ExtensionState::Stopped | ExtensionState::Failed { .. } => {
                self.state = ExtensionState::Starting;
                Ok(())
            }
            _ => Err(ContractError::InvalidLifecycleTransition),
        }
    }

    pub fn started(&mut self, pid: u32) -> Result<(), ContractError> {
        if pid == 0 {
            return Err(ContractError::InvalidProcessId);
        }
        self.transition(ExtensionState::Starting, ExtensionState::Running { pid })
    }

    pub fn crashed(&mut self, reason: impl Into<String>) -> Result<(), ContractError> {
        if !matches!(
            self.state,
            ExtensionState::Starting | ExtensionState::Running { .. }
        ) {
            return Err(ContractError::InvalidLifecycleTransition);
        }
        self.state = ExtensionState::Failed {
            reason: reason.into(),
        };
        Ok(())
    }

    pub fn begin_stop(&mut self) -> Result<(), ContractError> {
        if !matches!(self.state, ExtensionState::Running { .. }) {
            return Err(ContractError::InvalidLifecycleTransition);
        }
        self.state = ExtensionState::Stopping;
        Ok(())
    }

    pub fn stopped(&mut self) -> Result<(), ContractError> {
        self.transition(ExtensionState::Stopping, ExtensionState::Stopped)
    }

    pub fn disable(&mut self) -> Result<(), ContractError> {
        if matches!(
            self.state,
            ExtensionState::Running { .. } | ExtensionState::Stopping
        ) {
            return Err(ContractError::InvalidLifecycleTransition);
        }
        self.state = ExtensionState::Disabled;
        Ok(())
    }

    fn transition(
        &mut self,
        expected: ExtensionState,
        next: ExtensionState,
    ) -> Result<(), ContractError> {
        if self.state != expected {
            return Err(ContractError::InvalidLifecycleTransition);
        }
        self.state = next;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContractError {
    InvalidApplicationId,
    InvalidWorkspaceId,
    InvalidRequestId,
    InvalidProcessId,
    DuplicateRequest,
    UnknownRequest,
    RequestAlreadyResolved,
    InvalidManifest,
    UnsupportedManifestVersion,
    UnknownCapability,
    DuplicateCapability,
    InvalidLifecycleTransition,
}

impl fmt::Display for ContractError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for ContractError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(id: u64) -> PortalRequest {
        PortalRequest {
            id,
            workspace: WorkspaceId::new(2).unwrap(),
            application: ApplicationId::parse("org.example.Editor").unwrap(),
            capability: Capability::OpenFile,
        }
    }

    #[test]
    fn portal_requests_have_no_ambient_authority() {
        let mut broker = PermissionBroker::default();
        broker.request(request(1)).unwrap();
        assert_eq!(broker.state(1), Some(RequestState::Pending));
        assert_eq!(
            broker.resolve(1, PortalDecision::Deny),
            Ok(RequestState::Denied)
        );
        assert_eq!(
            broker.resolve(1, PortalDecision::AllowOnce),
            Err(ContractError::RequestAlreadyResolved)
        );
    }

    #[test]
    fn unavailable_backend_fails_every_pending_request_closed() {
        let mut broker = PermissionBroker::default();
        broker.request(request(1)).unwrap();
        broker.request(request(2)).unwrap();
        assert_eq!(broker.fail_pending_unavailable(), 2);
        assert_eq!(broker.state(1), Some(RequestState::Unavailable));
        assert_eq!(broker.state(2), Some(RequestState::Unavailable));
    }

    #[test]
    fn manifest_is_versioned_explicit_and_absolute() {
        let manifest = ExtensionManifest::parse(
            r#"
version = 1
id = "org.resf.outpost.Example"
name = "Outpost Example"
executable = "/usr/libexec/outpost-example-extension"
capabilities = ["notifications", "open-file"]
"#,
        )
        .unwrap();
        assert_eq!(manifest.id.as_str(), "org.resf.outpost.Example");
        assert_eq!(
            manifest.capabilities,
            vec![Capability::Notifications, Capability::OpenFile]
        );
    }

    #[test]
    fn manifest_rejects_unknown_version_capability_and_relative_command() {
        assert_eq!(
            ExtensionManifest::parse(
                "version=2\nid='org.example.Bad'\nname='Bad'\nexecutable='/bin/false'\ncapabilities=[]\n"
            ),
            Err(ContractError::UnsupportedManifestVersion)
        );
        assert_eq!(
            ExtensionManifest::parse(
                "version=1\nid='org.example.Bad'\nname='Bad'\nexecutable='/bin/false'\ncapabilities=['ambient-root']\n"
            ),
            Err(ContractError::UnknownCapability)
        );
        assert_eq!(
            ExtensionManifest::parse(
                "version=1\nid='org.example.Bad'\nname='Bad'\nexecutable='bad'\ncapabilities=[]\n"
            ),
            Err(ContractError::InvalidManifest)
        );
    }

    #[test]
    fn extension_crash_is_contained_and_retryable() {
        let mut lifecycle = ExtensionLifecycle::default();
        lifecycle.enable().unwrap();
        lifecycle.begin_start().unwrap();
        lifecycle.started(42).unwrap();
        lifecycle.crashed("exit status 1").unwrap();
        assert_eq!(
            lifecycle.state(),
            &ExtensionState::Failed {
                reason: "exit status 1".to_owned()
            }
        );
        lifecycle.begin_start().unwrap();
        lifecycle.started(43).unwrap();
        assert_eq!(lifecycle.state(), &ExtensionState::Running { pid: 43 });
    }

    #[test]
    fn running_extension_must_stop_before_disable() {
        let mut lifecycle = ExtensionLifecycle::default();
        lifecycle.enable().unwrap();
        lifecycle.begin_start().unwrap();
        lifecycle.started(42).unwrap();
        assert_eq!(
            lifecycle.disable(),
            Err(ContractError::InvalidLifecycleTransition)
        );
        lifecycle.begin_stop().unwrap();
        lifecycle.stopped().unwrap();
        lifecycle.disable().unwrap();
        assert_eq!(lifecycle.state(), &ExtensionState::Disabled);
    }
}
