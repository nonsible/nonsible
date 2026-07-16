use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static TEMP_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

fn binary() -> Command {
    Command::new(env!("CARGO_BIN_EXE_nonsible"))
}

fn temp_dir(prefix: &str) -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("time should move forward")
        .as_nanos();
    let counter = TEMP_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "nonsible-{prefix}-{}-{unique}-{counter}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("temp dir should be created");
    dir
}

fn write_hosts_file(dir: &Path) -> PathBuf {
    let path = dir.join("hosts.yaml");
    fs::write(
        &path,
        "- name: web-1\n  username: ubuntu\n  ip: 127.0.0.1\n",
    )
    .expect("hosts file should be written");
    path
}

#[test]
fn help_flag_prints_help_and_succeeds() {
    let output = binary()
        .arg("--help")
        .output()
        .expect("help command should run");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("NONSIBLE HELP"));
}

#[test]
fn interactive_mode_aborts_on_eof_instead_of_looping() {
    let output = binary()
        .stdin(Stdio::null())
        .output()
        .expect("interactive command should run");

    assert!(!output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Reached end of input while reading prompt"));
}

#[test]
fn no_color_flag_is_not_treated_as_hosts_path() {
    let output = binary()
        .arg("--no-color")
        .stdin(Stdio::null())
        .output()
        .expect("command should run");

    assert!(!output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Reached end of input while reading prompt"));
    assert!(!stderr.contains("Couldn't read hosts file --no-color"));
}

#[test]
fn pipeline_flags_do_not_replace_task_path() {
    let dir = temp_dir("cli-pipeline");
    let hosts = write_hosts_file(&dir);
    let missing_tasks = dir.join("missing-tasks.yaml");

    let output = binary()
        .arg(hosts)
        .arg("--force")
        .arg(&missing_tasks)
        .output()
        .expect("pipeline command should run");

    assert!(!output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);
    let missing_tasks_text = missing_tasks.to_string_lossy();
    assert!(stderr.contains(missing_tasks_text.as_ref()));
    assert!(!stderr.contains("Couldn't read hosts file --force"));

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn double_dash_prevents_help_flag_from_triggering_help_mode() {
    let output = binary()
        .arg("--")
        .arg("--help")
        .stdin(Stdio::null())
        .output()
        .expect("command should run");

    assert!(!output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stdout.contains("NONSIBLE HELP"));
    assert!(stderr.contains("Couldn't read hosts file --help"));
}
