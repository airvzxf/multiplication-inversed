use clap::{Parser, Subcommand};
use multiplication_inversed::baseline::{pollard_rho, trial_division};
use multiplication_inversed::export::{write_csv, write_dot};
use multiplication_inversed::lifting::{LiftResult, Lifter};
use multiplication_inversed::search_tree::SearchTree;
use std::error::Error;
use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Find every factor pair of N, digit by digit from the units
    Factor {
        /// The number to factor (2 ≤ N < 2^64)
        number: u64,
        /// Base used for the digits (2..=36)
        #[arg(short, long, default_value_t = 10)]
        base: u32,
        /// Print how many candidates survive at each level
        #[arg(short, long)]
        stats: bool,
    },
    /// Write the search tree as DOT (and optionally CSV), for small N
    Tree {
        /// The number to factor
        number: u64,
        /// Base used for the digits (2..=36)
        #[arg(short, long, default_value_t = 10)]
        base: u32,
        /// Output path without extension
        #[arg(short, long, default_value = "factors")]
        name: PathBuf,
        /// Keep only the nodes that lead to a factor pair
        #[arg(long)]
        target_only: bool,
        /// Also write a CSV file with one row per node
        #[arg(long)]
        csv: bool,
        /// Stop building the tree after this many nodes
        #[arg(long, default_value_t = 2_000)]
        max_nodes: usize,
    },
    /// Compare the lifting search with trial division and Pollard's rho
    Compare {
        /// The number to factor
        number: u64,
    },
    /// Run the lifting search in several bases and compare its cost
    Bases {
        /// The number to factor
        number: u64,
        /// Bases to try
        #[arg(short, long, value_delimiter = ',', default_values_t = [2, 3, 6, 10, 16, 30])]
        bases: Vec<u32>,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), Box<dyn Error>> {
    match cli.command {
        Command::Factor {
            number,
            base,
            stats,
        } => factor(number, base, stats),
        Command::Tree {
            number,
            base,
            name,
            target_only,
            csv,
            max_nodes,
        } => tree(number, base, &name, target_only, csv, max_nodes),
        Command::Compare { number } => compare(number),
        Command::Bases { number, bases } => compare_bases(number, &bases),
    }
}

fn timed<T>(f: impl FnOnce() -> T) -> (T, Duration) {
    let start: Instant = Instant::now();
    let value: T = f();
    (value, start.elapsed())
}

fn factor(number: u64, base: u32, stats: bool) -> Result<(), Box<dyn Error>> {
    let lifter: Lifter = Lifter::new(number, base)?;
    let (result, elapsed): (LiftResult, Duration) = timed(|| lifter.run());

    if result.pairs.is_empty() {
        println!("{number} is prime: no pair A × B with 2 ≤ A ≤ B.");
    } else {
        for (a, b) in &result.pairs {
            println!("{a} × {b} = {number}");
        }
    }
    if stats {
        println!();
        println!("Candidates per level (base {base}):");
        for (index, count) in result.stats.per_level.iter().enumerate() {
            println!("  k = {:>2}: {count}", index + 1);
        }
        println!("Peak: {}", result.stats.peak());
        println!("Total: {}", result.stats.total_nodes);
    }
    println!("Time: {elapsed:.2?}");
    Ok(())
}

fn tree(
    number: u64,
    base: u32,
    name: &std::path::Path,
    target_only: bool,
    csv: bool,
    max_nodes: usize,
) -> Result<(), Box<dyn Error>> {
    let lifter: Lifter = Lifter::new(number, base)?;
    let mut tree: SearchTree = SearchTree::build(&lifter, max_nodes);
    if tree.truncated {
        eprintln!(
            "Warning: the tree was cut at {max_nodes} nodes; use --max-nodes to raise the limit."
        );
    }
    if target_only {
        tree = tree.success_only();
    }

    let dot_path: PathBuf = name.with_extension("dot");
    write_dot(&tree, &mut BufWriter::new(File::create(&dot_path)?))?;
    println!(
        "DOT file '{}' written ({} nodes).",
        dot_path.display(),
        tree.graph.node_count()
    );

    if csv {
        let csv_path: PathBuf = name.with_extension("csv");
        write_csv(&tree, BufWriter::new(File::create(&csv_path)?))?;
        println!("CSV file '{}' written.", csv_path.display());
    }
    Ok(())
}

fn compare(number: u64) -> Result<(), Box<dyn Error>> {
    let lifter: Lifter = Lifter::new(number, 10)?;
    let (lift_result, lift_time): (LiftResult, Duration) = timed(|| lifter.run());
    let ((smallest, divisions), trial_time): ((Option<u64>, u64), Duration) =
        timed(|| trial_division(number));
    let (rho, rho_time): (Option<u64>, Duration) = timed(|| pollard_rho(number));

    let smallest_lifted: Option<u64> = lift_result.pairs.first().map(|&(a, _)| a);
    println!("N = {number}");
    println!(
        "{:<22} {:>14} {:>16} {:>12}",
        "method", "factor", "work", "time"
    );
    println!(
        "{:<22} {:>14} {:>16} {:>12.2?}",
        "lifting (all pairs)",
        show(smallest_lifted),
        format!("{} nodes", lift_result.stats.total_nodes),
        lift_time
    );
    println!(
        "{:<22} {:>14} {:>16} {:>12.2?}",
        "trial division",
        show(smallest),
        format!("{divisions} divs"),
        trial_time
    );
    println!(
        "{:<22} {:>14} {:>16} {:>12.2?}",
        "Pollard rho",
        show(rho),
        "-",
        rho_time
    );
    println!();
    println!("Note: lifting lists every pair; trial division and rho stop at the first factor.");
    Ok(())
}

fn compare_bases(number: u64, bases: &[u32]) -> Result<(), Box<dyn Error>> {
    println!("N = {number}");
    println!(
        "{:>5} {:>8} {:>14} {:>14} {:>12}",
        "base", "levels", "peak", "total", "time"
    );
    for &base in bases {
        let lifter: Lifter = Lifter::new(number, base)?;
        let (result, elapsed): (LiftResult, Duration) = timed(|| lifter.run());
        println!(
            "{:>5} {:>8} {:>14} {:>14} {:>12.2?}",
            base,
            result.stats.per_level.len(),
            result.stats.peak(),
            result.stats.total_nodes,
            elapsed
        );
    }
    Ok(())
}

fn show(value: Option<u64>) -> String {
    value.map_or_else(|| "prime".to_string(), |v| v.to_string())
}
