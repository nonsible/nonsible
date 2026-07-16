use super::ParsedArgs;
use crate::connection::Connection;
use crate::task::Task;
use std::io;

pub(super) fn run_pipeline(args: &ParsedArgs) {
    let mut connections = load_connections(&args.positional[0]);
    let mut tasks = load_tasks(&args.positional[1]);

    Connection::test_connection(&mut connections);
    Connection::list_connection(&connections);
    Task::list_task(&tasks);

    Connection::install_package_no_tty(&mut connections, &mut tasks, &args.flags);
}

pub(super) fn run_semi_interactive(args: &ParsedArgs) {
    println!("This reads the args");
    let mut connections = load_connections(&args.positional[0]);

    loop {
        Connection::list_connection(&connections);
        let option = show_menu(&[
            "Test connections",
            "Install package",
            "Uninstall package",
            "Read package YAML",
        ]);

        match option.trim() {
            "1" => Connection::test_connection(&mut connections),
            "2" => Connection::install_package(&mut connections),
            "3" => Connection::uninstall_package(&mut connections),
            "4" => read_yaml_task_flow(&mut connections, args),
            "0" => {
                println!("Exiting...");
                break;
            }
            _ => {}
        }
    }
}

pub(super) fn run_interactive(args: &ParsedArgs) {
    let mut connections = Vec::new();

    loop {
        Connection::list_connection(&connections);
        let option = show_menu(&[
            "Create connection",
            "List connections",
            "Test connections",
            "Install package",
            "Uninstall package",
            "Read package YAML",
        ]);

        match option.trim() {
            "1" => connections.push(Connection::create_connection()),
            "2" => Connection::list_connection(&connections),
            "3" => Connection::test_connection(&mut connections),
            "4" => Connection::install_package(&mut connections),
            "5" => Connection::uninstall_package(&mut connections),
            "6" => read_yaml_task_flow(&mut connections, args),
            "0" => {
                println!("Exiting...");
                break;
            }
            _ => {}
        }
    }
}

fn show_menu(options: &[&str]) -> String {
    println!(" ");
    println!(" - - - - MENU - - - -");
    for (index, option) in options.iter().enumerate() {
        println!("{}. {}", index + 1, option);
    }
    println!("0. Exit");
    println!(" ");
    prompt_line("Option: ")
}

fn read_yaml_task_flow(connections: &mut Vec<Connection>, args: &ParsedArgs) {
    let yaml_task_name = prompt_line("Type the task YAML file name:");
    let mut tasks = load_tasks(&yaml_task_name);
    Connection::test_connection(connections);
    Connection::install_package_no_tty(connections, &mut tasks, &args.flags);
}

fn prompt_line(message: &str) -> String {
    if !message.is_empty() {
        println!("{message}");
    }

    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(0) => abort_prompt("Reached end of input while reading prompt"),
        Ok(_) => input.trim().to_string(),
        Err(error) => abort_prompt(&format!("Failed to read input: {error}")),
    }
}

fn abort_prompt(error: &str) -> ! {
    eprintln!("{error}");
    std::process::exit(1)
}

fn load_connections(path: &str) -> Vec<Connection> {
    match Connection::load_targets_from_file(path) {
        Ok(connections) => connections,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}

fn load_tasks(path: &str) -> Vec<Task> {
    match Task::load_tasks_from_file(path) {
        Ok(tasks) => tasks,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
