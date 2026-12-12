//! Compare the hand-written fixture or seeded cases across Rust and Bend.
//! See docs/FORMAL-VERIFICATION.md#connection-fixture for commands.
#[path = "../fixtures/connection_cases.rs"]
mod connection_cases;
#[path = "../fixtures/connection_graphs.rs"]
mod connection_graphs;

use connection_cases::{answer, cases, kernel, reference, Answer, Request, FIXTURE};
use connection_graphs::{generated, FAST_COUNT, SEEDS};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::str::FromStr;
use std::time::Instant;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const BATCH_BYTES: usize = 10_000;

fn write(path: &Path, data: &str) -> Result<(), String> {
    std::fs::write(path, data).map_err(|e| format!("{}: {e}", path.display()))
}

fn bend_output(
    out: &Path,
    requests: &[(Request, Option<Answer>)],
    runs: u32,
) -> Result<String, String> {
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let queries: String = requests
        .iter()
        .map(|(c, _)| format!("{}\n", c.line))
        .collect();
    let query_file = out.join("queries.txt");
    write(&query_file, &queries)?;
    let mut paths = vec![query_file];
    if queries.len() > BATCH_BYTES {
        paths.clear();
        let mut batch = String::new();
        for line in queries.split_inclusive('\n') {
            if line.len() > BATCH_BYTES {
                return Err(format!("query exceeds {BATCH_BYTES} bytes: {line}"));
            }
            if batch.len() + line.len() > BATCH_BYTES {
                let path = out.join(format!("batch-{}.txt", paths.len()));
                write(&path, &batch)?;
                paths.push(path);
                batch.clear();
            }
            batch.push_str(line);
        }
        let path = out.join(format!("batch-{}.txt", paths.len()));
        write(&path, &batch)?;
        paths.push(path);
    }
    println!(
        "{} bytes of queries in {} batches",
        queries.len(),
        paths.len()
    );

    let bend = PathBuf::from(std::env::var_os("BEND").unwrap_or_else(|| "bend".into()));
    let runner = Path::new(ROOT).join("verification/connection_parity.bend");
    let mut first = String::new();
    for run in 1..=runs {
        let start = Instant::now();
        let output = Command::new(&bend)
            .arg(&runner)
            .args(&paths)
            .env("BEND_NO_TELEMETRY", "1")
            .output()
            .map_err(|e| format!("could not start {}: {e}", bend.display()))?;
        let stdout = String::from_utf8(output.stdout).map_err(|e| format!("Bend output: {e}"))?;
        if !output.status.success() {
            return Err(format!(
                "Bend failed ({}) on run {run}\n--- stdout\n{stdout}--- stderr\n{}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        println!(
            "Bend run {run}: exit 0 in {} ms",
            start.elapsed().as_millis()
        );
        if run == 1 {
            first = stdout;
        } else if first != stdout {
            return Err(format!("run {run} output differs from run 1"));
        }
    }
    write(&out.join("answers.txt"), &first)?;
    Ok(first)
}

fn bend_answers<'a>(
    stdout: &'a str,
    requests: &[(Request, Option<Answer>)],
) -> Result<BTreeMap<&'a str, Answer>, String> {
    let by_label: BTreeMap<_, _> = requests
        .iter()
        .map(|(c, _)| (c.label.as_str(), c))
        .collect();
    let mut answers = BTreeMap::new();
    for line in stdout.lines() {
        let (label, text) = line
            .split_once(' ')
            .ok_or(format!("malformed Bend output line: {line:?}"))?;
        let case = by_label
            .get(label)
            .ok_or(format!("Bend answered unasked {label}"))?;
        let got = answer(&case.query, text).map_err(|e| format!("{label}: {e}"))?;
        if answers.insert(label, got).is_some() {
            return Err(format!("Bend answered {label} twice"));
        }
    }
    Ok(answers)
}

fn compare(
    requests: Vec<(Request, Option<Answer>)>,
    bend: Option<(&Path, u32)>,
) -> Result<(), String> {
    let start = Instant::now();
    let rust = requests
        .iter()
        .map(|(c, _)| {
            let adapter = kernel(&c.query).map_err(|e| format!("{}: {e}", c.line))?;
            Ok((reference(&c.query), adapter))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let rust_agree = rust.iter().filter(|(r, k)| r == k).count();
    println!(
        "Rust: {rust_agree}/{} agree in {} ms",
        requests.len(),
        start.elapsed().as_millis()
    );

    let stdout = bend
        .map(|(out, runs)| bend_output(out, &requests, runs))
        .transpose()?;
    let answers = stdout
        .as_deref()
        .map(|text| bend_answers(text, &requests))
        .transpose()?;
    let (mut agree, mut disagree, mut missing) = (0, 0, 0);
    for ((c, expected), (reference, kernel)) in requests.iter().zip(&rust) {
        let bend = answers
            .as_ref()
            .and_then(|answers| answers.get(c.label.as_str()));
        if answers.is_some() && bend.is_none() {
            missing += 1;
            println!("MISSING {}", c.label);
        } else if reference == kernel
            && expected.as_ref().is_none_or(|e| e == reference)
            && bend.is_none_or(|b| b == reference)
        {
            agree += 1;
        } else {
            disagree += 1;
            println!(
                "DISAGREE {}: reference {reference:?}, kernel {kernel:?}, Bend {bend:?}, fixture {expected:?}",
                c.line,
            );
        }
    }
    println!(
        "{} cases: {agree} agree, {disagree} disagree, {missing} missing",
        requests.len()
    );
    if agree == requests.len() {
        Ok(())
    } else {
        Err("parity failed".into())
    }
}

fn parse<T: FromStr>(s: &str, name: &str) -> Result<T, String> {
    s.parse().map_err(|_| format!("invalid {name}: {s}"))
}

fn run_generated(count: usize, seeds: &[u64], rust_only: bool) -> Result<(), String> {
    if count == 0 {
        return Err("COUNT must be a positive integer".into());
    }
    for &seed in seeds {
        println!("seed {seed}, {count} generated cases");
        let requests = generated(seed, count)
            .map(|c| c.map(|c| (c, None)))
            .collect::<Result<_, _>>()?;
        let out = Path::new(ROOT).join(format!("target/bend-connections/generated-{seed}-{count}"));
        compare(requests, (!rust_only).then_some((out.as_path(), 1)))?;
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    let (args, rust_only) = match args.strip_suffix(&["--rust-only"]) {
        Some(args) => (args, true),
        None => (args.as_slice(), false),
    };
    let runs = match args {
        ["--generated"] => return run_generated(FAST_COUNT, &SEEDS, rust_only),
        ["--generated", count] => return run_generated(parse(count, "COUNT")?, &SEEDS, rust_only),
        ["--generated", count, seed] => {
            return run_generated(parse(count, "COUNT")?, &[parse(seed, "SEED")?], rust_only)
        }
        [] => 1,
        [runs] => parse(runs, "RUNS")?,
        _ => {
            return Err(
                "usage: bend_connections [RUNS | --generated [COUNT [SEED]]] [--rust-only]".into(),
            )
        }
    };
    if runs == 0 {
        return Err("RUNS must be a positive integer".into());
    }
    let requests = cases(FIXTURE)?
        .into_iter()
        .map(|c| (c.request, Some(c.expected)))
        .collect();
    let out = Path::new(ROOT).join("target/bend-connections");
    compare(requests, (!rust_only).then_some((out.as_path(), runs)))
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
