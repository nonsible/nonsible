mod executor;
mod transport;
mod ui;
mod utils;

use crate::task::Task;
use colored::Colorize;
use serde::{Deserialize, Serialize};
use serde_yaml::Value;
use std::fs;
use std::net::Ipv4Addr;
use std::path::Path;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    pub ip: Ipv4Addr,
    pub username: String,
    pub name: String,
    pub status: bool,
    pub sudo: bool,
    pub sudo_password: String,
    pub os: utils::OsFamily,
    pub pem: String,
    pub labels: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct ConnectionInput {
    name: String,
    username: String,
    ip: String,
    #[serde(default)]
    sudo: bool,
    #[serde(default, deserialize_with = "deserialize_string_or_default")]
    sudo_password: String,
    #[serde(default, deserialize_with = "deserialize_string_or_default")]
    pem: String,
    #[serde(default)]
    labels: Vec<String>,
}

impl Connection {
    pub fn create_connection() -> Connection {
        ui::create_connection()
    }

    pub fn list_connection(connections: &[Connection]) {
        ui::list_connection(connections);
    }

    pub fn test_connection(connections: &mut Vec<Connection>) {
        for conn in connections {
            match executor::detect_os(conn) {
                Ok(os_family) => {
                    println!("Connection to {} succeeded", conn.name.green());
                    conn.status = true;
                    conn.os = os_family;
                }
                Err(error) => {
                    println!("Error connecting to {}: {}", conn.name.red(), error);
                    conn.status = false;
                    conn.os = utils::OsFamily::Unknown("Connection failed!".to_string());
                }
            }
        }
    }

    pub fn install_package_no_tty(
        connections: &mut Vec<Connection>,
        tasks: &mut Vec<Task>,
        args: &[String],
    ) {
        let policy = execution_policy(args);

        execute_tasks_with_policy(connections, tasks, policy, |conn, task| {
            match executor::execute_task(conn, task) {
                Ok(output) => {
                    ui::print_task_result(task.name.as_str(), conn, &output, policy.debug_output)
                }
                Err(error) => println!(
                    "{} failed on {}: {}",
                    task.name.red(),
                    conn.name.red(),
                    error
                ),
            }
        });
    }

    pub fn install_package(connections: &mut Vec<Connection>) {
        let package = ui::prompt_for_package_name();
        run_package_action_for_connections(
            connections,
            utils::PackageAction::Install,
            package.trim(),
            "Installation",
        );
    }

    pub fn uninstall_package(connections: &mut Vec<Connection>) {
        let package = ui::prompt_for_package_name();
        run_package_action_for_connections(
            connections,
            utils::PackageAction::Uninstall,
            package.trim(),
            "Uninstallation",
        );
    }

    pub fn load_targets_from_file(host_file: &str) -> Result<Vec<Connection>, String> {
        let yaml_string = fs::read_to_string(host_file)
            .map_err(|error| format!("Couldn't read hosts file {host_file}: {error}"))?;

        let base_dir = Path::new(host_file)
            .parent()
            .unwrap_or_else(|| Path::new("."));
        Self::parse_targets_yaml(&yaml_string, base_dir)
    }

    fn parse_targets_yaml(yaml_string: &str, base_dir: &Path) -> Result<Vec<Connection>, String> {
        let entries: Vec<Value> = serde_yaml::from_str(yaml_string)
            .map_err(|error| format!("Couldn't deserialize the YAML file: {error}"))?;

        let mut connections = Vec::new();
        let mut skipped = 0usize;

        for (index, entry) in entries.into_iter().enumerate() {
            let input: ConnectionInput = match serde_yaml::from_value(entry) {
                Ok(input) => input,
                Err(error) => {
                    eprintln!("Skipping invalid target entry #{}: {}", index + 1, error);
                    skipped += 1;
                    continue;
                }
            };

            let connection: Result<Connection, String> = (|| {
                let ip = input.ip.trim().parse().map_err(|error| {
                    format!("Invalid IP '{}' for '{}': {error}", input.ip, input.name)
                })?;

                let pem = transport::validate_pem_path(base_dir, &input.pem)?;

                Ok(Connection {
                    name: input.name,
                    username: input.username,
                    ip,
                    sudo: input.sudo,
                    status: false,
                    os: utils::OsFamily::Unknown("Unknown".to_string()),
                    sudo_password: input.sudo_password,
                    pem,
                    labels: input.labels,
                })
            })();

            match connection {
                Ok(connection) => connections.push(connection),
                Err(error) => {
                    eprintln!("Skipping target entry #{}: {}", index + 1, error);
                    skipped += 1;
                }
            }
        }

        if connections.is_empty() && skipped > 0 {
            Err("No valid targets found in YAML file".to_string())
        } else {
            Ok(connections)
        }
    }

    fn should_run_task(&self, task: &Task) -> bool {
        task.label_filters.iter().all(|filter_group| {
            filter_group.is_empty()
                || self
                    .labels
                    .iter()
                    .any(|label| filter_group.iter().any(|task_label| task_label == label))
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ExecutionPolicy {
    stop_on_failure: bool,
    skip_failed_connections: bool,
    debug_output: bool,
}

fn deserialize_string_or_default<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(Option::<String>::deserialize(deserializer)?.unwrap_or_default())
}

fn execution_policy(args: &[String]) -> ExecutionPolicy {
    let force = args.iter().any(|arg| arg == "--force");
    let continue_on_error = args.iter().any(|arg| arg == "--continueonerror");
    let debug_output = args.iter().any(|arg| arg == "--debug-output");

    ExecutionPolicy {
        stop_on_failure: !force && !continue_on_error,
        skip_failed_connections: !continue_on_error,
        debug_output,
    }
}

fn execute_tasks_with_policy<F>(
    connections: &mut [Connection],
    tasks: &[Task],
    policy: ExecutionPolicy,
    mut execute: F,
) where
    F: FnMut(&Connection, &Task),
{
    for conn in connections {
        if !conn.status && policy.stop_on_failure {
            ui::print_connection_failure_hint("--force");
            return;
        }

        if !conn.status && policy.skip_failed_connections {
            ui::print_connection_skip_hint();
            continue;
        }

        for task in tasks {
            if conn.should_run_task(task) {
                execute(conn, task);
            }
        }
    }
}

fn run_package_action_for_connections(
    connections: &mut [Connection],
    action: utils::PackageAction,
    package: &str,
    action_name: &str,
) {
    for conn in connections {
        match executor::run_package_action(conn, action, package) {
            Ok(output) => ui::print_simple_result(action_name, conn, &output),
            Err(error) => println!("{action_name} failed on {}: {}", conn.name.red(), error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{execute_tasks_with_policy, execution_policy, Connection};
    use crate::connection::utils::OsFamily;
    use crate::task::{Task, TaskType};
    use std::fs;
    use std::path::Path;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn sample_connection(name: &str, status: bool) -> Connection {
        Connection {
            ip: "127.0.0.1".parse().unwrap(),
            username: "ubuntu".to_string(),
            name: name.to_string(),
            status,
            sudo: false,
            sudo_password: String::new(),
            os: OsFamily::Debian,
            pem: String::new(),
            labels: Vec::new(),
        }
    }

    fn sample_task(name: &str) -> Task {
        Task {
            name: name.to_string(),
            task: TaskType::UpdateAll,
            command: String::new(),
            package: String::new(),
            src_file: String::new(),
            dst_file: String::new(),
            matchlabels: Vec::new(),
            include: None,
            label_filters: Vec::new(),
        }
    }

    #[test]
    fn parse_targets_yaml_uses_defaults() {
        let yaml = r#"
- name: web-1
  username: ubuntu
  ip: 127.0.0.1
"#;

        let connections =
            Connection::parse_targets_yaml(yaml, Path::new(".")).expect("targets should parse");

        assert_eq!(connections.len(), 1);
        assert!(!connections[0].sudo);
        assert_eq!(connections[0].labels, Vec::<String>::new());
        assert_eq!(connections[0].os, OsFamily::Unknown("Unknown".to_string()));
    }

    #[test]
    fn parse_targets_yaml_rejects_invalid_ip() {
        let yaml = r#"
- name: web-1
  username: ubuntu
  ip: not-an-ip
"#;

        let error = Connection::parse_targets_yaml(yaml, Path::new(".")).unwrap_err();
        assert!(error.contains("No valid targets found"));
    }

    #[test]
    fn parse_targets_yaml_rejects_missing_pem() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base_dir = std::env::temp_dir().join(format!("nonsible-targets-{unique}"));
        fs::create_dir_all(&base_dir).unwrap();
        let yaml = r#"
- name: web-1
  username: ubuntu
  ip: 127.0.0.1
  pem: ./missing.pem
"#;

        let error = Connection::parse_targets_yaml(yaml, &base_dir).unwrap_err();
        assert!(error.contains("No valid targets found"));

        let _ = fs::remove_dir_all(base_dir);
    }

    #[test]
    fn parse_targets_yaml_resolves_relative_pem_paths() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base_dir = std::env::temp_dir().join(format!("nonsible-targets-pem-{unique}"));
        fs::create_dir_all(&base_dir).unwrap();
        let pem_path = base_dir.join("test.pem");
        fs::write(&pem_path, "pem").unwrap();

        let yaml = r#"
- name: web-1
  username: ubuntu
  ip: 127.0.0.1
  pem: ./test.pem
"#;

        let connections =
            Connection::parse_targets_yaml(yaml, &base_dir).expect("targets should parse");
        let expected = pem_path.canonicalize().expect("PEM path should resolve");
        assert_eq!(Path::new(&connections[0].pem), expected);

        let _ = fs::remove_dir_all(base_dir);
    }

    #[test]
    fn parse_targets_yaml_keeps_valid_entries_when_one_is_invalid() {
        let yaml = r#"
- name: invalid
  username: ubuntu
  ip: invalid-ip
- name: valid
  username: ubuntu
  ip: 127.0.0.1
"#;

        let connections = Connection::parse_targets_yaml(yaml, Path::new("."))
            .expect("valid targets should remain");
        assert_eq!(connections.len(), 1);
        assert_eq!(connections[0].name, "valid");
    }

    #[test]
    fn should_run_task_without_match_labels() {
        let connection = Connection {
            ip: "127.0.0.1".parse().unwrap(),
            username: "ubuntu".to_string(),
            name: "web-1".to_string(),
            status: true,
            sudo: false,
            sudo_password: String::new(),
            os: OsFamily::Debian,
            pem: String::new(),
            labels: Vec::new(),
        };

        let task = Task {
            name: "update".to_string(),
            task: TaskType::UpdateAll,
            command: String::new(),
            package: String::new(),
            src_file: String::new(),
            dst_file: String::new(),
            matchlabels: Vec::new(),
            include: None,
            label_filters: Vec::new(),
        };

        assert!(connection.should_run_task(&task));
    }

    #[test]
    fn should_run_task_with_matching_labels() {
        let connection = Connection {
            ip: "127.0.0.1".parse().unwrap(),
            username: "ubuntu".to_string(),
            name: "web-1".to_string(),
            status: true,
            sudo: false,
            sudo_password: String::new(),
            os: OsFamily::Debian,
            pem: String::new(),
            labels: vec!["prod".to_string()],
        };

        let task = Task {
            name: "update".to_string(),
            task: TaskType::UpdateAll,
            command: String::new(),
            package: String::new(),
            src_file: String::new(),
            dst_file: String::new(),
            matchlabels: vec!["prod".to_string()],
            include: None,
            label_filters: vec![vec!["prod".to_string()]],
        };

        assert!(connection.should_run_task(&task));
    }

    #[test]
    fn continue_on_error_overrides_stop_on_failure() {
        let args = vec!["nonsible".to_string(), "--continueonerror".to_string()];
        let policy = execution_policy(&args);

        assert!(!policy.stop_on_failure);
        assert!(!policy.skip_failed_connections);
    }

    #[test]
    fn debug_output_requires_explicit_flag() {
        let args = vec!["nonsible".to_string(), "--no-color".to_string()];
        let policy = execution_policy(&args);

        assert!(!policy.debug_output);
    }

    #[test]
    fn install_policy_stops_on_first_failed_connection_by_default() {
        let mut connections = vec![
            sample_connection("failed", false),
            sample_connection("healthy", true),
        ];
        let tasks = vec![sample_task("update")];
        let policy = execution_policy(&["nonsible".to_string()]);
        let mut executed = Vec::new();

        execute_tasks_with_policy(&mut connections, &tasks, policy, |conn, task| {
            executed.push((conn.name.clone(), task.name.clone()));
        });

        assert!(executed.is_empty());
    }

    #[test]
    fn install_policy_skips_failed_connections_with_force() {
        let mut connections = vec![
            sample_connection("failed", false),
            sample_connection("healthy", true),
        ];
        let tasks = vec![sample_task("update")];
        let policy = execution_policy(&["nonsible".to_string(), "--force".to_string()]);
        let mut executed = Vec::new();

        execute_tasks_with_policy(&mut connections, &tasks, policy, |conn, task| {
            executed.push((conn.name.clone(), task.name.clone()));
        });

        assert_eq!(
            executed,
            vec![("healthy".to_string(), "update".to_string())]
        );
    }

    #[test]
    fn install_policy_runs_tasks_on_failed_connections_with_continue_on_error() {
        let mut connections = vec![
            sample_connection("failed", false),
            sample_connection("healthy", true),
        ];
        let tasks = vec![sample_task("update")];
        let policy = execution_policy(&["nonsible".to_string(), "--continueonerror".to_string()]);
        let mut executed = Vec::new();

        execute_tasks_with_policy(&mut connections, &tasks, policy, |conn, task| {
            executed.push((conn.name.clone(), task.name.clone()));
        });

        assert_eq!(
            executed,
            vec![
                ("failed".to_string(), "update".to_string()),
                ("healthy".to_string(), "update".to_string()),
            ]
        );
    }
}
