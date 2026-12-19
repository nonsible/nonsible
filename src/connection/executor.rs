use super::transport;
use super::utils::{OsFamily, PackageAction};
use super::Connection;
use crate::task::{Task, TaskType};
use std::process::Output;

pub fn detect_os(connection: &Connection) -> Result<OsFamily, String> {
    let output = transport::run_ssh_command(connection, "cat /etc/os-release", None)?;

    if !output.status.success() {
        let summary = transport::summarize_process_output(&output);
        return Err(if summary.is_empty() {
            "Unable to read /etc/os-release".to_string()
        } else {
            summary
        });
    }

    Ok(OsFamily::from_os_release(&String::from_utf8_lossy(
        &output.stdout,
    )))
}

pub fn execute_task(connection: &Connection, task: &Task) -> Result<Output, String> {
    match task.task {
        TaskType::Run => transport::run_remote_shell_command(connection, &task.command),
        TaskType::Install => run_package_action(connection, PackageAction::Install, &task.package),
        TaskType::Uninstall => {
            run_package_action(connection, PackageAction::Uninstall, &task.package)
        }
        TaskType::UpdateAll => run_system_action(connection, PackageAction::UpdateAll),
        TaskType::UpgradeAll => run_system_action(connection, PackageAction::UpgradeAll),
        TaskType::CopyToRemote => {
            transport::copy_to_remote(connection, &task.src_file, &task.dst_file)
        }
        TaskType::Include => {
            Err("Include tasks should be expanded during YAML parsing".to_string())
        }
    }
}

pub fn run_package_action(
    connection: &Connection,
    action: PackageAction,
    package: &str,
) -> Result<Output, String> {
    let command = build_package_command(connection, action, package)?;
    transport::run_remote_shell_command(connection, &command)
}

fn run_system_action(connection: &Connection, action: PackageAction) -> Result<Output, String> {
    let command = build_system_command(connection, action)?;
    transport::run_remote_shell_command(connection, &command)
}

fn build_package_command(
    connection: &Connection,
    action: PackageAction,
    package: &str,
) -> Result<String, String> {
    let package = package.trim();
    if package.is_empty() {
        return Err("Package name is required for this task".to_string());
    }

    let package_command = connection.os.command_for(action).ok_or_else(|| {
        format!(
            "Unsupported OS family for package actions: {}",
            connection.os
        )
    })?;

    Ok(format!(
        "{} {}",
        package_command,
        super::utils::shell_quote_words(package)
    ))
}

fn build_system_command(connection: &Connection, action: PackageAction) -> Result<String, String> {
    connection
        .os
        .command_for(action)
        .map(str::to_string)
        .ok_or_else(|| {
            format!(
                "Unsupported OS family for system actions: {}",
                connection.os
            )
        })
}
