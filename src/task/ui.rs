use super::Task;
use prettytable::{Cell, Row, Table};

pub(super) fn list_task(tasks: &[Task]) {
    let mut table = Table::new();

    table.add_row(prettytable::row![H4cb -> "TASKS"]);
    table.add_row(
        prettytable::row![cb -> "NAME", cb -> "TASK", cb -> "PACKAGE", cb -> "MATCH LABELS"],
    );

    if tasks.is_empty() {
        table.add_row(Row::new(vec![
            Cell::new("exampleName"),
            Cell::new("Install"),
            Cell::new("tree"),
            Cell::new("prod"),
        ]));
    } else {
        for task in tasks {
            table.add_row(Row::new(vec![
                Cell::new(&task.name),
                Cell::new(&task.task.to_string()),
                Cell::new(&task.package),
                Cell::new(&representing_matchlabels_as_string(&task.matchlabels)),
            ]));
        }
    }

    table.printstd();
}

fn representing_matchlabels_as_string(vector: &[String]) -> String {
    vector.join(", ")
}
