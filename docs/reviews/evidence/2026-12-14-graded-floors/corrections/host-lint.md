# Host lint in the first integrated build

The normal verification script stopped at host Clippy on `129c284a9de85a6531510e6eeb26ac44092b1086`. At `src/project.rs:259`, `clippy::items_after_test_module` was an error under `-D warnings`. That run is not a release or test-suite result.

In `5d9189db32a8544dbe0157ebf582ac09e2910d94` only the test module moved to EOF. The 852-byte module, including its trailing newline, has SHA-256 `b95b0ce1fe929fd3dc05a0bad35b01f92f1b38d36fa448f7018b501ba4414f20`. After removing the module and one separating newline from both revisions, each remainder has SHA-256 `028861ebd8277c571c99c6e239850bcb88a6ebd150a3b1011be5eec31060ce40`. No lint was suppressed.

    cargo clippy --workspace --all-targets --locked --offline -- -D warnings
    cargo test --locked --offline --lib destination_version_tests

The targeted Clippy run passed. Unit-test lines from the corrected focused run:

    test project::destination_version_tests::known_older_and_unknown_versions_keep_their_classification ... ok
    test project::destination_version_tests::graded_versions_require_a_separate_new_folder ... ok
    test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 27 filtered out; finished in 0.00s
