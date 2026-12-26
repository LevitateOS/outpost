//! Native Workspace wizard bridge. GTK owns editing; policy and launch stay here.
use super::*;

impl State {
    pub fn open_workspace_creation(&mut self) -> Result<(), String> {
        let target = self
            .workspace_active
            .iter()
            .position(|active| !active)
            .unwrap_or(self.workspace_models.len());
        let draft = WorkspaceCreationState::for_workspace(&self.machine_policy, target);
        let token = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        let offer = creation_offer(&draft, &self.machine_policy, token);
        let path = outpost_tokens::runtime_path("outpost-workspace-create");
        let temporary = path.with_extension("tmp");
        fs::write(&temporary, offer)
            .and_then(|()| fs::rename(&temporary, &path))
            .map_err(|e| format!("Could not open Workspace dialog: {e}"))?;
        self.workspace_creation = Some(draft);
        self.native_shell.creation_token = Some(token);
        self.set_overview_hovered(None);
        self.output_dirty = true;
        Ok(())
    }
    pub fn cancel_workspace_creation(&mut self, token: &str) -> Result<(), String> {
        check_token(self.native_shell.creation_token, token)?;
        self.workspace_creation = None;
        self.native_shell.creation_token = None;
        let _ = fs::remove_file(outpost_tokens::runtime_path("outpost-workspace-create"));
        self.output_dirty = true;
        Ok(())
    }
    pub fn submit_workspace_creation(
        &mut self,
        token: &str,
        fields: &[&str],
    ) -> Result<(), String> {
        check_token(self.native_shell.creation_token, token)?;
        let pending = self
            .workspace_creation
            .as_ref()
            .ok_or("This Workspace dialog has expired.")?;
        let target = self
            .workspace_active
            .iter()
            .position(|active| !active)
            .unwrap_or(self.workspace_models.len());
        if pending.target_index != target {
            return Err("The Workspace list changed. Reopen New Workspace.".into());
        }
        let draft = parse_creation(&self.machine_policy, target, fields)?;
        let previous = self.preferences.clone();
        if let Err(error) = self.add_workspace(draft) {
            // A failed launch must not leave draft choices in the next saved preferences.
            if let Some(model) = self.workspace_models.get_mut(target)
                && let Some(title) = previous.workspace_names.get(target)
            {
                model.set_name(title.clone());
            }
            self.preferences = previous;
            return Err(workspace_launch_error_detail(&error));
        }
        self.workspace_creation = None;
        self.native_shell.creation_token = None;
        let _ = fs::remove_file(outpost_tokens::runtime_path("outpost-workspace-create"));
        Ok(())
    }
}
fn check_token(current: Option<u64>, value: &str) -> Result<(), String> {
    if current.is_some() && value.parse::<u64>().ok() == current {
        Ok(())
    } else {
        Err("This Workspace dialog has expired. Open New Workspace again.".into())
    }
}
fn creation_offer(draft: &WorkspaceCreationState, policy: &MachinePolicy, token: u64) -> String {
    let mut offer = format!(
        "v1 {token}\ntitle {}\nprofile {}\nroot {} {}\nnetwork {} {}\nreadwrite {}\n",
        encode_hex_text(&draft.title_input),
        draft.profile.label(),
        u8::from(draft.root_access == RootAccess::Allowed),
        u8::from(policy.root_access_allowed()),
        u8::from(draft.network_access == NetworkAccess::Enabled),
        u8::from(policy.network_access_allowed()),
        u8::from(policy.read_write_shares_allowed())
    );
    for profile in WorkspaceProfile::ALL {
        offer.push_str(&format!(
            "profile-option {} {}\n",
            profile.label(),
            u8::from(policy.allows_profile(profile))
        ));
    }
    for capability in WorkspaceCapability::ALL {
        let available = workspace_capability_backend_available(capability);
        offer.push_str(&format!(
            "capability {} {} {} {}\n",
            capability.label(),
            u8::from(!draft.disabled_capabilities.contains(&capability)),
            u8::from(available && policy.capability_allowed(capability)),
            encode_hex_text(workspace_capability_title(capability))
        ));
    }
    offer
}
fn parse_creation(
    policy: &MachinePolicy,
    target: usize,
    fields: &[&str],
) -> Result<WorkspaceCreationState, String> {
    let [profile, root, network, disabled, title, shares] = fields else {
        return Err("Invalid Workspace configuration.".into());
    };
    let mut draft = WorkspaceCreationState::for_workspace(policy, target);
    draft.profile = WorkspaceProfile::parse(profile).ok_or("Unknown Workspace profile.")?;
    if !policy.allows_profile(draft.profile) {
        return Err("That profile is disabled by administrator policy.".into());
    }
    let boolean = |value: &str| match value {
        "1" => Ok(true),
        "0" => Ok(false),
        _ => Err("Invalid Workspace option.".to_owned()),
    };
    let root = boolean(root)?;
    let network = boolean(network)?;
    if root && !policy.root_access_allowed() {
        return Err("Root access is disabled by administrator policy.".into());
    }
    if network && !policy.network_access_allowed() {
        return Err("Network access is disabled by administrator policy.".into());
    }
    draft.root_access = if root {
        RootAccess::Allowed
    } else {
        RootAccess::Blocked
    };
    draft.network_access = if network {
        NetworkAccess::Enabled
    } else {
        NetworkAccess::Disabled
    };
    if draft.profile == WorkspaceProfile::HostAccess && !network {
        return Err(
            "Host Access uses the host network. Choose an isolated profile to disable networking."
                .into(),
        );
    }
    draft.title_input = if *title == "-" {
        String::new()
    } else {
        decode_hex_text(title, 512).ok_or("Invalid Workspace name.")?
    };
    draft.disabled_capabilities = if *disabled == "-" {
        BTreeSet::new()
    } else {
        disabled
            .split(',')
            .map(|value| {
                WorkspaceCapability::parse(value)
                    .ok_or_else(|| "Unknown Workspace capability.".to_owned())
            })
            .collect::<Result<_, _>>()?
    };
    if draft
        .disabled_capabilities
        .contains(&WorkspaceCapability::SoftwareInstall)
        != draft
            .disabled_capabilities
            .contains(&WorkspaceCapability::SoftwareUpdate)
    {
        return Err("Installation and updates share one system package control.".into());
    }
    for capability in WorkspaceCapability::ALL {
        if !workspace_capability_backend_available(capability)
            && draft.disabled_capabilities.contains(&capability)
                == policy.capability_allowed(capability)
        {
            return Err("That capability has no verified OS-level control in this dialog.".into());
        }
        if !policy.capability_allowed(capability)
            && !draft.disabled_capabilities.contains(&capability)
        {
            return Err(format!(
                "{} is disabled by administrator policy.",
                workspace_capability_title(capability)
            ));
        }
    }
    if *shares != "-" {
        if draft.profile == WorkspaceProfile::HostAccess {
            return Err("Folder shares require an isolated Workspace.".into());
        }
        for value in shares.split(',') {
            if draft.shares.len() >= 32 {
                return Err("Use no more than 32 folder shares.".into());
            }
            let parts: Vec<_> = value.split(':').collect();
            let [access, host, destination] = parts.as_slice() else {
                return Err("Invalid folder share.".into());
            };
            draft.share_access = match *access {
                "ro" => ShareAccess::ReadOnly,
                "rw" if policy.read_write_shares_allowed() => ShareAccess::ReadWrite,
                _ => return Err("That folder access is unavailable.".into()),
            };
            draft.host_share_path_input =
                decode_hex_text(host, 4096).ok_or("Invalid host folder.")?;
            draft.workspace_share_path_input =
                decode_hex_text(destination, 4096).ok_or("Invalid Workspace folder.")?;
            if draft.host_share_path_input.is_empty() {
                return Err("Enter a host folder.".into());
            }
            commit_pending_workspace_share(&mut draft)?;
        }
    }
    Ok(draft)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn creation_rejects_stale_requests_and_policy_bypasses() {
        assert!(check_token(None, "1").is_err());
        assert!(check_token(Some(2), "1").is_err());
        assert!(check_token(Some(2), "2").is_ok());
        let policy = MachinePolicy::parse("version=1\nallowed-profiles=sandboxed\nallow-root=no\nallow-network=no\nallow-read-write-shares=no\nrequire-selinux-enforcing=no\nrequired-selinux-policy=any\n").unwrap();
        assert!(parse_creation(&policy, 1, &["host-access", "0", "0", "-", "-", "-"]).is_err());
        assert!(parse_creation(&policy, 1, &["sandboxed", "1", "0", "-", "-", "-"]).is_err());
        assert!(parse_creation(&policy, 1, &["sandboxed", "0", "1", "-", "-", "-"]).is_err());
        let draft =
            parse_creation(&policy, 1, &["sandboxed", "0", "0", "-", "436166c3a9", "-"]).unwrap();
        assert_eq!(draft.title_input, "Café");
        assert_eq!(draft.root_access, RootAccess::Blocked);
        assert!(parse_creation(&policy, 1, &["sandboxed", "0", "0", "bogus", "-", "-"]).is_err());
        assert!(parse_creation(&policy, 1, &["sandboxed", "0", "0", "-", "zz", "-"]).is_err());
        assert!(
            parse_creation(
                &policy,
                1,
                &["sandboxed", "0", "0", "-", "-", "rw:2f746d70:2f64617461"]
            )
            .is_err()
        );
        assert!(
            parse_creation(
                &policy,
                1,
                &["sandboxed", "0", "0", "-", "-", "ro:2f:2f64617461"]
            )
            .is_err()
        );
        let draft = parse_creation(
            &policy,
            1,
            &["sandboxed", "0", "0", "-", "-", "ro:2f746d70:2f64617461"],
        )
        .unwrap();
        assert_eq!(draft.shares.len(), 1);
        assert!(
            parse_creation(
                &policy,
                1,
                &[
                    "sandboxed",
                    "0",
                    "0",
                    "-",
                    "-",
                    "ro:2f746d70:2f64617461,ro:2f746d70:2f64617461"
                ]
            )
            .is_err()
        );
    }
}
