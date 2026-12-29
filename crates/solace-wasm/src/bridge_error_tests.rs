//! Native tests exercise actual typed owner outcomes and the same encoder
//! used by generated exports. Pure local calibration is not a browser result.
use crate::{
    bridge_errors::{encode_bootstrap, encode_dispatch, encode_handle},
    build_and_load::BootstrapDocument,
    dispatch::{BULK_BYTES, DispatchError},
    handles::{DispatchHandleError, HandleError, HandleRegistry},
};
use solace_core::{
    Revision, projection_budget::ProjectionAdmissionError, transactions::TransactionOutcome,
};

const A: &[u8] = include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/a.json");
const B: &[u8] = include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/b.json");
const MIX: &[u8] = include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/mixed-command.bin");
const LATE: &[u8] =
    include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/late-invalid-command.bin");
const COUNT: &[u8] =
    include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/over-count-command.bin");
const NO_CHANGE: &[u8] =
    include_bytes!("../../../tests/fixtures/wasm/dispatch-v1/no-change-command.bin");

fn exact(actual: String, expected: &str) {
    // Matching the independently specified complete private frame rules out
    // dropping a required typed field or appending arbitrary source details.
    assert_eq!(actual, expected);
    assert!(actual.len() <= 1024);
}

#[test]
fn actual_portable_version_refusal_keeps_codec_profile_and_live_owner() {
    // Original synthetic known A, independent one-byte formatVersion change.
    // No unrelated data, missing field, or model conversion.
    let original = std::str::from_utf8(A).unwrap();
    assert_eq!(original.matches("\"formatVersion\":1").count(), 1);
    let newer = original.replace("\"formatVersion\":1", "\"formatVersion\":2");
    assert_eq!(newer.len(), A.len());
    assert_eq!(
        newer
            .as_bytes()
            .iter()
            .zip(A)
            .filter(|(x, y)| x != y)
            .count(),
        1
    );
    let error = BootstrapDocument::open_known_portable(newer.as_bytes())
        .err()
        .expect("actual newer unsupported portable version");
    exact(
        encode_bootstrap(error),
        "portable-rejected|schema-mismatch|unsupported-format-version|portable-format-v1",
    );

    let mut registry = HandleRegistry::new();
    let survivor = registry.open_dispatch_known_portable(B).unwrap();
    let before = registry.context_control(&survivor).unwrap();
    let error = registry
        .open_dispatch_known_portable(newer.as_bytes())
        .err()
        .expect("actual unsupported projected open");
    exact(
        encode_dispatch(error),
        "portable-rejected|schema-mismatch|unsupported-format-version|portable-format-v1",
    );
    assert_eq!(registry.live_count(), 1);
    assert_eq!(registry.context_control(&survivor).unwrap(), before);
    assert_eq!(
        registry.document(&survivor).unwrap().text("P1").unwrap(),
        "sun"
    );
    assert_eq!(
        registry.context(&survivor).unwrap().base_revision,
        Revision::initial()
    );
}

#[test]
fn actual_dispatch_core_wire_and_stale_have_distinct_exact_typed_codes() {
    let mut registry = HandleRegistry::new();
    let a = registry.open_dispatch_known_portable(A).unwrap();
    let b = registry.open_dispatch_known_portable(B).unwrap();
    let receipt = registry.dispatch(&a, &a, MIX).unwrap();
    assert!(matches!(
        receipt.outcome().transaction(),
        TransactionOutcome::Changed(_)
    ));
    let before = registry.context_control(&a).unwrap();
    let other_before = registry.context_control(&b).unwrap();
    assert_eq!(
        registry
            .context(&a)
            .unwrap()
            .base_revision
            .bridge_v1_bytes(),
        1u64.to_le_bytes()
    );

    for (frame, expected) in [
        (
            LATE,
            "dispatch-rejected|core|invalid-range|not-scalar-boundary|core-validation-v1|1||",
        ),
        (
            MIX,
            "dispatch-rejected|core|stale-revision|base-revision-mismatch|core-validation-v1|||",
        ),
        (
            COUNT,
            "dispatch-rejected|wire|quota-rejected|limit-exceeded|core-validation-v1||batch-operations|1024",
        ),
        (
            b"".as_slice(),
            "dispatch-rejected|wire|malformed-data|invalid-field-shape|wasm-bridge-v1|||",
        ),
    ] {
        let error = registry
            .dispatch(&a, &a, frame)
            .err()
            .expect("actual refusal");
        exact(encode_dispatch(error), expected);
        assert_eq!(registry.context_control(&a).unwrap(), before);
        assert_eq!(registry.context_control(&b).unwrap(), other_before);
        assert_eq!(registry.live_count(), 2);
    }

    assert!(matches!(
        registry
            .dispatch(&a, &a, NO_CHANGE)
            .unwrap()
            .outcome()
            .transaction(),
        TransactionOutcome::NoChange { .. }
    ));
    assert_eq!(registry.context_control(&a).unwrap(), before);
    assert_eq!(
        registry.document(&a).unwrap().text("P1").unwrap(),
        "Ae\u{301}🙂!"
    );
    assert_eq!(registry.document(&b).unwrap().text("P1").unwrap(), "sun");
    assert_eq!(
        registry.context(&b).unwrap().base_revision,
        Revision::initial()
    );
}

#[test]
fn normal_disposal_uses_same_bounded_invalid_handle_code_and_never_retargets() {
    let mut registry = HandleRegistry::new();
    let a = registry.open_dispatch_known_portable(A).unwrap();
    let survivor = registry.open_dispatch_known_portable(B).unwrap();
    let before = registry.context_control(&survivor).unwrap();
    registry.close(&a).unwrap();

    exact(
        encode_handle(registry.check_handle(&a).err().unwrap()),
        "invalid-handle",
    );
    exact(
        encode_dispatch(registry.dispatch(&a, &a, MIX).err().unwrap()),
        "invalid-handle",
    );
    let fresh = registry.open_dispatch_known_portable(A).unwrap();
    assert_eq!(registry.dispatch_context(&fresh).unwrap().stamp(), 3);
    assert_eq!(
        registry.context(&fresh).unwrap().base_revision,
        Revision::initial()
    );
    assert_eq!(registry.context_control(&survivor).unwrap(), before);
    assert_eq!(
        registry.document(&survivor).unwrap().text("P1").unwrap(),
        "sun"
    );
    registry.teardown().unwrap();
    assert_eq!(registry.live_count(), 0);
}

#[test]
fn pure_typed_projection_calibration_preserves_distinct_bridge_phase() {
    // No synthetic engine or attempted product resource exhaustion: this is
    // the finite typed boundary representation only.
    exact(
        encode_dispatch(DispatchHandleError::Dispatch(DispatchError::Projection(
            ProjectionAdmissionError::LimitExceeded {
                maximum: BULK_BYTES,
            },
        ))),
        "dispatch-rejected|projection|quota-rejected|limit-exceeded|wasm-bridge-v1||bridge-bulk-bytes|134217728",
    );
    exact(
        encode_dispatch(DispatchHandleError::Dispatch(DispatchError::Projection(
            ProjectionAdmissionError::LimitExceeded {
                maximum: BULK_BYTES - 1,
            },
        ))),
        "dispatch-not-committed|",
    );
    exact(
        encode_dispatch(DispatchHandleError::Dispatch(DispatchError::Projection(
            ProjectionAdmissionError::UnsupportedProjection,
        ))),
        "dispatch-rejected|projection|schema-mismatch|unsupported-bridge-projection|wasm-bridge-v1|||",
    );
}

#[test]
fn local_typed_internal_sentinel_is_not_a_validation_or_false_success() {
    // Deliberate local pure typed values, not fault injection into a real
    // session or generated browser export.
    exact(
        encode_dispatch(DispatchHandleError::NotCommitted),
        "dispatch-not-committed|",
    );
    exact(
        encode_dispatch(DispatchHandleError::OutcomeUncertain),
        "dispatch-outcome-uncertain",
    );
    exact(
        encode_bootstrap(crate::build_and_load::BootstrapError::Internal),
        "internal-bootstrap",
    );
    exact(
        encode_handle(HandleError::GenerationExhausted),
        "handle-generation-exhausted",
    );
    exact(encode_handle(HandleError::LiveLimit), "live-handle-limit");
}

#[test]
fn actual_codec_identity_quota_retains_exact_named_limit_without_source_id() {
    let original = std::str::from_utf8(A).unwrap();
    assert_eq!(original.matches("qa-wasm-dispatch-v1").count(), 1);
    // Ordinary synthetic identity at the documented portable input maximum.
    let at = original.replace("qa-wasm-dispatch-v1", &"q".repeat(256));
    let admitted = BootstrapDocument::open_known_portable(at.as_bytes()).unwrap();
    assert_eq!(admitted.document_id().len(), 256);
    let above = original.replace("qa-wasm-dispatch-v1", &"q".repeat(257));
    let actual = BootstrapDocument::open_known_portable(above.as_bytes())
        .err()
        .expect("actual portable identity quota");
    exact(
        encode_bootstrap(actual),
        "portable-rejected|quota-rejected|limit-exceeded|portable-format-v1|portable-identity-bytes|256",
    );
}
