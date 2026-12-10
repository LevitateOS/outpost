use std::{env, os::unix::process::CommandExt, process::Command};

const PTYXIS_SCOPE_OPTIONS: [&str; 5] = ["--user", "--scope", "--collect", "--quiet", "--same-dir"];

fn main() {
    let arguments = env::args().skip(1).collect::<Vec<_>>();
    if arguments == ["--version"] {
        println!("systemd 256 (Outpost Workspace compatibility adapter)");
        return;
    }
    let Some(command_index) = scoped_command_index(&arguments) else {
        eprintln!("Outpost refused an unsupported systemd-run invocation");
        std::process::exit(2);
    };
    let mut command = Command::new(&arguments[command_index]);
    command.args(&arguments[command_index + 1..]);
    if let Some(path) = env::var_os("OUTPOST_PTYXIS_ORIGINAL_PATH") {
        command.env("PATH", path);
    }
    command.env_remove("OUTPOST_PTYXIS_ORIGINAL_PATH");
    let error = command.exec();
    eprintln!("Outpost could not start the terminal process: {error}");
    std::process::exit(126);
}

fn scoped_command_index(arguments: &[String]) -> Option<usize> {
    if arguments.len() < 7
        || !arguments
            .iter()
            .take(5)
            .map(String::as_str)
            .eq(PTYXIS_SCOPE_OPTIONS)
    {
        return None;
    }
    let unit = arguments.get(5)?;
    if !valid_ptyxis_unit(unit) {
        return None;
    }
    Some(6)
}

fn valid_ptyxis_unit(argument: &str) -> bool {
    let Some(uuid) = argument
        .strip_prefix("--unit=ptyxis-spawn-")
        .and_then(|value| value.strip_suffix(".scope"))
    else {
        return false;
    };
    uuid.len() == 36
        && uuid.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase()
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arguments(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn accepts_only_the_ptyxis_scope_shape() {
        let accepted = arguments(&[
            "--user",
            "--scope",
            "--collect",
            "--quiet",
            "--same-dir",
            "--unit=ptyxis-spawn-123e4567-e89b-12d3-a456-426614174000.scope",
            "/bin/sh",
            "-l",
        ]);
        assert_eq!(scoped_command_index(&accepted), Some(6));

        let altered = arguments(&[
            "--user",
            "--scope",
            "--collect",
            "--quiet",
            "--property=Delegate=yes",
            "/bin/sh",
        ]);
        assert_eq!(scoped_command_index(&altered), None);
        assert_eq!(
            scoped_command_index(&arguments(&["--system", "/bin/sh"])),
            None
        );
        assert_eq!(
            scoped_command_index(&arguments(&[
                "--user",
                "--scope",
                "--collect",
                "--quiet",
                "--same-dir",
                "--unit=other.scope",
                "/bin/sh",
            ])),
            None
        );
    }
}
