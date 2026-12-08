//! Compare real erase commands with LAWS.bend's `erase` on seeded random graphs.
//! BEND=bend cargo run --example bend_parity -- [COUNT [RUNS [SEED]]]
//! See docs/FORMAL-VERIFICATION.md#rustbend-parity for the encoding.
#[path = "../fixtures/deletion_graphs.rs"]
mod deletion_graphs;

use deletion_graphs::{cases, coverage, Case, Graph, SEED};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
/// Bend's JavaScript lane overflows its stack on inputs of about 30 KB; a batch is about 11 KB.
const BATCH: usize = 100;

fn field<T>(xs: &[T], show: impl Fn(&T) -> String) -> String {
    if xs.is_empty() {
        "-".into()
    } else {
        xs.iter().map(show).collect::<Vec<_>>().join(",")
    }
}

fn query(label: &str, c: &Case) -> String {
    format!(
        "{label} {} {} {}\n",
        c.erase,
        field(&c.graph.nodes, |n| n.to_string()),
        field(&c.graph.links, |(s, d)| format!("{s}:{d}"))
    )
}

fn parse_graph(nodes: &str, links: &str) -> Option<Graph> {
    let items = |s: &str| -> Vec<String> {
        if s == "-" {
            Vec::new()
        } else {
            s.split(',').map(String::from).collect()
        }
    };
    let id = |w: &str| w.parse::<u64>().ok();
    Some(Graph {
        nodes: items(nodes).iter().map(|w| id(w)).collect::<Option<_>>()?,
        links: items(links)
            .iter()
            .map(|w| {
                let (s, d) = w.split_once(':')?;
                Some((id(s)?, id(d)?))
            })
            .collect::<Option<_>>()?,
    })
}

fn bend_answers(stdout: &str) -> Result<BTreeMap<String, Graph>, String> {
    let mut answers = BTreeMap::new();
    for line in stdout.lines() {
        let graph = match line.split(' ').collect::<Vec<_>>()[..] {
            [label, nodes, links] => parse_graph(nodes, links).map(|g| (label, g)),
            _ => None,
        };
        let (label, graph) = graph.ok_or(format!("malformed Bend output line: {line:?}"))?;
        if answers.insert(label.to_string(), graph).is_some() {
            return Err(format!("Bend answered {label} twice"));
        }
    }
    Ok(answers)
}

fn arg(n: usize, default: u64, name: &str) -> Result<u64, String> {
    match std::env::args().nth(n) {
        None => Ok(default),
        Some(s) => s
            .parse()
            .ok()
            .filter(|&v| v > 0 || name == "SEED")
            .ok_or(format!("{name} must be a positive integer")),
    }
}

/// Runs every batch through Bend once and returns the concatenated output.
fn run_bend(bend: &Path, runner: &Path, batches: &[PathBuf], run: u64) -> Result<String, String> {
    let mut stdout = String::new();
    for batch in batches {
        let output = Command::new(bend)
            .arg(runner)
            .arg(batch)
            .env("BEND_NO_TELEMETRY", "1")
            .output()
            .map_err(|e| format!("could not start {}: {e}", bend.display()))?;
        let out = String::from_utf8_lossy(&output.stdout);
        if !output.status.success() {
            return Err(format!(
                "Bend failed ({}) on run {run}, {}\n--- stdout\n{out}--- stderr\n{}",
                output.status,
                batch.display(),
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        stdout += &out;
    }
    Ok(stdout)
}

fn run() -> Result<(), String> {
    let count = arg(1, 5000, "COUNT")? as usize;
    let runs = arg(2, 1, "RUNS")?;
    let seed = arg(3, SEED, "SEED")?;
    let cases = cases(seed, count);

    let mut rust = BTreeMap::new();
    let mut queries = Vec::new();
    let mut removed = 0;
    for (i, c) in cases.iter().enumerate() {
        let label = format!("g{i}");
        let after = c.erase_in_kernel()?;
        removed += c.graph.links.len() - after.links.len();
        queries.push(query(&label, c));
        rust.insert(label, after);
    }
    let [absent, self_links, repeats] = coverage(&cases);
    let max_id = cases.iter().flat_map(|c| c.graph.nodes.iter()).max();
    println!(
        "seed {seed}: {} graphs; {absent} erase an absent ID, {self_links} hold a self-link, \
         {repeats} repeat a link; {removed} links removed in all; largest node ID {}",
        cases.len(),
        max_id.copied().unwrap_or_default(),
    );

    let out = Path::new(ROOT).join("target/bend-parity");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let mut batches = Vec::new();
    for (i, chunk) in queries.chunks(BATCH).enumerate() {
        let path = out.join(format!("batch-{i:03}.txt"));
        std::fs::write(&path, chunk.concat()).map_err(|e| format!("{}: {e}", path.display()))?;
        batches.push(path);
    }

    let bend = PathBuf::from(std::env::var_os("BEND").unwrap_or_else(|| "bend".into()));
    let runner = Path::new(ROOT).join("verification/deletion_parity.bend");
    let mut first: Option<String> = None;
    for run in 1..=runs {
        let start = Instant::now();
        let stdout = run_bend(&bend, &runner, &batches, run)?;
        println!(
            "run {run}: {} Bend runs exited 0 in {} ms",
            batches.len(),
            start.elapsed().as_millis()
        );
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
    let bend = bend_answers(&stdout)?;

    let (mut agree, mut disagree, mut missing, mut extra) = (0, 0, 0, 0);
    for label in rust.keys().chain(bend.keys()).collect::<BTreeSet<_>>() {
        match (rust.get(label), bend.get(label)) {
            (Some(r), Some(b)) if *r == b.sorted() => agree += 1,
            (Some(r), Some(b)) => {
                disagree += 1;
                let c = &cases[label[1..].parse::<usize>().unwrap()];
                println!(
                    "DISAGREE {label}: erase {} from {:?}: Rust {r:?} Bend {:?}",
                    c.erase,
                    c.graph,
                    b.sorted()
                );
            }
            (Some(_), None) => {
                missing += 1;
                println!("MISSING {label}");
            }
            (None, _) => {
                extra += 1;
                println!("EXTRA {label}");
            }
        }
    }
    println!(
        "{} graphs: {agree} agree, {disagree} disagree, {missing} missing, {extra} extra",
        rust.len()
    );
    if agree == rust.len() && extra == 0 {
        Ok(())
    } else {
        Err("parity failed".into())
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("bend_parity: {message}");
            ExitCode::FAILURE
        }
    }
}
