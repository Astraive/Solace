//! Actual native ownership/isolation checks; browser artifact qualification is separate.
use solace_wasm::{
    build_and_load::BootstrapError,
    handles::{HandleError, HandleRegistry},
};

const A: &[u8] = include_bytes!("../../../tests/fixtures/wasm/handles-v1/A-ink.json");
const B: &[u8] = include_bytes!("../../../tests/fixtures/wasm/handles-v1/B-sun.json");
const C: &[u8] = include_bytes!("../../../tests/fixtures/wasm/handles-v1/C-new.json");
const INVALID: &[u8] =
    include_bytes!("../../../tests/fixtures/wasm/handles-v1/failed-open-dangling.json");

#[test]
fn two_actual_same_lexical_sessions_and_reused_slot_have_distinct_lineages() {
    let mut registry = HandleRegistry::new();
    let a = registry.open_known_portable(A).unwrap();
    let b = registry.open_known_portable(B).unwrap();
    let ca = registry.context(&a).unwrap();
    let cb = registry.context(&b).unwrap();
    assert_eq!(ca.document_id, cb.document_id);
    assert_eq!(ca.base_revision, cb.base_revision);
    assert!(!ca.same_lineage(&cb));
    let historical = registry.document(&a).unwrap().text("P1").unwrap();
    assert_eq!(historical, "ink");
    assert_eq!(registry.document(&b).unwrap().text("P1").unwrap(), "sun");
    assert_eq!(registry.live_count(), 2);
    registry.close(&a).unwrap();
    assert_eq!(registry.live_count(), 1);
    assert!(matches!(
        registry.document(&a),
        Err(HandleError::InvalidHandle)
    ));
    assert_eq!(registry.close(&a), Err(HandleError::InvalidHandle));
    assert_eq!(registry.document(&b).unwrap().text("P1").unwrap(), "sun");
    assert!(registry.context(&b).unwrap().same_lineage(&cb));
    assert_eq!(
        registry.context(&b).unwrap().base_revision,
        cb.base_revision
    );
    let c = registry.open_known_portable(C).unwrap();
    let cc = registry.context(&c).unwrap();
    assert_eq!(cc.document_id, ca.document_id);
    assert!(!cc.same_lineage(&ca) && !cc.same_lineage(&cb));
    assert_eq!(registry.document(&c).unwrap().text("P1").unwrap(), "new");
    assert_eq!(registry.document(&b).unwrap().text("P1").unwrap(), "sun");
    assert!(matches!(
        registry.document(&a),
        Err(HandleError::InvalidHandle)
    ));
    assert_eq!(historical, "ink");
    assert_eq!(registry.live_count(), 2);
}

#[test]
fn foreign_registry_key_and_failed_open_cannot_modify_surviving_sessions() {
    let mut first = HandleRegistry::new();
    let mut second = HandleRegistry::new();
    let a = first.open_known_portable(A).unwrap();
    let b = second.open_known_portable(B).unwrap();
    assert_eq!(
        first.context(&a).unwrap().document_id,
        second.context(&b).unwrap().document_id
    );
    assert!(matches!(
        second.document(&a),
        Err(HandleError::InvalidHandle)
    ));
    assert_eq!(second.close(&a), Err(HandleError::InvalidHandle));
    assert!(matches!(
        first.document(&b),
        Err(HandleError::InvalidHandle)
    ));
    assert!(matches!(
        first.open_known_portable(INVALID),
        Err(HandleError::Open(BootstrapError::PortableRejected(_)))
    ));
    assert_eq!(first.live_count(), 1);
    assert_eq!(second.live_count(), 1);
    assert_eq!(first.document(&a).unwrap().text("P1").unwrap(), "ink");
    assert_eq!(second.document(&b).unwrap().text("P1").unwrap(), "sun");
    first.teardown().unwrap();
    assert_eq!(first.live_count(), 0);
    assert_eq!(first.teardown(), Err(HandleError::InvalidHandle));
    assert!(matches!(
        first.document(&a),
        Err(HandleError::InvalidHandle)
    ));
    assert!(matches!(
        first.open_known_portable(C),
        Err(HandleError::InvalidHandle)
    ));
    assert_eq!(second.document(&b).unwrap().text("P1").unwrap(), "sun");
}

#[test]
fn actual_sixteen_slot_bound_precedes_decode_and_one_close_releases_one_slot() {
    const CASES: [&[u8]; 16] = [
        include_bytes!("../../../tests/fixtures/wasm/handles-v1/capacity-00.json"),
        include_bytes!("../../../tests/fixtures/wasm/handles-v1/capacity-01.json"),
        include_bytes!("../../../tests/fixtures/wasm/handles-v1/capacity-02.json"),
        include_bytes!("../../../tests/fixtures/wasm/handles-v1/capacity-03.json"),
        include_bytes!("../../../tests/fixtures/wasm/handles-v1/capacity-04.json"),
        include_bytes!("../../../tests/fixtures/wasm/handles-v1/capacity-05.json"),
        include_bytes!("../../../tests/fixtures/wasm/handles-v1/capacity-06.json"),
        include_bytes!("../../../tests/fixtures/wasm/handles-v1/capacity-07.json"),
        include_bytes!("../../../tests/fixtures/wasm/handles-v1/capacity-08.json"),
        include_bytes!("../../../tests/fixtures/wasm/handles-v1/capacity-09.json"),
        include_bytes!("../../../tests/fixtures/wasm/handles-v1/capacity-10.json"),
        include_bytes!("../../../tests/fixtures/wasm/handles-v1/capacity-11.json"),
        include_bytes!("../../../tests/fixtures/wasm/handles-v1/capacity-12.json"),
        include_bytes!("../../../tests/fixtures/wasm/handles-v1/capacity-13.json"),
        include_bytes!("../../../tests/fixtures/wasm/handles-v1/capacity-14.json"),
        include_bytes!("../../../tests/fixtures/wasm/handles-v1/capacity-15.json"),
    ];
    let mut r = HandleRegistry::new();
    let keys: Vec<_> = CASES
        .iter()
        .map(|source| r.open_known_portable(source).unwrap())
        .collect();
    assert_eq!(r.live_count(), 16);
    for (i, key) in keys.iter().enumerate() {
        assert_eq!(
            r.document(key).unwrap().text("P1").unwrap(),
            format!("slot-{i:02}")
        );
    }
    assert!(matches!(
        r.open_known_portable(INVALID),
        Err(HandleError::LiveLimit)
    ));
    assert!(matches!(
        r.open_known_portable(A),
        Err(HandleError::LiveLimit)
    ));
    assert_eq!(r.live_count(), 16);
    r.close(&keys[7]).unwrap();
    assert_eq!(r.live_count(), 15);
    let next = r.open_known_portable(C).unwrap();
    assert_eq!(r.live_count(), 16);
    assert!(matches!(
        r.document(&keys[7]),
        Err(HandleError::InvalidHandle)
    ));
    assert_eq!(r.document(&next).unwrap().text("P1").unwrap(), "new");
    for (i, key) in keys.iter().enumerate().filter(|(i, _)| *i != 7) {
        assert_eq!(
            r.document(key).unwrap().text("P1").unwrap(),
            format!("slot-{i:02}")
        );
    }
    r.teardown().unwrap();
    assert_eq!(r.live_count(), 0);
    assert!(matches!(r.document(&next), Err(HandleError::InvalidHandle)));
}
