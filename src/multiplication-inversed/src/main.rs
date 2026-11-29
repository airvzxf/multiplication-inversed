// SPDX-License-Identifier: AGPL-3.0-or-later
use clap::{Parser, Subcommand};
use multiplication_inversed::baseline::{pollard_rho, trial_division};
use multiplication_inversed::export::{write_csv, write_dot};
use multiplication_inversed::lifting::{LiftResult, Lifter, Progress, available_jobs};
use multiplication_inversed::search_tree::SearchTree;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufWriter, IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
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
        /// The number to factor (2 ≤ N < 2^128)
        number: u128,
        /// Base used for the digits (2..=36)
        #[arg(short, long, default_value_t = 10)]
        base: u32,
        /// Print how many candidates survive at each level
        #[arg(short, long)]
        stats: bool,
        /// Threads to search with [default: every core of the machine]
        #[arg(short, long)]
        jobs: Option<usize>,
        /// Show on stderr, every second, how far the search has gone
        #[arg(short, long)]
        progress: bool,
    },
    /// Write the search tree as DOT (and optionally CSV), for small N
    Tree {
        /// The number to factor
        number: u128,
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
        #[arg(long, default_value_t = 2_000, value_parser = parse_max_nodes)]
        max_nodes: usize,
    },
    /// Compare the lifting search with trial division and Pollard's rho
    Compare {
        /// The number to factor
        number: u128,
        /// Threads for the lifting search (trial division and rho use one)
        #[arg(short, long, default_value_t = 1)]
        jobs: usize,
    },
    /// Run the lifting search in several bases and compare its cost
    Bases {
        /// The number to factor
        number: u128,
        /// Bases to try
        #[arg(short, long, value_delimiter = ',', default_values_t = [2, 3, 6, 10, 16, 30])]
        bases: Vec<u32>,
        /// Threads for each lifting search
        #[arg(short, long, default_value_t = 1)]
        jobs: usize,
    },
}

/// Like `println!`, but returns the write error instead of panicking, so a
/// closed pipe (`factor 720 | head -1`) ends the program quietly.
macro_rules! out {
    () => {
        writeln!(io::stdout())?
    };
    ($($arg:tt)*) => {
        writeln!(io::stdout(), $($arg)*)?
    };
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        // The reader stopped reading (for example `| head`): not an error.
        Err(error)
            if error
                .downcast_ref::<io::Error>()
                .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe) =>
        {
            ExitCode::SUCCESS
        }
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
            jobs,
            progress,
        } => factor(
            number,
            base,
            stats,
            jobs.unwrap_or_else(available_jobs),
            progress,
        ),
        Command::Tree {
            number,
            base,
            name,
            target_only,
            csv,
            max_nodes,
        } => tree(number, base, &name, target_only, csv, max_nodes),
        Command::Compare { number, jobs } => compare(number, jobs),
        Command::Bases {
            number,
            bases,
            jobs,
        } => compare_bases(number, &bases, jobs),
    }
}

/// Warns on stderr that a search over `N` above 2^64 may not finish: it
/// takes about `√N` steps, more than 2^32. `what` names the searches.
fn warn_if_slow(number: u128, what: &str) {
    if number > u128::from(u64::MAX) {
        eprintln!("Warning: N is above 2^64; {what} about √N steps and may not finish.");
    }
}

/// Runs the search on `jobs` threads and reports on stderr, every second,
/// how far it has gone: on a terminal one line that is rewritten in place and
/// cleared at the end, elsewhere one line per second.
fn run_reporting(lifter: &Lifter, jobs: usize) -> LiftResult {
    let progress: Progress = Progress::default();
    let start: Instant = Instant::now();
    let (finished, wait): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    thread::scope(|scope| {
        let shown: &Progress = &progress;
        scope.spawn(move || {
            let terminal: bool = io::stderr().is_terminal();
            while wait.recv_timeout(Duration::from_secs(1)) == Err(RecvTimeoutError::Timeout) {
                let line: String = format!(
                    "Progress: {} nodes, {}/{} subtrees, {:.0?}",
                    shown.nodes(),
                    shown.subtrees_done(),
                    shown.subtrees(),
                    start.elapsed()
                );
                if terminal {
                    eprint!("\r{line}\x1b[K");
                } else {
                    eprintln!("{line}");
                }
            }
            if terminal {
                eprint!("\r\x1b[K");
            }
        });
        let result: LiftResult = lifter.run_with_progress(jobs, &progress);
        drop(finished);
        result
    })
}

fn timed<T>(f: impl FnOnce() -> T) -> (T, Duration) {
    let start: Instant = Instant::now();
    let value: T = f();
    (value, start.elapsed())
}

fn factor(
    number: u128,
    base: u32,
    stats: bool,
    jobs: usize,
    progress: bool,
) -> Result<(), Box<dyn Error>> {
    warn_if_slow(number, "the lifting search takes");
    let lifter: Lifter = Lifter::new(number, base)?;
    let (result, elapsed): (LiftResult, Duration) = if progress {
        timed(|| run_reporting(&lifter, jobs))
    } else {
        timed(|| lifter.run_parallel(jobs))
    };

    if result.pairs.is_empty() {
        out!("{number} is prime: no pair A × B with 2 ≤ A ≤ B.");
    } else {
        for (a, b) in &result.pairs {
            out!("{a} × {b} = {number}");
        }
    }
    if stats {
        out!();
        out!("Candidates per level (base {base}):");
        for (index, count) in result.stats.per_level.iter().enumerate() {
            out!("  k = {:>2}: {count}", index + 1);
        }
        out!("Peak: {}", result.stats.peak());
        out!("Total: {}", result.stats.total_nodes);
    }
    out!("Time: {elapsed:.2?}");
    Ok(())
}

fn tree(
    number: u128,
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
    out!(
        "DOT file '{}' written ({} nodes).",
        dot_path.display(),
        tree.graph.node_count()
    );

    if csv {
        let csv_path: PathBuf = name.with_extension("csv");
        write_csv(&tree, BufWriter::new(File::create(&csv_path)?))?;
        out!("CSV file '{}' written.", csv_path.display());
    }
    Ok(())
}

fn compare(number: u128, jobs: usize) -> Result<(), Box<dyn Error>> {
    warn_if_slow(number, "lifting and trial division both take");
    let lifter: Lifter = Lifter::new(number, 10)?;
    let (lift_result, lift_time): (LiftResult, Duration) = timed(|| lifter.run_parallel(jobs));
    let ((smallest, divisions), trial_time): ((Option<u128>, u64), Duration) =
        timed(|| trial_division(number));
    // Pollard's rho here works on u64 only.
    let rho: Option<(Option<u64>, Duration)> = u64::try_from(number)
        .ok()
        .map(|narrow| timed(|| pollard_rho(narrow)));

    let smallest_lifted: Option<u128> = lift_result.pairs.first().map(|&(a, _)| a);
    out!("N = {number}");
    out!(
        "{:<22} {:>14} {:>16} {:>12}",
        "method",
        "factor",
        "work",
        "time"
    );
    out!(
        "{:<22} {:>14} {:>16} {:>12.2?}",
        "lifting (all pairs)",
        show(smallest_lifted),
        format!("{} nodes", lift_result.stats.total_nodes),
        lift_time
    );
    out!(
        "{:<22} {:>14} {:>16} {:>12.2?}",
        "trial division",
        show(smallest),
        format!("{divisions} divs"),
        trial_time
    );
    match rho {
        Some((factor, rho_time)) => out!(
            "{:<22} {:>14} {:>16} {:>12.2?}",
            "Pollard rho",
            show(factor.map(u128::from)),
            "-",
            rho_time
        ),
        None => out!(
            "{:<22} {:>14} {:>16} {:>12}",
            "Pollard rho",
            "-",
            "-",
            "N ≥ 2^64"
        ),
    }
    out!();
    out!("Note: lifting lists every pair; trial division and rho stop at the first factor.");
    if jobs > 1 {
        out!("Note: lifting ran on {jobs} threads; trial division and rho ran on one.");
    }
    Ok(())
}

fn compare_bases(number: u128, bases: &[u32], jobs: usize) -> Result<(), Box<dyn Error>> {
    warn_if_slow(number, "the lifting search takes");
    out!("N = {number}");
    out!(
        "{:>5} {:>8} {:>14} {:>14} {:>12}",
        "base",
        "levels",
        "peak",
        "total",
        "time"
    );
    for &base in bases {
        let lifter: Lifter = Lifter::new(number, base)?;
        let (result, elapsed): (LiftResult, Duration) = timed(|| lifter.run_parallel(jobs));
        out!(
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

fn show(value: Option<u128>) -> String {
    value.map_or_else(|| "prime".to_string(), |v| v.to_string())
}

/// Parses `--max-nodes`: the tree needs at least its root.
fn parse_max_nodes(text: &str) -> Result<usize, String> {
    match text.parse::<usize>() {
        Ok(0) => Err("the tree needs at least 1 node".to_owned()),
        Ok(value) => Ok(value),
        Err(error) => Err(error.to_string()),
    }
}
