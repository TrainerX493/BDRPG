#[path = "../fixtures/connection_cases.rs"]
mod connection_cases;

use connection_cases::{cases, kernel, reference, CATEGORIES, FIXTURE};

#[test]
fn the_reference_and_the_kernel_answer_every_connection_case_as_the_fixture_expects() {
    let cases = cases(FIXTURE).unwrap();
    let mut wrong = Vec::new();
    for c in &cases {
        for (side, got) in [
            ("reference", reference(&c.query)),
            ("kernel", kernel(&c.query).unwrap()),
        ] {
            if got != c.expected {
                wrong.push(format!(
                    "{}: {side} {got:?}, expected {:?}",
                    c.label, c.expected
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    for kind in ["H ", "M "] {
        for category in CATEGORIES {
            assert!(
                cases
                    .iter()
                    .any(|c| c.line.starts_with(kind)
                        && c.label.starts_with(&format!("{category}/"))),
                "no {kind}{category} case"
            );
        }
    }
}
