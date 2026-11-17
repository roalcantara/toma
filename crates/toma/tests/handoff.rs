//! Unit/integration tests for hand-off serialization.

use tempfile::NamedTempFile;

use toma::handoff::{HandOff, Outcome};

#[test]
fn handoff_round_trips() {
    let file = NamedTempFile::new().expect("create temp file");
    let original = HandOff {
        outcome: Outcome::Sealed,
        buffer: "a b".to_owned(),
        role: "smol".to_owned(),
        model: "deepseek/deepseek-v4-flash".to_owned(),
    };

    original.write_to(file.path()).expect("write handoff");
    let loaded = HandOff::read_from(file.path()).expect("read handoff");
    assert_eq!(loaded, original);
}
