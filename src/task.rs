mod loader;
mod ui;

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize};

pub use loader::TaskLoadError;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub name: String,
    pub task: TaskType,
    pub command: String,
    pub package: String,
    pub src_file: String,
    pub dst_file: String,
    pub matchlabels: Vec<String>,
    pub include: Option<String>,
    #[serde(skip)]
    pub label_filters: Vec<Vec<String>>,
}

#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub enum TaskType {
    Run,
    Install,
    Uninstall,
    UpdateAll,
    UpgradeAll,
    CopyToRemote,
    Include,
}

#[derive(Debug, Deserialize)]
pub(super) struct TaskInput {
    pub(super) name: String,
    #[serde(deserialize_with = "deserialize_task_type")]
    pub(super) task: TaskType,
    #[serde(default, deserialize_with = "deserialize_string_or_default")]
    pub(super) command: String,
    #[serde(default, deserialize_with = "deserialize_string_or_default")]
    pub(super) package: String,
    #[serde(
        rename = "srcFile",
        default,
        deserialize_with = "deserialize_string_or_default"
    )]
    pub(super) src_file: String,
    #[serde(
        rename = "dstFile",
        default,
        deserialize_with = "deserialize_string_or_default"
    )]
    pub(super) dst_file: String,
    #[serde(rename = "matchLabels", default)]
    pub(super) matchlabels: Vec<String>,
    #[serde(default)]
    pub(super) include: Option<String>,
}

impl<'de> Deserialize<'de> for TaskType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserialize_task_type(deserializer)
    }
}

fn deserialize_task_type<'de, D>(deserializer: D) -> Result<TaskType, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = String::deserialize(deserializer)?;
    match raw.as_str() {
        "Run" => Ok(TaskType::Run),
        "Install" => Ok(TaskType::Install),
        "Uninstall" => Ok(TaskType::Uninstall),
        "UpdateAll" => Ok(TaskType::UpdateAll),
        "UpgradeAll" => Ok(TaskType::UpgradeAll),
        "CopyToRemote" => Ok(TaskType::CopyToRemote),
        "Include" => Ok(TaskType::Include),
        other => Err(de::Error::custom(format!("Unsupported task type: {other}"))),
    }
}

fn deserialize_string_or_default<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(Option::<String>::deserialize(deserializer)?.unwrap_or_default())
}

impl std::fmt::Display for TaskType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskType::Run => write!(f, "Run"),
            TaskType::Install => write!(f, "Install"),
            TaskType::Uninstall => write!(f, "Uninstall"),
            TaskType::UpdateAll => write!(f, "UpdateAll"),
            TaskType::UpgradeAll => write!(f, "UpgradeAll"),
            TaskType::CopyToRemote => write!(f, "CopyToRemote"),
            TaskType::Include => write!(f, "Include"),
        }
    }
}

impl Task {
    pub fn list_task(tasks: &[Task]) {
        ui::list_task(tasks);
    }

    pub fn load_tasks_from_file(task_yaml: &str) -> Result<Vec<Task>, TaskLoadError> {
        loader::load_tasks_from_file(task_yaml)
    }

    #[cfg(test)]
    fn parse_tasks_yaml(
        yaml_string: &str,
        base_dir: &std::path::Path,
    ) -> Result<Vec<Task>, TaskLoadError> {
        loader::parse_tasks_yaml(yaml_string, base_dir)
    }
}

#[cfg(test)]
mod tests {
    use super::{Task, TaskLoadError, TaskType};
    use std::fs;
    #[cfg(unix)]
    use std::os::unix::fs::symlink;
    use std::path::Path;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn parse_tasks_yaml_supports_defaults() {
        let yaml = r#"
- name: Update server
  task: UpdateAll
"#;

        let tasks = Task::parse_tasks_yaml(yaml, Path::new(".")).expect("tasks should parse");

        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].task, TaskType::UpdateAll);
        assert!(tasks[0].command.is_empty());
        assert!(tasks[0].matchlabels.is_empty());
        assert!(tasks[0].label_filters.is_empty());
    }

    #[test]
    fn parse_tasks_yaml_accepts_null_optional_strings() {
        let yaml = r#"
- name: Update server
  task: UpdateAll
  package:
  command:
"#;

        let tasks = Task::parse_tasks_yaml(yaml, Path::new(".")).expect("tasks should parse");
        assert_eq!(tasks.len(), 1);
        assert!(tasks[0].package.is_empty());
        assert!(tasks[0].command.is_empty());
    }

    #[test]
    fn parse_tasks_yaml_rejects_unknown_task_type() {
        let yaml = r#"
- name: mystery
  task: CopyFromRemote
"#;

        let error = Task::parse_tasks_yaml(yaml, Path::new(".")).unwrap_err();
        assert!(matches!(error, TaskLoadError::NoValidTasks));
    }

    #[test]
    fn parse_tasks_yaml_expands_include_without_keeping_include_task() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base_dir = std::env::temp_dir().join(format!("nonsible-task-test-{unique}"));
        fs::create_dir_all(&base_dir).unwrap();

        let included = base_dir.join("included.yml");
        fs::write(
            &included,
            "- name: Install tree\n  task: Install\n  package: tree\n",
        )
        .unwrap();

        let yaml = "- name: Include tasks\n  task: Include\n  include: included.yml\n";
        let tasks = Task::parse_tasks_yaml(yaml, &base_dir).expect("tasks should parse");

        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].name, "Install tree");
        assert_eq!(tasks[0].task, TaskType::Install);
        assert!(tasks[0].label_filters.is_empty());

        let _ = fs::remove_dir_all(base_dir);
    }

    #[test]
    fn load_tasks_from_file_propagates_include_matchlabels() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base_dir = std::env::temp_dir().join(format!("nonsible-task-labels-{unique}"));
        fs::create_dir_all(&base_dir).unwrap();

        let included = base_dir.join("included.yml");
        fs::write(
            &included,
            "- name: Install tree\n  task: Install\n  package: tree\n",
        )
        .unwrap();

        let root = base_dir.join("root.yml");
        fs::write(
            &root,
            "- name: Include tasks\n  task: Include\n  include: included.yml\n  matchLabels:\n    - prod\n",
        )
        .unwrap();

        let tasks = Task::load_tasks_from_file(root.to_str().unwrap()).expect("tasks should parse");
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].label_filters, vec![vec!["prod".to_string()]]);

        let _ = fs::remove_dir_all(base_dir);
    }

    #[test]
    fn load_tasks_from_file_detects_include_cycles() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base_dir = std::env::temp_dir().join(format!("nonsible-task-cycle-{unique}"));
        fs::create_dir_all(&base_dir).unwrap();

        let first = base_dir.join("first.yml");
        let second = base_dir.join("second.yml");
        fs::write(
            &first,
            "- name: include second\n  task: Include\n  include: second.yml\n",
        )
        .unwrap();
        fs::write(
            &second,
            "- name: include first\n  task: Include\n  include: first.yml\n",
        )
        .unwrap();

        let error = Task::load_tasks_from_file(first.to_str().unwrap()).unwrap_err();
        assert!(matches!(error, TaskLoadError::IncludeCycle(_)));

        let _ = fs::remove_dir_all(base_dir);
    }

    #[cfg(unix)]
    #[test]
    fn load_tasks_from_file_resolves_includes_relative_to_symlink_path() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base_dir = std::env::temp_dir().join(format!("nonsible-task-symlink-{unique}"));
        let real_dir = base_dir.join("real");
        let alias_dir = base_dir.join("alias");
        fs::create_dir_all(&real_dir).unwrap();
        fs::create_dir_all(&alias_dir).unwrap();

        let real_root = real_dir.join("root.yml");
        let alias_root = alias_dir.join("root.yml");
        let alias_include = alias_dir.join("included.yml");

        fs::write(
            &real_root,
            "- name: Include tasks\n  task: Include\n  include: included.yml\n",
        )
        .unwrap();
        fs::write(
            &alias_include,
            "- name: Install tree\n  task: Install\n  package: tree\n",
        )
        .unwrap();
        symlink(&real_root, &alias_root).unwrap();

        let tasks =
            Task::load_tasks_from_file(alias_root.to_str().unwrap()).expect("tasks should parse");

        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].name, "Install tree");

        let _ = fs::remove_dir_all(base_dir);
    }

    #[test]
    fn parse_tasks_yaml_keeps_valid_entries_when_one_is_invalid() {
        let yaml = r#"
- name: invalid
  task: CopyFromRemote
- name: valid
  task: UpdateAll
"#;

        let tasks =
            Task::parse_tasks_yaml(yaml, Path::new(".")).expect("valid tasks should remain");
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].name, "valid");
    }

    #[test]
    fn parse_tasks_yaml_skips_broken_include_and_keeps_regular_tasks() {
        let yaml = r#"
- name: broken include
  task: Include
  include: ./missing.yml
- name: valid
  task: UpdateAll
"#;

        let tasks =
            Task::parse_tasks_yaml(yaml, Path::new(".")).expect("valid tasks should remain");
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].name, "valid");
    }

    #[test]
    fn parse_tasks_yaml_skips_include_without_include_file() {
        let yaml = r#"
- name: broken include
  task: Include
- name: valid
  task: UpdateAll
"#;

        let tasks =
            Task::parse_tasks_yaml(yaml, Path::new(".")).expect("valid tasks should remain");
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].name, "valid");
    }
}
