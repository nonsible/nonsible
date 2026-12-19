use super::{transport, utils, Connection};
use colored::Colorize;
use prettytable::{Cell, Row, Table};
use rpassword::read_password;
use std::io;
use std::io::Write;
use std::net::Ipv4Addr;
use std::process::Output;

pub(super) fn create_connection() -> Connection {
    let ip_address = prompt_ipv4("New ip (Eg: 10.148.02.2): ");
    let username = prompt_line("New username: ");
    let name = prompt_line("New name: ");

    let pemfile = if prompt_yes_no("Pem file? y/n: ") {
        prompt_secret("Pem file: ")
    } else {
        String::new()
    };

    let sudo = prompt_yes_no("Sudo? y/n: ");
    let sudo_password = if sudo {
        prompt_secret("Type the root password (leave empty if sudo does not require password): ")
    } else {
        String::new()
    };

    let labels = if prompt_yes_no("Adding labels? y/n: ") {
        println!("Add the labels separating by commas");
        println!("E.g: label1,label2,label3");
        parse_labels(&prompt_line(""))
    } else {
        Vec::new()
    };

    Connection {
        ip: ip_address,
        username,
        name,
        status: false,
        sudo,
        sudo_password,
        os: utils::OsFamily::Unknown("Unknown".to_string()),
        pem: pemfile,
        labels,
    }
}

pub(super) fn list_connection(connections: &[Connection]) {
    let mut table = Table::new();

    table.add_row(prettytable::row![H5cb -> "TARGETS"]);
    table.add_row(prettytable::row![cb -> "NAME", cb -> "CONNECTION", cb -> "SUDO", cb -> "OS", cb -> "LABELS"]);

    if connections.is_empty() {
        table.add_row(Row::new(vec![
            Cell::new("thisIsAnExample"),
            Cell::new("user@1.2.3.4"),
            Cell::new("true"),
            Cell::new("Ubuntu"),
            Cell::new("label1, label2"),
        ]));
    } else {
        for conn in connections {
            table.add_row(Row::new(vec![
                Cell::new(&conn.name),
                Cell::new(&transport::ssh_target(conn)),
                Cell::new(&conn.sudo.to_string()),
                Cell::new(&conn.os.to_string()),
                Cell::new(&utils::representing_labels_as_string(&conn.labels)),
            ]));
        }
    }

    table.printstd();
}

pub(super) fn prompt_for_package_name() -> String {
    prompt_line("Name of the package to install: ")
}

pub(super) fn print_connection_failure_hint(force_flag: &str) {
    println!("\n{}", "  WARNING!!".red());
    println!("A connection failed!");
    println!("You can keep running Nonsible anyways using the argument {force_flag} \n");
}

pub(super) fn print_connection_skip_hint() {
    println!("\n{}", "  WARNING!!".red());
    println!("A connection failed!");
    println!("Nonsible wont do any task on failed connections");
    println!("You can keep running the tasks anyways using the argument --continueonerror \n");
}

pub(super) fn print_task_result(
    task_name: &str,
    connection: &Connection,
    output: &Output,
    debug_output: bool,
) {
    if output.status.success() {
        println!(
            "{} succesfully processed on {}",
            task_name.green(),
            connection.name.green()
        );
        return;
    }

    println!("{} failed on {}", task_name.red(), connection.name.red());
    if debug_output {
        let summary = transport::summarize_process_output(output);
        if !summary.is_empty() {
            println!("  {summary}");
        }
    }
}

pub(super) fn print_simple_result(action: &str, connection: &Connection, output: &Output) {
    if output.status.success() {
        println!("{} succeeded on {}", action, connection.name.green());
    } else {
        println!("{} failed on {}", action, connection.name.red());
    }
}

fn prompt_line(message: &str) -> String {
    match try_prompt_line(message) {
        Ok(input) => input,
        Err(error) => abort_prompt(&error),
    }
}

fn try_prompt_line(message: &str) -> Result<String, String> {
    if !message.is_empty() {
        println!("{message}");
    }

    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(0) => Err("Reached end of input while reading prompt".to_string()),
        Ok(_) => Ok(input.trim().to_string()),
        Err(error) => Err(format!("Failed to read input: {error}")),
    }
}

fn prompt_secret(message: &str) -> String {
    match try_prompt_secret(message) {
        Ok(value) => value,
        Err(error) => abort_prompt(&error),
    }
}

fn try_prompt_secret(message: &str) -> Result<String, String> {
    println!("{message}");

    std::io::stdout()
        .flush()
        .map_err(|error| format!("Failed to flush stdout: {error}"))?;

    read_password().map_err(|error| format!("Failed to read secret input: {error}"))
}

fn abort_prompt(error: &str) -> ! {
    eprintln!("{error}");
    std::process::exit(1)
}

fn prompt_yes_no(message: &str) -> bool {
    prompt_line(message).eq_ignore_ascii_case("y")
}

fn prompt_ipv4(message: &str) -> Ipv4Addr {
    loop {
        let input = prompt_line(message);
        match input.parse() {
            Ok(ip) => return ip,
            Err(_) => println!("Invalid IP address. Please try again."),
        }
    }
}

fn parse_labels(input: &str) -> Vec<String> {
    input
        .split(',')
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::parse_labels;

    #[test]
    fn parse_labels_trims_and_skips_empty_values() {
        assert_eq!(parse_labels(" prod, ,api , db "), vec!["prod", "api", "db"]);
    }

    #[test]
    fn parse_labels_accepts_empty_input() {
        assert!(parse_labels("").is_empty());
    }
}
