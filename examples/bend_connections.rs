//! Run the shared connection fixture through connections.bend and compare with Rust.
//! BEND=bend cargo run --example bend_connections -- [RUNS]
//! See docs/FORMAL-VERIFICATION.md#connection-fixture for the encoding.
#[path = "../fixtures/connection_cases.rs"]
mod connection_cases;

use connection_cases::{answer, cases, kernel, reference, FIXTURE};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn run() -> Result<(), String> {
    let runs = match std::env::args().nth(1) {
        None => 1,
        Some(s) => s
            .parse::<u32>()
            .ok()
            .filter(|&n| n > 0)
            .ok_or("RUNS must be a positive integer")?,
    };
    let cases = cases(FIXTURE)?;
    let out = Path::new(ROOT).join("target/bend-connections");
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let queries = out.join("queries.txt");
    let text: String = cases.iter().map(|c| format!("{}\n", c.line)).collect();
    std::fs::write(&queries, &text).map_err(|e| format!("{}: {e}", queries.display()))?;
    println!("{} cases, {} bytes of queries", cases.len(), text.len());

    let bend = PathBuf::from(std::env::var_os("BEND").unwrap_or_else(|| "bend".into()));
    let runner = Path::new(ROOT).join("verification/connection_parity.bend");
    let mut first: Option<String> = None;
    for run in 1..=runs {
        let start = Instant::now();
        let output = Command::new(&bend)
            .arg(&runner)
            .arg(&queries)
            .env("BEND_NO_TELEMETRY", "1")
            .output()
            .map_err(|e| format!("could not start {}: {e}", bend.display()))?;
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        if !output.status.success() {
            return Err(format!(
                "Bend failed ({}) on run {run}\n--- stdout\n{stdout}--- stderr\n{}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        println!("run {run}: exit 0 in {} ms", start.elapsed().as_millis());
        match &first {
            None => first = Some(stdout),
            Some(first) if *first != stdout => {
                return Err(format!("run {run} output differs from run 1"))
            }
            Some(_) => {}
        }
    }
    let stdout = first.unwrap_or_default();
    std::fs::write(out.join("answers.txt"), &stdout).map_err(|e| e.to_string())?;

    let by_label: BTreeMap<_, _> = cases.iter().map(|c| (c.label.as_str(), c)).collect();
    let mut bend_answers = BTreeMap::new();
    for line in stdout.lines() {
        let (label, text) = line
            .split_once(' ')
            .ok_or(format!("malformed Bend output line: {line:?}"))?;
        let case = by_label
            .get(label)
            .ok_or(format!("Bend answered unasked {label}"))?;
        let got = answer(&case.query, text).map_err(|e| format!("{label}: {e}"))?;
        if bend_answers.insert(label, got).is_some() {
            return Err(format!("Bend answered {label} twice"));
        }
    }

    let (mut agree, mut disagree, mut missing) = (0, 0, 0);
    for c in &cases {
        let rust = reference(&c.query);
        let kernel = kernel(&c.query)?;
        match bend_answers.get(c.label.as_str()) {
            None => {
                missing += 1;
                println!("MISSING {}", c.label);
            }
            Some(b) if *b == c.expected && rust == c.expected && kernel == c.expected => agree += 1,
            Some(b) => {
                disagree += 1;
                println!(
                    "DISAGREE {}: expected {:?}, Bend {b:?}, reference {rust:?}, kernel {kernel:?}",
                    c.label, c.expected
                );
            }
        }
    }
    println!(
        "{} cases: {agree} agree, {disagree} disagree, {missing} missing",
        cases.len()
    );
    if agree == cases.len() {
        Ok(())
    } else {
        Err("parity failed".into())
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("bend_connections: {message}");
            ExitCode::FAILURE
        }
    }
}
