use colored::control;

mod flows;

pub fn run(args: Vec<String>) {
    let parsed_args = ParsedArgs::new(args);

    if parsed_args.has_flag("--no-color") {
        control::set_override(false);
    }

    match parse_cli_mode(&parsed_args) {
        CliMode::Help => help_argument(),
        CliMode::Pipeline => flows::run_pipeline(&parsed_args),
        CliMode::SemiInteractive => flows::run_semi_interactive(&parsed_args),
        CliMode::Interactive => flows::run_interactive(&parsed_args),
    }
}

pub(super) struct ParsedArgs {
    pub(super) flags: Vec<String>,
    pub(super) positional: Vec<String>,
}

impl ParsedArgs {
    fn new(raw: Vec<String>) -> Self {
        let mut flags = Vec::new();
        let mut positional = Vec::new();
        let mut treat_as_positional = false;

        for arg in raw.iter().skip(1) {
            if treat_as_positional {
                positional.push(arg.clone());
                continue;
            }

            if arg == "--" {
                treat_as_positional = true;
                continue;
            }

            if is_known_flag(arg) {
                flags.push(arg.clone());
                continue;
            }

            positional.push(arg.clone());
        }

        Self {
            flags,
            positional,
        }
    }

    pub(super) fn has_flag(&self, flag: &str) -> bool {
        self.flags.iter().any(|value| value == flag)
    }
}

fn is_known_flag(arg: &str) -> bool {
    matches!(
        arg,
        "-h" | "--help" | "--no-color" | "--force" | "--continueonerror" | "--debug-output"
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CliMode {
    Help,
    Pipeline,
    SemiInteractive,
    Interactive,
}

fn parse_cli_mode(args: &ParsedArgs) -> CliMode {
    if args.has_flag("-h") || args.has_flag("--help") {
        CliMode::Help
    } else if args.positional.len() >= 2 {
        CliMode::Pipeline
    } else if args.positional.len() == 1 {
        CliMode::SemiInteractive
    } else {
        CliMode::Interactive
    }
}

fn help_argument() {
    println!("- - - -  NONSIBLE HELP - - - -");
    println!("There are 3 ways to use Nonsible: ");
    println!(" ");
    println!("With no arguments:");
    println!("This will open a menu, where you can add manually the targets, and install or remove packages");
    println!(" ");
    println!("With one argument:");
    println!("The argument will be a YAML file, that will have all the necesary data in arrays. In this repo exists one file called 'example-hosts.yaml' that is a good example.");
    println!("The connections will be scanned directly, and you will see a menu to install and remove packages");
    println!("E.g: nonsible example-hosts.yaml");
    println!(" ");
    println!("With two arguments or more:");
    println!("Ideal to run on a pipeline (Github Actions, Azure DevOps, etc...)");
    println!("The first argument will be the target YAML file, and the second argument is the list of jobs that they have to do \n");
    println!("E.g: nonsible example-hosts.yaml workflow \n");
    println!("Some additional arguments:");
    println!("--force: Runs Nonsible even if a connection is failed. The failed connection's tasks wont be executed.");
    println!("--continueonerror: Runs Nonsible even if a connection is failed, and executes every task on failed connections too.");
    println!("--no-color: Disable ANSI colors in the output.");
    println!("--debug-output: Print stderr/stdout summaries when remote commands fail.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_cli_mode_help() {
        let args = ParsedArgs::new(vec!["nonsible".to_string(), "--help".to_string()]);
        assert!(matches!(parse_cli_mode(&args), CliMode::Help));
    }

    #[test]
    fn parse_cli_mode_short_help() {
        let args = ParsedArgs::new(vec!["nonsible".to_string(), "-h".to_string()]);
        assert!(matches!(parse_cli_mode(&args), CliMode::Help));
    }

    #[test]
    fn parse_cli_mode_pipeline() {
        let args = ParsedArgs::new(vec![
            "nonsible".to_string(),
            "hosts.yaml".to_string(),
            "tasks.yaml".to_string(),
        ]);
        assert!(matches!(parse_cli_mode(&args), CliMode::Pipeline));
    }

    #[test]
    fn parse_cli_mode_semi_interactive() {
        let args = ParsedArgs::new(vec!["nonsible".to_string(), "hosts.yaml".to_string()]);
        assert!(matches!(parse_cli_mode(&args), CliMode::SemiInteractive));
    }

    #[test]
    fn parse_cli_mode_interactive() {
        let args = ParsedArgs::new(vec!["nonsible".to_string()]);
        assert!(matches!(parse_cli_mode(&args), CliMode::Interactive));
    }

    #[test]
    fn parse_cli_mode_help_overrides_positional() {
        let args = ParsedArgs::new(vec![
            "nonsible".to_string(),
            "hosts.yaml".to_string(),
            "--help".to_string(),
        ]);
        assert!(matches!(parse_cli_mode(&args), CliMode::Help));
    }

    #[test]
    fn parse_cli_mode_ignores_flags_when_counting_positionals() {
        let args = ParsedArgs::new(vec![
            "nonsible".to_string(),
            "--no-color".to_string(),
            "hosts.yaml".to_string(),
        ]);
        assert!(matches!(parse_cli_mode(&args), CliMode::SemiInteractive));
    }

    #[test]
    fn parse_cli_mode_keeps_pipeline_with_flags_mixed_in() {
        let args = ParsedArgs::new(vec![
            "nonsible".to_string(),
            "hosts.yaml".to_string(),
            "--force".to_string(),
            "tasks.yaml".to_string(),
        ]);
        assert!(matches!(parse_cli_mode(&args), CliMode::Pipeline));
    }

    #[test]
    fn parsed_args_keeps_unknown_dash_prefixed_values_as_positionals() {
        let args = ParsedArgs::new(vec![
            "nonsible".to_string(),
            "-hosts.yaml".to_string(),
            "tasks.yaml".to_string(),
        ]);

        assert_eq!(args.positional, vec!["-hosts.yaml", "tasks.yaml"]);
    }

    #[test]
    fn parsed_args_supports_double_dash_to_end_flag_parsing() {
        let args = ParsedArgs::new(vec![
            "nonsible".to_string(),
            "--".to_string(),
            "--hosts.yaml".to_string(),
        ]);

        assert_eq!(args.positional, vec!["--hosts.yaml"]);
    }

    #[test]
    fn parsed_args_ignores_known_flags_after_double_dash() {
        let args = ParsedArgs::new(vec![
            "nonsible".to_string(),
            "--".to_string(),
            "--help".to_string(),
        ]);

        assert!(!args.has_flag("--help"));
        assert_eq!(args.positional, vec!["--help"]);
    }
}
