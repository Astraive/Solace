//! Actual feature-only original synthetic trace, on native target.
//! The browser uses the same sealed owning runner in a distinct artifact.
#![cfg(feature = "parity-verification")]
#[test]
fn sealed_fixture_emits_complete_actual_reference_steps() {
    let actual = solace_wasm::parity::run_sealed_fixture().unwrap();
    assert!(actual.len() <= 1_048_576);
    let observed = std::str::from_utf8(&actual).unwrap();
    assert_eq!(observed.matches("\"before\":").count(), 21);
    assert_eq!(observed.matches("\"after\":").count(), 21);
    assert_eq!(observed.matches("\"kind\":\"replay\"").count(), 7);
    assert_eq!(observed.matches("\"kind\":\"rejected\"").count(), 4);
    assert_eq!(observed.matches("\"kind\":\"empty-history\"").count(), 2);
    assert!(observed.contains(r#""exchange":{"#));
    assert!(observed.contains(r#""freshDistinctLineage":true"#));
    assert!(observed.contains(r#""badAcceptDiagnostic":"invalid-transfer""#));
    println!("PARITY_ACTUAL_V1 {observed}");
}
