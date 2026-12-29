//! Private independent response literals from actual accepted native semantics.
//! No product writer generated expected bytes. No browser or #132 acceptance inferred.
use solace_codec::decode::{DecodedEnvelope, decode_snapshot};
use solace_core::{
    Revision, projection_budget::ProjectedTransactionSession, public_errors::PublicError,
};
use solace_wasm::{
    bridge_patches::encode_compact,
    dispatch::{DispatchError, execute_dispatch, projection_budget_for},
};
use std::sync::Arc;
const A: &[u8] = include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/a.json");
fn open() -> ProjectedTransactionSession {
    let DecodedEnvelope::Editable(doc) = decode_snapshot(A).unwrap() else {
        panic!("accepted known fixture")
    };
    let s = doc.into_snapshot();
    let b = projection_budget_for(&s).unwrap();
    ProjectedTransactionSession::new(s, b).unwrap()
}
macro_rules! case {
    ($name:literal,$len:literal) => {
        (
            $name,
            include_bytes!(concat!("independent_selection_fixtures/", $name, ".bin")).as_slice(),
            include_bytes!(concat!(
                "independent_selection_fixtures/expected-scp1/",
                $name,
                ".scp1"
            ))
            .as_slice(),
            $len,
        )
    };
}
#[test]
fn actual_native_compact_exact_independent_selection_literals() {
    for (name, command, expected, length) in [
        case!("nochange-backward", 183),
        case!("delete-ancestor", 207),
        case!("delete-both", 186),
        case!("delete-direct", 199),
        case!("combine-before", 212),
        case!("combine-after", 212),
        case!("split-specialized", 235),
    ] {
        let mut s = open();
        let context = s.context();
        let actual = execute_dispatch(&mut s, context, 1, command).unwrap();
        let encoded = encode_compact(&actual, 1).unwrap();
        assert_eq!(expected.len(), length, "{name}: independent length");
        assert_eq!(encoded.len(), length, "{name}: actual length");
        assert_eq!(encoded, expected, "{name}: exact ordered response");
    }
}
#[test]
fn conflicting_affinity_never_produces_an_actual_outcome_or_patch() {
    let mut s = open();
    let prior = s.revisioned_snapshot();
    let charge = s.projection_bytes();
    let context = s.context();
    let Err(DispatchError::Core(PublicError::Rejected(d))) = execute_dispatch(
        &mut s,
        context,
        1,
        include_bytes!("independent_selection_fixtures/combine-adjust.bin"),
    ) else {
        panic!("actual typed rejection; no accepted outcome to encode")
    };
    assert_eq!(
        (d.class(), d.reason(), d.profile(), d.operation_index()),
        (
            "invalid-range",
            "conflicting-affinity",
            "core-validation-v1",
            None
        )
    );
    assert_eq!(s.context().base_revision, Revision::initial());
    assert_eq!(s.projection_bytes(), charge);
    assert!(Arc::ptr_eq(prior.view(), s.revisioned_snapshot().view()));
}
