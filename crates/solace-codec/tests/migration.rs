//! Public production build: no synthetic route or historical Solace version.
use solace_codec::{
    decode::{DecodedEnvelope, decode_snapshot},
    decode_error::DecodeError,
    migration::{CURRENT_IDENTITY, MigrationIdentity, migration_routes, registered_migration},
};

const SYNTHETIC: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/migration-v1/source-synthetic-v0.json");
const CURRENT: &[u8] = include_bytes!("../../../tests/fixtures/codec/migration-v1/target-v1.json");
const REAL_ZERO: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/migration-v1/real-version-0.json");
const REAL_NEWER: &[u8] =
    include_bytes!("../../../tests/fixtures/codec/migration-v1/real-version-2.json");

fn rejected(source: &[u8], expected: &str) {
    let original = source.to_vec();
    let Err(DecodeError::Rejected(diagnostic)) = decode_snapshot(source) else {
        panic!("production decoder must refuse noncurrent identity");
    };
    assert_eq!(diagnostic.reason(), expected);
    assert_eq!(source, original);
}

#[test]
fn production_registry_is_empty_and_real_history_stays_unsupported() {
    assert!(migration_routes().is_empty());
    for source in [
        MigrationIdentity {
            format_version: 0,
            ..CURRENT_IDENTITY
        },
        MigrationIdentity {
            format_version: 2,
            ..CURRENT_IDENTITY
        },
        MigrationIdentity {
            format: "solace.synthetic-migration-fixture",
            format_version: 0,
            ..CURRENT_IDENTITY
        },
        CURRENT_IDENTITY,
    ] {
        assert!(registered_migration(&source, &CURRENT_IDENTITY).is_none());
    }
    rejected(REAL_ZERO, "unsupported-format-version");
    rejected(REAL_NEWER, "unsupported-format-version");
    rejected(SYNTHETIC, "unsupported-format");
    let DecodedEnvelope::Editable(current) = decode_snapshot(CURRENT).unwrap() else {
        panic!("actual current portable envelope remains editable");
    };
    assert_eq!(current.source_bytes(), CURRENT);
    assert_eq!(
        current.snapshot().model().document_id().as_str(),
        "doc-migration-test"
    );
}

#[test]
fn candidate_digest_uses_independent_known_sha256_answers() {
    use sha2::{Digest, Sha256};
    fn hexadecimal(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }
    assert_eq!(
        hexadecimal(&Sha256::digest(b"")),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        hexadecimal(&Sha256::digest(b"abc")),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        hexadecimal(&Sha256::digest(SYNTHETIC)),
        "15e2ce96c23cda7f1a4f206e00c03e628385e18a1d439822a2ff0332a396bb41"
    );
    assert_eq!(
        hexadecimal(&Sha256::digest(CURRENT)),
        "6bbb5f17f8a875fbfdff539934f30691d8a33e90a8a0eb717756ab853f204410"
    );
}
