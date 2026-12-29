//! Resource boundary witness for the actual 16 MiB compact reply cap.
//! Run in optimized native profile: two original dense marked inserts.
//! Does not establish arbitrary device capacity or latency.
#![cfg(not(debug_assertions))]
use solace_core::transactions::TransactionOutcome;
use solace_wasm::handles::HandleRegistry;

const EMPTY: &[u8] = br#"{"blocks":[],"documentId":"doc-patch-cap","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":[],"schema":{"id":"solace.review-core","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"#;
fn ident(v: &mut Vec<u8>, value: &str) {
    v.extend_from_slice(&u16::try_from(value.len()).unwrap().to_le_bytes());
    v.extend_from_slice(value.as_bytes());
}
fn insert(v: &mut Vec<u8>, index: u32, id: &str, text: u32, runs: u32) {
    v.push(1);
    let at = v.len();
    v.extend_from_slice(&0u32.to_le_bytes());
    let start = v.len();
    v.push(0); // virtual root
    v.extend_from_slice(&index.to_le_bytes());
    ident(v, id);
    v.extend([1, 0]); // paragraph, no heading property
    v.extend_from_slice(&text.to_le_bytes());
    v.resize(v.len() + text as usize, b'a');
    v.extend_from_slice(&runs.to_le_bytes());
    for i in 0..runs {
        v.extend_from_slice(&i.to_le_bytes());
        v.extend_from_slice(&(i + 1).to_le_bytes());
        v.push(1 + (i % 2) as u8); // original alternating one-byte canonical runs
    }
    let n = u32::try_from(v.len() - start).unwrap();
    v[at..at + 4].copy_from_slice(&n.to_le_bytes());
}
fn command(extra: u32) -> Vec<u8> {
    let mut out = b"SDP1".to_vec();
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&1u64.to_le_bytes());
    ident(&mut out, "doc-patch-cap");
    ident(&mut out, "solace.review-core");
    out.extend_from_slice(&1u32.to_le_bytes());
    ident(&mut out, "core-validation-v1");
    ident(&mut out, "uax29-17.0.0-default-egc");
    out.extend_from_slice(&0u64.to_le_bytes());
    out.extend([0, 0]); // Command, Unrequested
    out.extend_from_slice(&2u16.to_le_bytes());
    insert(&mut out, 0, "pA", 1_048_576, 1_048_576);
    insert(&mut out, 1, "pB", 1_048_552 + extra, 582_524);
    let n = u32::try_from(out.len()).unwrap();
    out[8..12].copy_from_slice(&n.to_le_bytes());
    out
}

#[test]
fn actual_dense_exact_delta_limit_and_accepted_recovery_one_byte_more() {
    // Independent field arithmetic: fixed envelope+two records 188,
    // exact text lengths and actual canonical run counts ×9.
    assert_eq!(
        188 + 1_048_576 + 1_048_552 + 9 * (1_048_576 + 582_524),
        16_777_216
    );
    for extra in [0, 1] {
        let mut registry = HandleRegistry::new();
        let key = registry.open_dispatch_known_portable(EMPTY).unwrap();
        let command = command(extra);
        let command_bytes = command.len();
        let accepted = registry.dispatch(&key, &key, &command).unwrap();
        drop(command);
        let TransactionOutcome::Changed(transition) = accepted.outcome().transaction() else {
            panic!("both actual dense inserts committed atomically")
        };
        let change = transition.change_set().unwrap();
        assert_eq!(change.records().count(), 2);
        assert_eq!(
            change
                .affected_block_ids()
                .iter()
                .map(|id| id.as_str())
                .collect::<Vec<_>>(),
            ["pA", "pB"]
        );
        assert!(change.root_list_changed());
        assert_eq!(transition.revision().bridge_v1_bytes(), 1u64.to_le_bytes());
        let output = accepted.into_compact_bytes().unwrap();
        if extra == 0 {
            assert_eq!(&output[..4], b"SCP1");
            assert_eq!(output.len(), 16_777_216);
            assert_eq!(
                u32::from_le_bytes(output[8..12].try_into().unwrap()),
                16_777_216
            );
        } else {
            assert_eq!(&output[..6], b"SCR1\x01\x01");
            assert!(output.len() <= 4096);
            assert_eq!(output.last(), Some(&1));
            assert_eq!(
                &output[output.len() - 9..output.len() - 1],
                &1u64.to_le_bytes()
            );
        }
        let doc = registry.document(&key).unwrap();
        assert_eq!(doc.root_count(), 2);
        assert_eq!(doc.root_id(0).unwrap(), "pA");
        assert_eq!(doc.root_id(1).unwrap(), "pB");
        assert_eq!(doc.text("pA").unwrap().len(), 1_048_576);
        assert_eq!(doc.text("pB").unwrap().len(), 1_048_552 + extra as usize);
        assert_eq!(doc.mark_run_count("pA").unwrap(), 1_048_576);
        assert_eq!(doc.mark_run_count("pB").unwrap(), 582_524);
        assert_eq!(registry.live_count(), 1);
        assert_eq!(
            registry
                .context(&key)
                .unwrap()
                .base_revision
                .bridge_v1_bytes(),
            1u64.to_le_bytes()
        );
        registry.close(&key).unwrap();
        assert_eq!(registry.live_count(), 0);
        println!(
            "actual case extra={extra} commandBytes={command_bytes} responseBytes={} actualAcceptedRevision=1 liveAfterClose=0",
            output.len()
        );
    }
}
