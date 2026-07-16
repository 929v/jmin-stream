use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};

const USAGE: &str = r#"jmin - streaming JSON minifier

Usage:
  jmin <input.json> [--out <output.json>]

Arguments:
  <input.json>        Input path, or - for stdin

Options:
  --out, -o <path>    Output path, or - for stdout (default: stdout)
  --help, -h          Show this help

Exit codes:
  0  success
  1  I/O error or unterminated string
  2  usage error
"#;

#[derive(Debug, Default)]
struct Args {
    input: Option<String>,
    output: Option<String>,
    help: bool,
}

fn parse_args() -> Result<Args, String> {
    let mut parsed = Args::default();
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => parsed.help = true,
            "--out" | "-o" => {
                let value = args.next().ok_or_else(|| format!("missing value for {arg}"))?;
                parsed.output = Some(value);
            }
            "-" => parsed.input = Some(arg),
            other if other.starts_with('-') => {
                return Err(format!("unknown option: {other}"));
            }
            other => {
                if parsed.input.is_some() {
                    return Err("expected exactly one input path".to_string());
                }
                parsed.input = Some(other.to_string());
            }
        }
    }

    if !parsed.help && parsed.input.is_none() {
        return Err("missing input path".to_string());
    }

    Ok(parsed)
}

fn open_input(path: &str) -> io::Result<Box<dyn Read>> {
    if path == "-" {
        Ok(Box::new(BufReader::new(io::stdin())))
    } else {
        Ok(Box::new(BufReader::new(File::open(path)?)))
    }
}

fn open_output(path: Option<&str>) -> io::Result<Box<dyn Write>> {
    match path {
        None | Some("-") => Ok(Box::new(BufWriter::new(io::stdout()))),
        Some(path) => Ok(Box::new(BufWriter::new(File::create(path)?))),
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args = match parse_args() {
        Ok(args) => args,
        Err(message) => {
            eprintln!("jmin: {message}");
            eprintln!("Try 'jmin --help' for usage.");
            std::process::exit(2);
        }
    };

    if args.help {
        print!("{USAGE}");
        return Ok(());
    }

    let input_path = args.input.as_deref().unwrap_or("-");
    let mut input = open_input(input_path)?;
    let mut output = open_output(args.output.as_deref())?;
    let written = jmin_core::minify_reader(&mut *input, &mut *output)?;
    eprintln!("jmin: wrote {written} bytes");
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        let message = error.to_string();
        if !message.is_empty() {
            eprintln!("jmin: {message}");
        }
        std::process::exit(1);
    }
}
