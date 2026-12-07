//! Compare real erase commands with the Bend deletion model on the shared cases.
//! BEND=bend cargo run --example bend_parity -- [RUNS]
//! See docs/FORMAL-VERIFICATION.md#rustbend-parity for the encoding and the ID mapping.
use bdrpg::dungeon::{Dungeon, Edit, NodeId, Transition, TransitionId, TransitionKind};
use bdrpg::navigation::LinkId;
use bdrpg::spatial::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::{Command, ExitCode};
use std::time::Instant;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const PORTAL: TransitionId = TransitionId(17);

struct Case {
    key: String,
    erase: NodeId,
    from: NodeId,
    to: NodeId,
    linked: bool,
}

fn parse(text: &str) -> Result<(Vec<NodeId>, Vec<Case>), String> {
    let mut nodes = Vec::new();
    let mut cases = Vec::new();
    for line in text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let words: Vec<_> = line.split(' ').collect();
        let id = |w: &str| {
            w.parse()
                .map(NodeId)
                .map_err(|_| format!("bad case: {line}"))
        };
        match words[..] {
            ["nodes", ref ids @ ..] => {
                nodes = ids.iter().map(|w| id(w)).collect::<Result<_, _>>()?
            }
            [key, erase, from, to, linked @ ("0" | "1")] => cases.push(Case {
                key: key.into(),
                erase: id(erase)?,
                from: id(from)?,
                to: id(to)?,
                linked: linked == "1",
            }),
            _ => return Err(format!("bad case: {line}")),
        }
    }
    if nodes.is_empty() {
        return Err("the fixture lists no nodes".into());
    }
    let keys: BTreeSet<_> = cases.iter().map(|c| c.key.as_str()).collect();
    let combos: BTreeSet<_> = cases
        .iter()
        .map(|c| (c.erase, c.from, c.to, c.linked))
        .collect();
    let all = nodes.len().pow(3) * 2;
    let known = |c: &Case| [c.erase, c.from, c.to].iter().all(|n| nodes.contains(n));
    if keys.len() != cases.len()
        || combos.len() != all
        || cases.len() != all
        || !cases.iter().all(known)
    {
        return Err(format!(
            "expected {all} distinct keyed cases over nodes {nodes:?}"
        ));
    }
    Ok((nodes, cases))
}

/// The ID mapping: the erased node is Deleted and every other node keeps its own ID.
fn key(id: NodeId, erased: NodeId) -> String {
    if id == erased {
        "D".into()
    } else {
        format!("K{}", id.0)
    }
}

fn bit(b: bool) -> &'static str {
    if b {
        "1"
    } else {
        "0"
    }
}

/// Runs each case through real erase commands, answering every Bend query label.
fn rust_answers(
    nodes: &[NodeId],
    cases: &[Case],
) -> Result<(String, BTreeMap<String, bool>), String> {
    let paint: Vec<_> = nodes
        .iter()
        .zip(0..)
        .map(|(&n, i)| Edit::Paint(n, Cell::new(3 * i, 0, 0)))
        .collect();
    let base = Dungeon::default()
        .edited(&paint)
        .map_err(|e| format!("{e:?}"))?;
    let mut queries = String::new();
    let mut answers = BTreeMap::new();
    for c in cases {
        let portal = Transition {
            id: PORTAL,
            from: c.from,
            to: c.to,
            kind: TransitionKind::Portal,
        };
        let map = if c.linked {
            base.edited(&[Edit::AddTransition(portal)])
                .map_err(|e| format!("{e:?}"))?
        } else {
            base.clone()
        };
        let before = map.compile();
        let link = LinkId::Transition(PORTAL);
        // Model inputs come from the compiled map, so check it holds what the case describes.
        if !nodes.iter().all(|n| before.floors().contains_key(n))
            || before.links().contains_key(&link) != c.linked
        {
            return Err(format!(
                "{}: the map before erasing does not match the case",
                c.key
            ));
        }
        let after = map
            .edited(&[Edit::Erase(c.erase)])
            .map_err(|e| format!("{e:?}"))?
            .compile();
        for &n in nodes {
            let label = format!("{}/node{}", c.key, n.0);
            let was = before.floors().contains_key(&n);
            queries += &format!("{label} node {} {}\n", key(n, c.erase), bit(was));
            answers.insert(label, after.floors().contains_key(&n));
        }
        let label = format!("{}/link", c.key);
        let (src, dst) = (key(c.from, c.erase), key(c.to, c.erase));
        let was = before.links().contains_key(&link);
        queries += &format!("{label} link {src} {dst} {}\n", bit(was));
        answers.insert(label, after.links().contains_key(&link));
    }
    Ok((queries, answers))
}

fn bend_answers(stdout: &str) -> Result<BTreeMap<String, bool>, String> {
    let mut answers = BTreeMap::new();
    for line in stdout.lines() {
        let (label, value) = match line.split(' ').collect::<Vec<_>>()[..] {
            [label, "0"] => (label, false),
            [label, "1"] => (label, true),
            _ => return Err(format!("malformed Bend output line: {line:?}")),
        };
        if answers.insert(label.to_string(), value).is_some() {
            return Err(format!("Bend answered {label} twice"));
        }
    }
    Ok(answers)
}

fn run() -> Result<(), String> {
    let runs: usize = match std::env::args().nth(1) {
        None => 1,
        Some(n) => n
            .parse()
            .ok()
            .filter(|&n| n > 0)
            .ok_or("RUNS must be a positive integer")?,
    };
    let fixture = Path::new(ROOT).join("verification/deletion-cases.txt");
    let text =
        std::fs::read_to_string(&fixture).map_err(|e| format!("{}: {e}", fixture.display()))?;
    let (nodes, cases) = parse(&text)?;
    let (queries, rust) = rust_answers(&nodes, &cases)?;

    let out = Path::new(ROOT).join("target/bend-parity");
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let input = out.join("queries.txt");
    std::fs::write(&input, &queries).map_err(|e| format!("{}: {e}", input.display()))?;

    let bend = std::env::var_os("BEND").unwrap_or_else(|| "bend".into());
    let runner = Path::new(ROOT).join("verification/deletion_parity.bend");
    let mut first: Option<String> = None;
    for run in 1..=runs {
        let start = Instant::now();
        let output = Command::new(&bend)
            .arg(&runner)
            .arg(&input)
            .env("BEND_NO_TELEMETRY", "1")
            .output()
            .map_err(|e| format!("could not start {}: {e}", Path::new(&bend).display()))?;
        let millis = start.elapsed().as_millis();
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        if !output.status.success() {
            return Err(format!(
                "Bend failed ({}) on run {run}\n--- stdout\n{stdout}--- stderr\n{}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        println!("run {run}: bend exited 0 in {millis} ms");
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
            (Some(r), Some(b)) if r == b => agree += 1,
            (Some(r), Some(b)) => {
                disagree += 1;
                println!("DISAGREE {label}: Rust {} Bend {}", bit(*r), bit(*b));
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
        "{} cases, {} queries: {agree} agree, {disagree} disagree, {missing} missing, {extra} extra",
        cases.len(),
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
