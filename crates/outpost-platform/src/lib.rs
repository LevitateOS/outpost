#![forbid(unsafe_code)]

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::{Component, Path, PathBuf},
};

pub const PLATFORM_PROTOCOL_VERSION: u16 = 1;
pub const EXTENSION_MANIFEST_VERSION: i64 = 1;
pub const WORKSPACE_POLICY_VERSION: u16 = 1;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WorkspaceProfile {
    #[default]
    HostAccess,
    Ephemeral,
    Sandboxed,
}

impl WorkspaceProfile {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "host-access" => Some(Self::HostAccess),
            "ephemeral" => Some(Self::Ephemeral),
            "sandboxed" => Some(Self::Sandboxed),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::HostAccess => "host-access",
            Self::Ephemeral => "ephemeral",
            Self::Sandboxed => "sandboxed",
        }
    }

    pub const fn is_disposable(self) -> bool {
        matches!(self, Self::Ephemeral | Self::Sandboxed)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RootAccess {
    #[default]
    Blocked,
    Allowed,
}

impl RootAccess {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "blocked" => Some(Self::Blocked),
            "allowed" => Some(Self::Allowed),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Blocked => "blocked",
            Self::Allowed => "allowed",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum NetworkAccess {
    Disabled,
    #[default]
    Enabled,
}

impl NetworkAccess {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "disabled" => Some(Self::Disabled),
            "enabled" => Some(Self::Enabled),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::Enabled => "enabled",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShareAccess {
    ReadOnly,
    ReadWrite,
}

impl ShareAccess {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "read-only" => Some(Self::ReadOnly),
            "read-write" => Some(Self::ReadWrite),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::ReadOnly => "read-only",
            Self::ReadWrite => "read-write",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FolderShare {
    id: u64,
    host_path: PathBuf,
    access: ShareAccess,
}

impl FolderShare {
    pub fn new(id: u64, host_path: PathBuf, access: ShareAccess) -> Result<Self, ContractError> {
        if id == 0 {
            return Err(ContractError::InvalidShareId);
        }
        validate_share_path(&host_path)?;
        Ok(Self {
            id,
            host_path,
            access,
        })
    }

    pub const fn id(&self) -> u64 {
        self.id
    }

    pub fn host_path(&self) -> &Path {
        &self.host_path
    }

    pub const fn access(&self) -> ShareAccess {
        self.access
    }

    pub fn mount_path(&self) -> PathBuf {
        PathBuf::from(format!("/run/outpost/shares/{}", self.id))
    }
}

fn validate_share_path(path: &Path) -> Result<(), ContractError> {
    if !path.is_absolute() || path == Path::new("/") {
        return Err(ContractError::InvalidSharePath);
    }
    let normalized = path.components().collect::<PathBuf>();
    if normalized.as_os_str().as_bytes() != path.as_os_str().as_bytes() {
        return Err(ContractError::InvalidSharePath);
    }
    if path.components().any(|component| {
        matches!(
            component,
            Component::ParentDir | Component::CurDir | Component::Prefix(_)
        )
    }) {
        return Err(ContractError::InvalidSharePath);
    }
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkspacePolicy {
    workspace: WorkspaceId,
    profile: WorkspaceProfile,
    root_access: RootAccess,
    network_access: NetworkAccess,
    shares: Vec<FolderShare>,
}

impl WorkspacePolicy {
    pub fn new(workspace: WorkspaceId) -> Self {
        Self {
            workspace,
            profile: WorkspaceProfile::default(),
            root_access: RootAccess::default(),
            network_access: NetworkAccess::default(),
            shares: Vec::new(),
        }
    }

    pub fn with_profile(mut self, profile: WorkspaceProfile) -> Self {
        self.profile = profile;
        self
    }

    pub fn with_root_access(mut self, root_access: RootAccess) -> Self {
        self.root_access = root_access;
        self
    }

    pub fn with_network_access(mut self, network_access: NetworkAccess) -> Self {
        self.network_access = network_access;
        self
    }

    pub fn with_share(mut self, share: FolderShare) -> Self {
        self.shares.push(share);
        self
    }

    pub fn seal(self) -> Result<SealedWorkspacePolicy, ContractError> {
        validate_workspace_policy(&self)?;
        let canonical = self.serialize();
        Ok(SealedWorkspacePolicy {
            policy: self,
            canonical,
        })
    }

    fn serialize(&self) -> String {
        let mut value = format!(
            "version={WORKSPACE_POLICY_VERSION}\nworkspace={}\nprofile={}\nroot={}\nnetwork={}\n",
            self.workspace.get(),
            self.profile.label(),
            self.root_access.label(),
            self.network_access.label(),
        );
        for share in &self.shares {
            value.push_str(&format!(
                "share={}:{}:{}\n",
                share.id,
                share.access.label(),
                encode_hex(share.host_path.as_os_str().as_bytes())
            ));
        }
        value
    }

    pub fn parse(contents: &str) -> Result<SealedWorkspacePolicy, ContractError> {
        let mut version = None;
        let mut workspace = None;
        let mut profile = None;
        let mut root_access = None;
        let mut network_access = None;
        let mut shares = Vec::new();
        for line in contents.lines() {
            let (key, value) = line
                .split_once('=')
                .ok_or(ContractError::InvalidWorkspacePolicy)?;
            match key {
                "version" if version.is_none() => {
                    version = value.parse::<u16>().ok();
                }
                "workspace" if workspace.is_none() => {
                    workspace = value
                        .parse::<u32>()
                        .ok()
                        .and_then(|value| WorkspaceId::new(value).ok());
                }
                "profile" if profile.is_none() => {
                    profile = WorkspaceProfile::parse(value);
                }
                "root" if root_access.is_none() => {
                    root_access = RootAccess::parse(value);
                }
                "network" if network_access.is_none() => {
                    network_access = NetworkAccess::parse(value);
                }
                "share" => shares.push(parse_folder_share(value)?),
                _ => return Err(ContractError::InvalidWorkspacePolicy),
            }
        }
        if version != Some(WORKSPACE_POLICY_VERSION) {
            return Err(ContractError::UnsupportedWorkspacePolicyVersion);
        }
        let policy = Self {
            workspace: workspace.ok_or(ContractError::InvalidWorkspacePolicy)?,
            profile: profile.ok_or(ContractError::InvalidWorkspacePolicy)?,
            root_access: root_access.ok_or(ContractError::InvalidWorkspacePolicy)?,
            network_access: network_access.ok_or(ContractError::InvalidWorkspacePolicy)?,
            shares,
        };
        policy.seal()
    }
}

fn validate_workspace_policy(policy: &WorkspacePolicy) -> Result<(), ContractError> {
    if policy.profile == WorkspaceProfile::HostAccess && !policy.shares.is_empty() {
        return Err(ContractError::SharesRequireDisposableProfile);
    }
    let mut ids = BTreeSet::new();
    let mut paths = BTreeSet::new();
    for share in &policy.shares {
        validate_share_path(&share.host_path)?;
        if !ids.insert(share.id) || !paths.insert(share.host_path.clone()) {
            return Err(ContractError::DuplicateShare);
        }
    }
    Ok(())
}

fn parse_folder_share(value: &str) -> Result<FolderShare, ContractError> {
    let mut fields = value.split(':');
    let id = fields
        .next()
        .and_then(|value| value.parse::<u64>().ok())
        .ok_or(ContractError::InvalidWorkspacePolicy)?;
    let access = fields
        .next()
        .and_then(ShareAccess::parse)
        .ok_or(ContractError::InvalidWorkspacePolicy)?;
    let path = fields
        .next()
        .and_then(decode_hex)
        .map(std::ffi::OsString::from_vec)
        .map(PathBuf::from)
        .ok_or(ContractError::InvalidWorkspacePolicy)?;
    if fields.next().is_some() {
        return Err(ContractError::InvalidWorkspacePolicy);
    }
    FolderShare::new(id, path, access)
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        encoded.push(char::from(HEX[usize::from(byte >> 4)]));
        encoded.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    encoded
}

fn decode_hex(value: &str) -> Option<Vec<u8>> {
    if !value.len().is_multiple_of(2) {
        return None;
    }
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len() / 2);
    for index in (0..bytes.len()).step_by(2) {
        let high = char::from(bytes[index]).to_digit(16)?;
        let low = char::from(bytes[index + 1]).to_digit(16)?;
        decoded.push(u8::try_from((high << 4) | low).ok()?);
    }
    Some(decoded)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SealedWorkspacePolicy {
    policy: WorkspacePolicy,
    canonical: String,
}

impl SealedWorkspacePolicy {
    pub const fn workspace(&self) -> WorkspaceId {
        self.policy.workspace
    }

    pub const fn profile(&self) -> WorkspaceProfile {
        self.policy.profile
    }

    pub const fn root_access(&self) -> RootAccess {
        self.policy.root_access
    }

    pub const fn network_access(&self) -> NetworkAccess {
        self.policy.network_access
    }

    pub fn shares(&self) -> &[FolderShare] {
        &self.policy.shares
    }

    pub fn canonical(&self) -> &str {
        &self.canonical
    }
}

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
    InvalidShareId,
    InvalidSharePath,
    DuplicateShare,
    SharesRequireDisposableProfile,
    InvalidWorkspacePolicy,
    UnsupportedWorkspacePolicyVersion,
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
    fn new_workspace_policy_defaults_to_host_root_blocked_and_network_enabled() {
        let policy = WorkspacePolicy::new(WorkspaceId::new(1).unwrap())
            .seal()
            .unwrap();
        assert_eq!(policy.profile(), WorkspaceProfile::HostAccess);
        assert_eq!(policy.root_access(), RootAccess::Blocked);
        assert_eq!(policy.network_access(), NetworkAccess::Enabled);
        assert!(policy.shares().is_empty());
    }

    #[test]
    fn sealed_policy_round_trips_non_utf8_paths_without_mutable_fields() {
        let host_path = PathBuf::from(std::ffi::OsString::from_vec(vec![
            b'/', b's', b'r', b'v', b'/', 0xf0,
        ]));
        let policy = WorkspacePolicy::new(WorkspaceId::new(4).unwrap())
            .with_profile(WorkspaceProfile::Sandboxed)
            .with_root_access(RootAccess::Allowed)
            .with_network_access(NetworkAccess::Disabled)
            .with_share(FolderShare::new(9, host_path.clone(), ShareAccess::ReadWrite).unwrap())
            .seal()
            .unwrap();
        let parsed = WorkspacePolicy::parse(policy.canonical()).unwrap();
        assert_eq!(parsed, policy);
        assert_eq!(parsed.shares()[0].host_path(), host_path);
        assert_eq!(
            parsed.shares()[0].mount_path(),
            PathBuf::from("/run/outpost/shares/9")
        );
    }

    #[test]
    fn host_profile_rejects_shares_and_disposable_profiles_accept_them() {
        let share =
            FolderShare::new(1, PathBuf::from("/srv/project"), ShareAccess::ReadOnly).unwrap();
        assert_eq!(
            WorkspacePolicy::new(WorkspaceId::new(1).unwrap())
                .with_share(share.clone())
                .seal(),
            Err(ContractError::SharesRequireDisposableProfile)
        );
        assert!(
            WorkspacePolicy::new(WorkspaceId::new(1).unwrap())
                .with_profile(WorkspaceProfile::Ephemeral)
                .with_share(share)
                .seal()
                .is_ok()
        );
    }

    #[test]
    fn policy_rejects_duplicate_broad_relative_and_parent_shares() {
        for path in ["/", "relative", "/srv/../secret", "/srv/./project"] {
            assert_eq!(
                FolderShare::new(1, PathBuf::from(path), ShareAccess::ReadOnly),
                Err(ContractError::InvalidSharePath)
            );
        }
        let first = FolderShare::new(1, PathBuf::from("/srv/one"), ShareAccess::ReadOnly).unwrap();
        let duplicate_id =
            FolderShare::new(1, PathBuf::from("/srv/two"), ShareAccess::ReadOnly).unwrap();
        assert_eq!(
            WorkspacePolicy::new(WorkspaceId::new(1).unwrap())
                .with_profile(WorkspaceProfile::Sandboxed)
                .with_share(first)
                .with_share(duplicate_id)
                .seal(),
            Err(ContractError::DuplicateShare)
        );
    }

    #[test]
    fn policy_parser_rejects_unknown_duplicate_and_incomplete_fields() {
        let valid = WorkspacePolicy::new(WorkspaceId::new(1).unwrap())
            .seal()
            .unwrap()
            .canonical()
            .to_owned();
        assert_eq!(
            WorkspacePolicy::parse(&valid.replace("version=1", "version=2")),
            Err(ContractError::UnsupportedWorkspacePolicyVersion)
        );
        assert_eq!(
            WorkspacePolicy::parse(&(valid.clone() + "root=allowed\n")),
            Err(ContractError::InvalidWorkspacePolicy)
        );
        assert_eq!(
            WorkspacePolicy::parse("version=1\nworkspace=1\nprofile=host-access\nroot=blocked\n"),
            Err(ContractError::InvalidWorkspacePolicy)
        );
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
