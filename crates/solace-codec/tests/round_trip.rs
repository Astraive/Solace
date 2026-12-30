//! Independent CODEC-009 canonical round-trip and semantic witnesses.
#[path = "round_trip/known.rs"]
mod known;
#[path = "round_trip/opaque.rs"]
mod opaque;

// Independent exact byte comparison for all known canonical outputs and
// deliberate changed expected bytes. No product serialization alternative.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ByteMismatch {
    offset: usize,
    actual: Option<u8>,
    expected: Option<u8>,
}
fn compare_literal(actual: &[u8], expected: &[u8]) -> Result<(), ByteMismatch> {
    if let Some(offset) = actual.iter().zip(expected).position(|(a, b)| a != b) {
        return Err(ByteMismatch {
            offset,
            actual: Some(actual[offset]),
            expected: Some(expected[offset]),
        });
    }
    if actual.len() != expected.len() {
        let offset = actual.len().min(expected.len());
        return Err(ByteMismatch {
            offset,
            actual: actual.get(offset).copied(),
            expected: expected.get(offset).copied(),
        });
    }
    Ok(())
}

#[test]
fn literal_comparison_never_accepts_truncated_or_extended_expected_bytes() {
    assert_eq!(compare_literal(b"a", b"a"), Ok(()));
    assert_eq!(
        compare_literal(b"abc", b"ab"),
        Err(ByteMismatch {
            offset: 2,
            actual: Some(b'c'),
            expected: None
        })
    );
    assert_eq!(
        compare_literal(b"ab", b"abc"),
        Err(ByteMismatch {
            offset: 2,
            actual: None,
            expected: Some(b'c')
        })
    );
}
