use crate::{
    bridge_exchange::{SnapshotEncodeError, encode_projection},
    dispatch::projection_budget_for,
};
use solace_codec::decode::{DecodedEnvelope, decode_snapshot};
use solace_core::projection_budget::ProjectedTransactionSession;

const NESTED: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/round-trip-v1/known/nested-canonical.json");

// Independently framed from the accepted literal model, without calling
// the product writer: exact root/preorder, all typed fields and raw UTF-8.
const EXPECTED: &str = "5350533101000000720100000100000000000000190071612d636f6465632d726f756e64747269702d6e65737465641200736f6c6163652e7265766965772d636f7265010000001200636f72652d76616c69646174696f6e2d7631180075617832392d31372e302e302d64656661756c742d656763000000000000000003000000020047320200483102004731070000000200473200000200000002005033020047330000000000000000020050330100000000000500000041e2808b420200000000000000010000000104000000050000000202004733000001000000020050320000000000000000020050320100000000000f00000065cc8120f09f91a9e2808df09f92bb02000000000000000300000002040000000f00000003020048310202000000000800000052c3a973756dc3a90100000000000000030000000102004731000001000000020050310000000000000000020050310100000000000a0000006c696e650a225c656e6400000000";

fn expected() -> Vec<u8> {
    let (pairs, remainder) = EXPECTED.as_bytes().as_chunks::<2>();
    assert!(remainder.is_empty());
    pairs
        .iter()
        .map(|s| u8::from_str_radix(std::str::from_utf8(s).unwrap(), 16).unwrap())
        .collect()
}
fn session() -> ProjectedTransactionSession {
    let DecodedEnvelope::Editable(document) = decode_snapshot(NESTED).unwrap() else {
        panic!("accepted known fixture")
    };
    let snapshot = document.into_snapshot();
    let budget = projection_budget_for(&snapshot).unwrap();
    ProjectedTransactionSession::new(snapshot, budget).unwrap()
}

#[test]
fn exact_complete_projection_of_actual_committed_view() {
    let session = session();
    let actual = session.revisioned_snapshot();
    let charge = session.projection_bytes();
    assert_eq!(charge, 370);
    assert_eq!(encode_projection(&actual, 1, charge).unwrap(), expected());
    let before = session.context();
    let captured = session.revisioned_snapshot();
    assert!(before.same_lineage(captured.context()));
    assert_eq!(before.base_revision, captured.revision());
}

#[test]
fn complete_projection_refuses_inconsistent_cached_extent_and_invalid_stamp() {
    let session = session();
    let actual = session.revisioned_snapshot();
    for charge in [0, 369, 371] {
        assert_eq!(
            encode_projection(&actual, 1, charge),
            Err(SnapshotEncodeError::InconsistentProjection)
        );
    }
    assert_eq!(
        encode_projection(&actual, 0, session.projection_bytes()),
        Err(SnapshotEncodeError::InconsistentProjection)
    );
}
