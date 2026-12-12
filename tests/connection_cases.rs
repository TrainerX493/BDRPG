#[path = "../fixtures/connection_cases.rs"]
mod connection_cases;

use connection_cases::{cases, kernel, reference, Query, CATEGORIES, FIXTURE};

#[test]
fn the_reference_and_the_kernel_answer_every_connection_case_as_the_fixture_expects() {
    let cases = cases(FIXTURE).unwrap();
    let mut wrong = Vec::new();
    for c in &cases {
        for (side, got) in [
            ("reference", reference(&c.request.query)),
            ("kernel", kernel(&c.request.query).unwrap()),
        ] {
            if got != c.expected {
                wrong.push(format!(
                    "{}: {side} {got:?}, expected {:?}",
                    c.request.label, c.expected
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    for kind in ["H ", "M "] {
        for category in CATEGORIES {
            assert!(
                cases.iter().any(|c| c.request.line.starts_with(kind)
                    && c.request.label.starts_with(&format!("{category}/"))),
                "no {kind}{category} case"
            );
        }
    }
}

#[test]
fn kernel_continuation_matches_the_reference_on_every_short_exit_list() {
    let lists = std::iter::once(Vec::new())
        .chain((0..32).map(|a| vec![a]))
        .chain((0..32).flat_map(|a| (0..32).map(move |b| vec![a, b])));
    let mut checked = 0;
    for exits in lists {
        for heading in 0..32 {
            for max in 0..=16 {
                let query = Query::Heading {
                    heading,
                    turn: 0,
                    max,
                    exits: exits.clone(),
                };
                assert_eq!(kernel(&query).unwrap(), reference(&query), "{query:?}");
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 1057 * 32 * 17);
}

#[path = "../fixtures/connection_graphs.rs"]
mod connection_graphs;

#[test]
fn generated_connections_agree_with_the_kernel() {
    use connection_graphs::{generated, FAST_COUNT, SEEDS};

    for seed in SEEDS {
        for request in generated(seed, FAST_COUNT) {
            let request = request.unwrap();
            let expected = reference(&request.query);
            let actual = kernel(&request.query).unwrap_or_else(|e| panic!("{}: {e}", request.line));
            assert_eq!(
                actual, expected,
                "DISAGREE {} (kernel vs reference)",
                request.line
            );
        }
    }
}
