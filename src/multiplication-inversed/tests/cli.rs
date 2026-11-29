// SPDX-License-Identifier: AGPL-3.0-or-later
//! End-to-end tests of the command-line interface: they run the real binary.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_multiplication-inversed"))
        .args(args)
        .output()
        .expect("the binary runs")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is UTF-8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is UTF-8")
}

/// A fresh directory for one test's output files.
fn scratch_dir(test: &str) -> PathBuf {
    let dir: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("the scratch directory is created");
    dir
}

#[test]
fn factor_lists_every_pair() {
    let output: Output = run(&["factor", "720"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text: String = stdout(&output);
    let pairs: Vec<&str> = text.lines().filter(|l| l.contains(" × ")).collect();
    // 720 = 2⁴·3²·5 has 30 divisors: 15 pairs A ≤ B, minus 1 × 720.
    assert_eq!(pairs.len(), 14, "{text}");
    assert_eq!(pairs.first(), Some(&"2 × 360 = 720"));
    assert_eq!(pairs.last(), Some(&"24 × 30 = 720"));
    assert!(text.contains("Time: "), "{text}");
}

#[test]
fn factor_reports_a_prime() {
    let output: Output = run(&["factor", "13"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        stdout(&output).starts_with("13 is prime: no pair A × B with 2 ≤ A ≤ B."),
        "{}",
        stdout(&output)
    );
}

#[test]
fn factor_in_another_base_finds_the_same_pairs() {
    let output: Output = run(&["factor", "1000", "--base", "7"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text: String = stdout(&output);
    assert!(text.contains("8 × 125 = 1000"), "{text}");
    assert!(text.contains("25 × 40 = 1000"), "{text}");
}

#[test]
fn factor_stats_prints_the_levels() {
    let without_time = |number: &str| -> String {
        let output: Output = run(&["factor", number, "--stats", "--jobs", "1"]);
        assert!(output.status.success(), "{}", stderr(&output));
        let text: String = stdout(&output);
        let time: &str = text.lines().last().unwrap_or_default();
        assert!(time.starts_with("Time: "), "{text}");
        text.lines()
            .filter(|line| !line.starts_with("Time: "))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(
        without_time("221"),
        "13 × 17 = 221\n\
         \n\
         Candidates per level (base 10):\n\
         \x20 k =  1: 3\n\
         \x20 k =  2: 1\n\
         Peak: 3\n\
         Total: 4"
    );
    assert_eq!(
        without_time("100160063"),
        "10007 × 10009 = 100160063\n\
         \n\
         Candidates per level (base 10):\n\
         \x20 k =  1: 4\n\
         \x20 k =  2: 40\n\
         \x20 k =  3: 400\n\
         \x20 k =  4: 2768\n\
         \x20 k =  5: 3\n\
         Peak: 2768\n\
         Total: 3215"
    );
}

#[test]
fn factor_gives_the_same_output_on_any_number_of_jobs() {
    let without_time = |jobs: &str| -> String {
        let output: Output = run(&["factor", "100160063", "--stats", "--jobs", jobs]);
        assert!(output.status.success(), "{}", stderr(&output));
        stdout(&output)
            .lines()
            .filter(|line| !line.starts_with("Time: "))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let sequential: String = without_time("1");
    assert!(
        sequential.contains("10007 × 10009 = 100160063"),
        "{sequential}"
    );
    for jobs in ["0", "2", "7"] {
        assert_eq!(without_time(jobs), sequential, "{jobs} jobs");
    }
}

#[test]
fn invalid_input_fails_with_a_message() {
    for (args, message) in [
        (&["factor", "1"][..], "the number must be at least 2, got 1"),
        (
            &["factor", "720", "--base", "1"][..],
            "the base must be between 2 and 36, got 1",
        ),
        (
            &["factor", "720", "--base", "37"][..],
            "the base must be between 2 and 36, got 37",
        ),
    ] {
        let output: Output = run(args);
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        assert!(
            stderr(&output).contains(message),
            "{args:?}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn unparsable_arguments_are_rejected() {
    for args in [&["factor"][..], &["factor", "abc"][..], &["unknown"][..]] {
        let output: Output = run(args);
        // clap reports usage errors with exit code 2.
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(
            stderr(&output).starts_with("error: "),
            "{args:?}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn numbers_up_to_u128_are_accepted() {
    // A full search above 2^64 takes too long for a test; the tree command
    // stops at its node limit, so it checks that such an N is parsed and
    // lifted.
    let dir: PathBuf = scratch_dir("u128");
    let name: PathBuf = dir.join("max");
    let output: Output = run(&[
        "tree",
        &u128::MAX.to_string(),
        "--max-nodes",
        "50",
        "--name",
        name.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stderr(&output).contains("the tree was cut at 50 nodes"));
    // 2^128 does not fit.
    let output: Output = run(&["factor", "340282366920938463463374607431768211456"]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn compare_lists_the_three_methods() {
    let output: Output = run(&["compare", "221"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text: String = stdout(&output);
    for method in ["lifting (all pairs)", "trial division", "Pollard rho"] {
        let line: &str = text
            .lines()
            .find(|l| l.starts_with(method))
            .unwrap_or_else(|| panic!("no line for {method}: {text}"));
        assert!(line.contains(" 13 "), "{line}");
    }
}

#[test]
fn bases_prints_one_row_per_base() {
    let output: Output = run(&["bases", "221", "--bases", "2,10,36"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text: String = stdout(&output);
    let rows: Vec<u32> = text
        .lines()
        .filter_map(|l| l.split_whitespace().next()?.parse().ok())
        .collect();
    assert_eq!(rows, [2, 10, 36], "{text}");
}

#[test]
fn tree_writes_dot_and_csv() {
    let dir: PathBuf = scratch_dir("tree_writes_dot_and_csv");
    let name: PathBuf = dir.join("factors");
    let output: Output = run(&["tree", "221", "--csv", "--name", name.to_str().unwrap()]);
    assert!(output.status.success(), "{}", stderr(&output));
    let dot: String = fs::read_to_string(dir.join("factors.dot")).expect("DOT file written");
    let csv: String = fs::read_to_string(dir.join("factors.csv")).expect("CSV file written");
    assert!(dot.starts_with("digraph lifting {"), "{dot}");
    assert!(dot.contains("13 × 17 = 221"), "{dot}");
    assert!(csv.starts_with("id,parent,level,"), "{csv}");
    assert!(stdout(&output).contains("CSV file"), "{}", stdout(&output));
}

#[test]
fn tree_target_only_keeps_the_path_to_the_factors() {
    let dir: PathBuf = scratch_dir("tree_target_only");
    let name: PathBuf = dir.join("factors");
    let output: Output = run(&[
        "tree",
        "8633",
        "--target-only",
        "--name",
        name.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    // 8633 = 89 × 97: the root and the two digits of each factor.
    assert!(stdout(&output).contains("(3 nodes)"), "{}", stdout(&output));
    assert!(!dir.join("factors.csv").exists());
}

#[test]
fn tree_warns_when_the_node_limit_cuts_it() {
    let dir: PathBuf = scratch_dir("tree_warns");
    let name: PathBuf = dir.join("factors");
    let output: Output = run(&[
        "tree",
        "100160063",
        "--max-nodes",
        "10",
        "--name",
        name.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("--max-nodes"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn tree_rejects_a_node_limit_of_zero() {
    let dir: PathBuf = scratch_dir("tree_zero_nodes");
    let name: PathBuf = dir.join("factors");
    let output: Output = run(&[
        "tree",
        "100160063",
        "--max-nodes",
        "0",
        "--name",
        name.to_str().unwrap(),
    ]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("at least 1 node"),
        "{}",
        stderr(&output)
    );
    assert!(!dir.join("factors.dot").exists());
}

#[test]
fn tree_target_only_keeps_the_root_of_a_prime() {
    let dir: PathBuf = scratch_dir("tree_target_only_prime");
    let name: PathBuf = dir.join("factors");
    let output: Output = run(&[
        "tree",
        "7",
        "--target-only",
        "--name",
        name.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let dot: String = fs::read_to_string(dir.join("factors.dot")).expect("the DOT file exists");
    assert!(dot.contains("digraph"), "{dot}");
}

#[test]
fn compare_and_bases_count_the_same_nodes_on_any_number_of_jobs() {
    // Every column but the time is the same on one thread and on four.
    let columns = |args: &[&str]| -> Vec<Vec<String>> {
        let output: Output = run(args);
        assert!(output.status.success(), "{}", stderr(&output));
        stdout(&output)
            .lines()
            .filter(|l| !l.starts_with("Note:"))
            .map(|l| {
                let mut words: Vec<String> = l.split_whitespace().map(String::from).collect();
                words.pop();
                words
            })
            .collect()
    };
    for command in ["compare", "bases"] {
        let sequential = columns(&[command, "100160063"]);
        let parallel = columns(&[command, "100160063", "--jobs", "4"]);
        assert_eq!(parallel, sequential, "{command}");
    }
}

#[test]
fn compare_notes_when_lifting_runs_on_more_threads() {
    let note = "Note: lifting ran on 4 threads";
    let one: String = stdout(&run(&["compare", "221"]));
    let four: String = stdout(&run(&["compare", "221", "--jobs", "4"]));
    assert!(!one.contains(note), "{one}");
    assert!(four.contains(note), "{four}");
}

#[test]
fn a_closed_stdout_ends_quietly() {
    // Like `factor 720 | head -0`: the reader is gone before the first line.
    let mut child: Child = Command::new(env!("CARGO_BIN_EXE_multiplication-inversed"))
        .args(["factor", "720"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary runs");
    drop(child.stdout.take());
    let output: Output = child.wait_with_output().expect("the binary ends");
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stderr(&output), "");
}

/// The first stderr line of a command that may run for years: it is read,
/// then the process is killed.
fn first_stderr_line(args: &[&str]) -> String {
    let mut child: Child = Command::new(env!("CARGO_BIN_EXE_multiplication-inversed"))
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary runs");
    let mut line: String = String::new();
    BufReader::new(child.stderr.take().expect("stderr is piped"))
        .read_line(&mut line)
        .expect("stderr is readable");
    let _ = child.kill();
    let _ = child.wait();
    line
}

#[test]
fn every_search_warns_when_n_is_above_2_64() {
    // A prime near 2^128: every search would run for thousands of years.
    let prime: &str = "340282366920938463463374607431768211297";
    for command in ["factor", "compare", "bases"] {
        let line: String = first_stderr_line(&[command, prime]);
        assert!(
            line.starts_with("Warning: N is above 2^64"),
            "{command}: {line}"
        );
    }
}

#[test]
fn no_warning_for_a_small_n() {
    let output: Output = run(&["factor", "720"]);
    assert!(!stderr(&output).contains("Warning"), "{}", stderr(&output));
}

#[test]
fn factor_with_progress_finds_the_same_pairs() {
    let plain: Output = run(&["factor", "100160063", "--jobs", "1"]);
    let with: Output = run(&["factor", "100160063", "--jobs", "1", "--progress"]);
    assert!(with.status.success(), "{}", stderr(&with));
    let pairs = |o: &Output| -> Vec<String> {
        stdout(o)
            .lines()
            .filter(|l| l.contains(" × "))
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(pairs(&with), pairs(&plain));
    assert_eq!(pairs(&with), vec!["10007 × 10009 = 100160063".to_owned()]);
}
