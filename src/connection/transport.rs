use super::utils;
use super::Connection;
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn apply_ssh_security_options(command: &mut Command) {
    command.arg("-o").arg("StrictHostKeyChecking=yes");
}

pub fn ssh_target(connection: &Connection) -> String {
    format!("{}@{}", connection.username, connection.ip)
}

pub fn validate_pem_path(base_dir: &Path, pem: &str) -> Result<String, String> {
    let trimmed = pem.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }

    let path = Path::new(trimmed);
    let resolved = if path.is_absolute() {
        path.to_path_buf()
    } else {
        base_dir.join(path)
    };

    if !resolved.exists() {
        return Err(format!("PEM file does not exist: {}", resolved.display()));
    }

    if !resolved.is_file() {
        return Err(format!("PEM path is not a file: {}", resolved.display()));
    }

    let canonical = resolved.canonicalize().map_err(|error| {
        format!(
            "Failed to canonicalize PEM path {}: {error}",
            resolved.display()
        )
    })?;

    Ok(canonical.to_string_lossy().to_string())
}

pub fn run_remote_shell_command(connection: &Connection, command: &str) -> Result<Output, String> {
    let remote_command = utils::wrap_remote_command(command, connection.sudo);
    let stdin_data = if connection.sudo && !connection.sudo_password.is_empty() {
        Some(format!("{}\n", connection.sudo_password))
    } else {
        None
    };

    run_ssh_command(connection, &remote_command, stdin_data.as_deref())
}

pub fn run_ssh_command(
    connection: &Connection,
    remote_command: &str,
    stdin_data: Option<&str>,
) -> Result<Output, String> {
    let mut command = Command::new("ssh");
    apply_ssh_security_options(&mut command);

    if !connection.pem.trim().is_empty() {
        command.arg("-i").arg(connection.pem.trim());
    }

    command
        .arg(ssh_target(connection))
        .arg(remote_command)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    if stdin_data.is_some() {
        command.stdin(Stdio::piped());
    }

    let mut child = command
        .spawn()
        .map_err(|error| format!("Failed to spawn ssh command: {error}"))?;

    if let Some(input) = stdin_data {
        let stdin = child
            .stdin
            .as_mut()
            .ok_or_else(|| "Failed to access ssh stdin".to_string())?;
        use std::io::Write;
        stdin
            .write_all(input.as_bytes())
            .map_err(|error| format!("Failed to write sudo password to ssh stdin: {error}"))?;
    }

    child
        .wait_with_output()
        .map_err(|error| format!("Failed to wait for ssh command: {error}"))
}

pub fn copy_to_remote(
    connection: &Connection,
    src_file: &str,
    dst_file: &str,
) -> Result<Output, String> {
    let src_file = src_file.trim();
    let dst_file = dst_file.trim();

    if src_file.is_empty() || dst_file.is_empty() {
        return Err("CopyToRemote requires srcFile and dstFile".to_string());
    }

    let mut command = Command::new("scp");
    apply_ssh_security_options(&mut command);
    if !connection.pem.trim().is_empty() {
        command.arg("-i").arg(connection.pem.trim());
    }

    command
        .arg("-r")
        .arg(src_file)
        .arg(utils::copy_to_remote_string(
            &connection.username,
            &connection.ip.to_string(),
            dst_file,
        ))
        .output()
        .map_err(|error| format!("Failed to spawn scp command: {error}"))
}

pub fn summarize_process_output(output: &Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !stderr.is_empty() {
        return stderr;
    }

    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::apply_ssh_security_options;
    use std::process::Command;

    #[test]
    fn apply_ssh_security_options_enforces_strict_host_key_checking() {
        let mut command = Command::new("ssh");
        apply_ssh_security_options(&mut command);

        let args: Vec<_> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();

        assert_eq!(args, vec!["-o", "StrictHostKeyChecking=yes"]);
    }
}
