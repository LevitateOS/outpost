use std::{fmt, fs, io, os::unix::fs::MetadataExt, path::Path};

use crate::validate_session_id;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SelinuxTransition {
    pub role: Option<String>,
    pub level: Option<String>,
    pub use_current_range: bool,
}

impl SelinuxTransition {
    pub fn is_requested(&self) -> bool {
        self.role.is_some() || self.level.is_some() || self.use_current_range
    }

    pub fn environment(&self) -> Vec<String> {
        let mut values = Vec::new();
        if let Some(role) = &self.role {
            values.push(format!("SELINUX_ROLE_REQUESTED={role}"));
        }
        if let Some(level) = &self.level {
            values.push(format!("SELINUX_LEVEL_REQUESTED={level}"));
        }
        if self.use_current_range {
            values.push("SELINUX_USE_CURRENT_RANGE=1".to_owned());
        }
        values
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LoginManagerConfiguration {
    pub default_session: Option<String>,
    pub selinux: SelinuxTransition,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConfigurationError {
    Io(io::ErrorKind),
    Untrusted,
    Invalid,
}

impl fmt::Display for ConfigurationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(kind) => write!(formatter, "configuration I/O failed: {kind:?}"),
            Self::Untrusted => formatter.write_str("configuration is not root-owned and immutable"),
            Self::Invalid => formatter.write_str("configuration is invalid"),
        }
    }
}

impl std::error::Error for ConfigurationError {}

pub fn load_trusted_configuration(
    path: &Path,
) -> Result<LoginManagerConfiguration, ConfigurationError> {
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(LoginManagerConfiguration::default());
        }
        Err(error) => return Err(ConfigurationError::Io(error.kind())),
    };
    if !metadata.is_file() || metadata.uid() != 0 || metadata.mode() & 0o022 != 0 {
        return Err(ConfigurationError::Untrusted);
    }
    let contents =
        fs::read_to_string(path).map_err(|error| ConfigurationError::Io(error.kind()))?;
    parse_configuration(&contents)
}

pub fn parse_configuration(
    contents: &str,
) -> Result<LoginManagerConfiguration, ConfigurationError> {
    let mut configuration = LoginManagerConfiguration::default();
    let mut section = "";
    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = &line[1..line.len() - 1];
            if !matches!(section, "Login" | "SELinux") {
                return Err(ConfigurationError::Invalid);
            }
            continue;
        }
        let (key, value) = line.split_once('=').ok_or(ConfigurationError::Invalid)?;
        let key = key.trim();
        let value = value.trim();
        match (section, key) {
            ("Login", "DefaultSession") if !value.is_empty() => {
                validate_session_id(value).map_err(|_| ConfigurationError::Invalid)?;
                configuration.default_session = Some(value.to_owned());
            }
            ("SELinux", "Role") if valid_role(value) => {
                configuration.selinux.role = Some(value.to_owned());
            }
            ("SELinux", "Level") if valid_level(value) => {
                configuration.selinux.level = Some(value.to_owned());
            }
            ("SELinux", "UseCurrentRange") => {
                configuration.selinux.use_current_range = match value {
                    "true" => true,
                    "false" => false,
                    _ => return Err(ConfigurationError::Invalid),
                };
            }
            _ => return Err(ConfigurationError::Invalid),
        }
    }
    if configuration.selinux.level.is_some() && configuration.selinux.use_current_range {
        return Err(ConfigurationError::Invalid);
    }
    Ok(configuration)
}

fn valid_role(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value.ends_with("_r")
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

fn valid_level(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 256
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b':' | b'-' | b'.' | b',')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_default_and_administrator_selinux_transition() {
        let configuration = parse_configuration(
            "[Login]\nDefaultSession=outpost\n[SELinux]\nRole=staff_r\nLevel=s0-s3:c0.c7\n",
        )
        .unwrap();
        assert_eq!(configuration.default_session.as_deref(), Some("outpost"));
        assert_eq!(configuration.selinux.role.as_deref(), Some("staff_r"));
        assert_eq!(
            configuration.selinux.environment(),
            [
                "SELINUX_ROLE_REQUESTED=staff_r",
                "SELINUX_LEVEL_REQUESTED=s0-s3:c0.c7",
            ]
        );
    }

    #[test]
    fn accepts_current_range_without_allocating_a_level() {
        let configuration = parse_configuration("[SELinux]\nUseCurrentRange=true\n").unwrap();
        assert_eq!(
            configuration.selinux.environment(),
            ["SELINUX_USE_CURRENT_RANGE=1"]
        );
    }

    #[test]
    fn rejects_ambiguous_or_unbounded_transitions() {
        for contents in [
            "[SELinux]\nRole=staff_r;evil\n",
            "[SELinux]\nLevel=s0 /tmp/policy\n",
            "[SELinux]\nLevel=s0\nUseCurrentRange=true\n",
            "[SELinux]\nUnknown=value\n",
            "[Unknown]\nValue=true\n",
        ] {
            assert_eq!(
                parse_configuration(contents),
                Err(ConfigurationError::Invalid)
            );
        }
    }
}
