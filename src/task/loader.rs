use super::{Task, TaskInput, TaskType};
use serde_yaml::Value;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub fn load_tasks_from_file(task_yaml: &str) -> Result<Vec<Task>, String> {
    let mut visited = HashSet::new();
    load_tasks_from_file_with_context(task_yaml, &mut visited, Vec::new())
}

pub fn parse_tasks_yaml(yaml_string: &str, base_dir: &Path) -> Result<Vec<Task>, String> {
    parse_tasks_yaml_with_context(yaml_string, base_dir, &mut HashSet::new(), Vec::new())
}

fn load_tasks_from_file_with_context(
    task_yaml: &str,
    visited: &mut HashSet<PathBuf>,
    inherited_label_filters: Vec<Vec<String>>,
) -> Result<Vec<Task>, String> {
    let canonical_path = fs::canonicalize(task_yaml)
        .map_err(|error| format!("Couldn't resolve tasks file {task_yaml}: {error}"))?;

    if !visited.insert(canonical_path.clone()) {
        return Err(format!(
            "Detected an include cycle while reading {}",
            canonical_path.display()
        ));
    }

    let yaml_string = fs::read_to_string(&canonical_path).map_err(|error| {
        format!(
            "Couldn't read tasks file {}: {error}",
            canonical_path.display()
        )
    })?;

    let base_dir = canonical_path.parent().unwrap_or_else(|| Path::new("."));
    let result = parse_tasks_yaml_with_context(
        &yaml_string,
        base_dir,
        visited,
        inherited_label_filters,
    );
    visited.remove(&canonical_path);
    result
}

fn parse_tasks_yaml_with_context(
    yaml_string: &str,
    base_dir: &Path,
    visited: &mut HashSet<PathBuf>,
    inherited_label_filters: Vec<Vec<String>>,
) -> Result<Vec<Task>, String> {
    let entries: Vec<Value> = serde_yaml::from_str(yaml_string)
        .map_err(|error| format!("Couldn't deserialize the YAML file: {error}"))?;

    let mut tasks = Vec::new();
    let mut skipped = 0usize;

    for (index, entry) in entries.into_iter().enumerate() {
        let input: TaskInput = match serde_yaml::from_value(entry) {
            Ok(input) => input,
            Err(error) => {
                eprintln!("Skipping invalid task entry #{}: {}", index + 1, error);
                skipped += 1;
                continue;
            }
        };

        let task = task_from_input(input, &inherited_label_filters);

        if task.task == TaskType::Include && task.include.is_none() {
            eprintln!("Skipping Include task '{}' because it does not define an include file", task.name);
            skipped += 1;
            continue;
        }

        if let Some(include_file) = &task.include {
            let include_path = resolve_include_path(base_dir, include_file);
            match load_tasks_from_file_with_context(
                include_path
                    .to_str()
                    .ok_or_else(|| format!("Invalid include path: {}", include_path.display()))?,
                visited,
                task.label_filters.clone(),
            ) {
                Ok(included_tasks) => tasks.extend(included_tasks),
                Err(error) => {
                    if error.contains("include cycle") {
                        return Err(error);
                    }
                    eprintln!("Skipping include from task '{}' : {}", task.name, error);
                    skipped += 1;
                    if task.task == TaskType::Include {
                        continue;
                    }
                }
            }

            if task.task == TaskType::Include {
                continue;
            }
        }

        tasks.push(task);
    }

    if tasks.is_empty() && skipped > 0 {
        Err("No valid tasks found in YAML file".to_string())
    } else {
        Ok(tasks)
    }
}

fn task_from_input(input: TaskInput, inherited_label_filters: &[Vec<String>]) -> Task {
    let label_filters = extend_label_filters(inherited_label_filters, &input.matchlabels);

    let include = input
        .include
        .and_then(|value| {
            let trimmed = value.trim().to_string();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        });

    Task {
        name: input.name,
        task: input.task,
        command: input.command,
        package: input.package,
        src_file: input.src_file,
        dst_file: input.dst_file,
        matchlabels: input.matchlabels,
        include,
        label_filters,
    }
}

fn resolve_include_path(base_dir: &Path, include_file: &str) -> PathBuf {
    let include_path = Path::new(include_file);
    if include_path.is_absolute() {
        include_path.to_path_buf()
    } else {
        base_dir.join(include_path)
    }
}

fn extend_label_filters(
    inherited_label_filters: &[Vec<String>],
    matchlabels: &[String],
) -> Vec<Vec<String>> {
    let mut filters = inherited_label_filters.to_vec();
    if !matchlabels.is_empty() {
        filters.push(matchlabels.to_vec());
    }
    filters
}
