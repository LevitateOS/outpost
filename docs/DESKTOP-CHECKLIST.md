# Outpost desktop capability checklist

This checklist describes what users and administrators should be able to do in
Outpost. For features provided by another service or application, the check
covers the desktop interaction. Blank **Status** and **Notes** cells mean the
capability has not been assessed.

This is the release capability target, not a claim that every row is currently
implemented. See [Using Outpost](USING-OUTPOST.md) and
[Managing Outpost](MANAGING-OUTPOST.md) for verified current behavior and
boundaries.

**Users control their desktop by default.** Unless an administrator explicitly
restricts a setting or action, the user can access and change it. An
administrator-supplied default is editable. A feature that starts off can
still be turned on by the user. A restriction applies only to its stated
scope and leaves unrelated choices available.

For each configurable feature, check user access with no policy, with an
editable default, with an explicit restriction and after that restriction
is removed. For example, locking VPN profile editing should still let users
connect to an existing VPN and edit their Wi-Fi profiles.

## Settings and administrator policy

| ID | Expected behavior | Status | Notes |
| --- | --- | --- | --- |
| POL-01 | With no policy configured, users can reach and change every user setting and invoke each desktop action. | | |
| POL-02 | Users can override an administrator's unlocked default and keep their choice across sign-ins. | | |
| POL-03 | An administrator can lock an individual value or prohibit an action. Settings, quick controls, shortcuts and automation respect the same restriction. | | |
| POL-04 | Locked controls show the effective value and explain the restriction in plain language. A blocked action explains why it failed. | | |
| POL-05 | Removing a restriction restores the user's ability to change the setting or perform the action. | | |
| POL-06 | Administrators can apply desktop settings and privileges through directory policy or configuration automation. | | |
| POL-07 | Administrators can apply a standard or strict set of desktop controls together and inspect the effective settings against a GUI security baseline. | | |
| POL-08 | Desktop security events are available to the system audit log for local review or forwarding. | | |

## Sign-in and session security

| ID | Expected behavior | Status | Notes |
| --- | --- | --- | --- |
| ID-01 | A local user can sign in, lock, unlock and sign out of a session. | | |
| ID-02 | Users can sign in with FreeIPA accounts on an enrolled system. | | |
| ID-03 | Users can sign in with Active Directory accounts on a joined system. | | |
| ID-04 | Directory users can sign in offline with cached credentials unless policy forbids it. | | |
| ID-05 | The greeter supports Entra ID and Google sign-in and honors configured device ownership checks. | | |
| ID-06 | The greeter displays a configured banner before sign-in. | | |
| ID-07 | Administrators can hide the account list and require users to enter an account name. | | |
| ID-08 | The greeter and unlock screen enforce configured failed-attempt limits and show when retry is available. | | |
| ID-09 | Users can sign in with PIV or CAC cards and card-mode security keys, with up to four readers connected. | | |
| ID-10 | Administrators can require a smart card for sign-in and unlock, disabling other methods. | | |
| ID-11 | The session can lock automatically when the user removes the smart card. | | |
| ID-12 | Users can sign in and unlock with a fingerprint. | | |
| ID-13 | Users can sign in with a FIDO2 security key. | | |
| ID-14 | Users can approve privilege prompts with a fingerprint or security key. | | |
| ID-15 | Sign-in unlocks the user's saved credentials, including after smart-card authentication. | | |
| ID-16 | On supported systems, users can unlock an encrypted disk and sign in with one passphrase. | | |
| ID-17 | Users can configure idle locking and its timeout. Administrators can enforce locking and timing. | | |
| ID-18 | Users can manage accounts through the desktop. Administrators can restrict account management. | | |
| ID-19 | The session honors a remote lock request from an authorized management service. | | |

## Devices, privacy and application access

| ID | Expected behavior | Status | Notes |
| --- | --- | --- | --- |
| DEV-01 | Users can grant camera access per app. Administrators can restrict or disable camera access. | | |
| DEV-02 | Users can grant microphone access per app. Administrators can restrict or disable microphone access independently of camera access. | | |
| DEV-03 | USB devices, including keyboards, mice and docks, work by default. Administrators can restrict specific devices or disable USB. | | |
| DEV-04 | Users can enable Bluetooth and pair devices. Administrators can restrict Bluetooth use. | | |
| DEV-05 | Apps request permission before accessing the camera, microphone, screen or files. Users can see active access and revoke grants. | | |
| DEV-06 | Users can review permissions, security status and authorized recovery key information in one place. | | |
| DEV-07 | Users can save files locally. Desktop save dialogs and file operations honor administrator restrictions on writing to disk. | | |
| DEV-08 | Desktop launchers honor system application allowlists and explain denied launches. | | |
| DEV-09 | Sign-in, applications and desktop controls work with SELinux enforcing. | | |
| DEV-10 | Audio and video from a higher security domain cannot be captured or routed into a lower security domain. | | |
| DEV-11 | The desktop sends no usage telemetry or automatic crash reports by default. | | |

## Shell, keyboard and appearance

| ID | Expected behavior | Status | Notes |
| --- | --- | --- | --- |
| UI-01 | First sign-in offers a short tour of the launcher, dock and settings. | | |
| UI-02 | Users can find and launch applications, switch windows and organize windows into groups. | | |
| UI-03 | One keyboard-accessible menu exposes all available desktop actions. | | |
| UI-04 | Users can open a Run dialog to execute a command. Administrators can disable it. | | |
| UI-05 | A single key shows available shortcuts. Users can reassign shortcuts unless those bindings are locked. | | |
| UI-06 | One click opens controls for sound, displays, networking, Bluetooth, power, notifications and themes, plus update status. | | |
| UI-07 | Users can set quiet hours, enable focus mode and configure screen-time limits. | | |
| UI-08 | Users can choose a theme and wallpaper in one place. The shell and native apps reflect the selection consistently. | | |
| UI-09 | Administrators can customize greeter and session artwork, logos and screensaver, and lock selected appearance settings. | | |
| UI-10 | Users can install and manage shell extensions and themes. Administrators can limit choices to an approved catalog or disable extensions. | | |
| UI-11 | Users can open an emoji picker and reuse clipboard history. Copy and paste work consistently across apps. | | |
| UI-12 | Users can capture and annotate screenshots, extract text from the screen and sample a color. | | |
| UI-13 | Users can open a drop-down terminal, search its output and jump to directories. | | |
| UI-14 | The calendar supports month and year navigation, world clocks and events from Google and Microsoft accounts. | | |
| UI-15 | Users can search file contents through an index stored on the device. | | |
| UI-16 | Users can enable and reset personalized app and file rankings and adaptive layouts. | | |
| UI-17 | The greeter, shell and settings work with a screen reader and keyboard navigation. | | |
| UI-18 | Users can work in English, Spanish, French, German, Japanese, Chinese and Korean, including text input. | | |

## Displays, power and peripherals

| ID | Expected behavior | Status | Notes |
| --- | --- | --- | --- |
| HW-01 | A Wayland session runs native apps and legacy X11 apps through XWayland. | | |
| HW-02 | The session works with integrated Intel and AMD graphics, discrete AMD and NVIDIA graphics, and hybrid laptops. | | |
| HW-03 | Users can arrange multiple monitors and retain a usable layout when docking and undocking. | | |
| HW-04 | On capable workstations, users can drive up to eight 4K displays in one session. | | |
| HW-05 | Users can set fractional scaling per display and enable HDR and variable refresh rate on supported displays. | | |
| HW-06 | Users can change power settings, including idle and lid behavior. Administrators can lock individual settings. | | |
| HW-07 | Closing and reopening a laptop lid suspends and resumes the session as configured, respecting screen lock. | | |
| HW-08 | Users can hibernate and resume on supported systems, including those with encrypted storage. | | |
| HW-09 | Users can cap battery charging at 80% on supported laptops. | | |
| HW-10 | Users can select audio inputs and outputs and use built-in or external cameras in calls. | | |
| HW-11 | Users can use a pen tablet with graphics applications. | | |
| HW-12 | Users can see GPU and AI accelerator utilization from the desktop. | | |

## Networking, sharing and remote sessions

| ID | Expected behavior | Status | Notes |
| --- | --- | --- | --- |
| NET-01 | Users can join enterprise Wi-Fi and edit Wi-Fi profiles. Administrators can restrict profile editing independently of connecting. | | |
| NET-02 | Users can share a Wi-Fi connection by QR code. | | |
| NET-03 | Users can connect through built-in VPN types and enterprise VPN clients. Administrators can restrict VPN profile editing independently of connecting. | | |
| NET-04 | Users can select printers and print from apps subject to configured printing policy. | | |
| NET-05 | Users can share a selected window or screen in a meeting and stop sharing. Administrators can prohibit screen sharing. | | |
| NET-06 | Remote desktop hosting starts off. Users can enable RDP unless an administrator restricts it. | | |
| NET-07 | Users can connect to a remote desktop from a graphical client. | | |
| NET-08 | Authorized remote support works without a physical display and can reconnect after a restart. | | |
| NET-09 | Virtual desktop clients can use multiple monitors and pass through permitted USB devices and smart cards. | | |
| NET-10 | Administrators can configure a thin-client session limited to connecting to virtual desktops. | | |
| NET-11 | Users can access paired phone apps, files, notifications and clipboard contents from the desktop. | | |
| NET-12 | Users can send files to nearby phones and computers. | | |

## Applications, updates and recovery

| ID | Expected behavior | Status | Notes |
| --- | --- | --- | --- |
| APP-01 | Users can open documents, mail, calendar events, web links and media in their preferred applications. | | |
| APP-02 | Users can open, fill and sign PDFs from the desktop. | | |
| APP-03 | Users can launch a virtualized application directly from the desktop. | | |
| APP-04 | Users can install and remove applications. Administrators can restrict installation and access to public software sources. | | |
| APP-05 | Users can view and apply application, system and firmware updates in one place. Administrators can restrict who applies updates and when. | | |
| APP-06 | Automatic security updates start off. Users can enable them unless policy sets the choice. | | |
| APP-07 | Users can start recovery from a failed update or broken session and return to a working desktop. | | |
| APP-08 | Users can back up and restore their files from a graphical tool. | | |
| APP-09 | Users can import files and desktop preferences from an existing Ubuntu account. | | |
| APP-10 | Users can initiate a bug report in one step and follow its status. Sending diagnostics requires consent. | | |

## Proposed optional assistant integration

These checks cover how an assistant interacts with Outpost when enabled.
The desktop remains usable with the assistant disabled.

| ID | Expected behavior | Status | Notes |
| --- | --- | --- | --- |
| AI-01 | Users can choose or disable an assistant. Administrators can disable it or restrict models, connections and data destinations. | | |
| AI-02 | Users can work offline with a local model and dictate into apps without sending audio off the device. | | |
| AI-03 | Users can ask for a settings change, review the action and undo the change in one step. | | |
| AI-04 | Users can share only a selected part of the screen for help explaining an error or diagnosing a crash. | | |
| AI-05 | Users can inspect each agent's sandbox limits. Agents cannot access raw credentials or exceed the user's desktop permissions. | | |
| AI-06 | Users can configure which app and browser actions require approval. Administrator restrictions take precedence. | | |
| AI-07 | Users can review background work, resume a task and inspect what an agent accessed, changed and spent. | | |
| AI-08 | Administrators can audit agent actions and set spending limits per user, team or agent. | | |
