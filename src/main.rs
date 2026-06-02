use clap::Parser;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;

/// CLI application that removes lines from input file if they match a prefix and exceed a length threshold
#[derive(Parser, Debug)]
#[command(name = "removelonglines")]
#[command(about = "Filter lines from input file based on prefixes and character count", long_about = None)]
struct Args {
    /// Input text file to filter
    #[arg(value_name = "INPUT")]
    input: PathBuf,

    /// Text file containing line prefixes to filter (one prefix per line)
    #[arg(value_name = "PREFIXES")]
    prefixes: PathBuf,

    /// Minimum character threshold (lines longer than this AND matching a prefix are removed)
    #[arg(value_name = "THRESHOLD")]
    threshold: usize,

    /// Output file for filtered lines
    #[arg(value_name = "OUTPUT")]
    output: PathBuf,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Read prefixes from file
    let prefix_file = File::open(&args.prefixes)?;
    let reader = BufReader::new(prefix_file);
    let prefixes: Vec<String> = reader
        .lines()
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter(|p| !p.is_empty()) // Skip empty lines
        .collect();

    // Process input file and write filtered output
    let input_file = File::open(&args.input)?;
    let reader = BufReader::new(input_file);
    let mut output_file = File::create(&args.output)?;

    for line in reader.lines() {
        let line = line?;

        // Check if line matches any prefix AND exceeds threshold
        let should_remove =
            prefixes.iter().any(|prefix| line.starts_with(prefix)) && line.len() > args.threshold;

        if !should_remove {
            writeln!(output_file, "{}", line)?;
        }
    }

    println!("✓ Filtered input lines processed");
    println!("✓ Output written to: {}", args.output.display());

    Ok(())
}
