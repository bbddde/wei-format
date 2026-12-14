mod format;

use std::env;
use std::process::ExitCode;

use format::{format_wei, parse_wei};

const USAGE: &str = "usage: weifmt <wei>";

fn run<I>(args: I) -> Result<String, String>
where
    I: IntoIterator<Item = String>,
{
    let mut args = args.into_iter();
    let program = args.next().unwrap_or_else(|| "weifmt".to_string());
    let input = match args.next() {
        Some(value) => value,
        None => return Err(format!("{USAGE}\nprogram: {program}")),
    };
    if input == "-h" || input == "--help" {
        return Ok(USAGE.to_string());
    }
    if let Some(extra) = args.next() {
        return Err(format!("unexpected argument: {extra}\n{USAGE}"));
    }
    let wei = parse_wei(&input).map_err(|error| error.message())?;
    Ok(format_wei(wei))
}

fn main() -> ExitCode {
    match run(env::args()) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_cli_argument() {
        let args = vec!["weifmt".to_string(), "1234500000000000000".to_string()];
        assert_eq!(run(args).unwrap(), "1.2345");
    }

    #[test]
    fn help_prints_usage() {
        let args = vec!["weifmt".to_string(), "--help".to_string()];
        assert_eq!(run(args).unwrap(), USAGE);
    }

    #[test]
    fn short_help_prints_usage() {
        let args = vec!["weifmt".to_string(), "-h".to_string()];
        assert_eq!(run(args).unwrap(), USAGE);
    }

    #[test]
    fn missing_argument_is_usage_error() {
        let args = vec!["weifmt".to_string()];
        let error = run(args).unwrap_err();
        assert!(error.starts_with("usage: weifmt <wei>"));
    }

    #[test]
    fn extra_argument_is_rejected() {
        let args = vec![
            "weifmt".to_string(),
            "1".to_string(),
            "2".to_string(),
        ];
        let error = run(args).unwrap_err();
        assert!(error.contains("unexpected argument: 2"));
    }

    #[test]
    fn invalid_input_reports_parse_error() {
        let args = vec!["weifmt".to_string(), "12x".to_string()];
        let error = run(args).unwrap_err();
        assert_eq!(error, "invalid digit: x");
    }
}
