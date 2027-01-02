//! CODEC-012 test-first: one explicit trusted host NOTICE-DATA-1 parser,
//! one reviewed mapping into the actual ordinary bound schema. The separate
//! active owner is never passed to conversion. No custom live block or publish.
//! Expected-only independent bank: 67757B SHA-256
//! 5620568813f1562d0fce27479556224947bb490b96e199056559ee3cc31e60ba.
use sha2::{Digest, Sha256};
use solace_codec::{
    codec_registry::{
        Approval, CodecDescriptor, CodecEntry, CodecKey, CodecRegistry, CodecRegistryError,
        CodecTarget, LossCode, PreparedConversion, ReviewedMapping, SourceRecord, SupportState,
        TargetDraft,
    },
    decode::{DecodedEnvelope, decode_snapshot},
    encode::{EncodeTarget, encode_snapshot},
};
use solace_core::{
    Revision,
    block_schema::{
        BlockRule, BoundSchema, CORE_VALIDATION_PROFILE, DocumentAdmissionError, FieldRule,
        PropertyRecord, PropertyRule, PropertyValue, SchemaBlockInput, SchemaBoundSnapshot,
        SchemaDefinition, SchemaError, SchemaIdentity, SchemaRegistry,
    },
    model::{BlockId, BlockProperties, BlockType, DocumentId},
    rich_text::{Mark, MarkSpan, RichText},
    transactions::{Operation, TransactionBatch, TransactionOutcome, TransactionSession},
};
use std::{cell::Cell, sync::Arc};

const BANK: &[u8] = include_bytes!("fixtures/codec-registry-v1.json");
const ENCODING: &str = "utf8-notice-record-v1";

struct Positive {
    fields: &'static [(&'static str, &'static str)],
    charge: usize,
    text: &'static str,
    canonical: &'static [u8],
    bytes: usize,
    sha: &'static str,
    losses: &'static [LossCode],
}
struct Fixture {
    name: &'static str,
    raw: &'static [u8],
    bytes: usize,
    sha: &'static str,
    positive: Option<Positive>,
}

const FIXTURES: &[Fixture] = &[
    Fixture { name: "warningCompact", raw: "NOTICE-DATA-1\ndocument=codec-registry-example\nblock=N1\nkind=warning\nbody=Inspect <note> & é🙂\nlayoutHint=compact\n".as_bytes(), bytes: 116, sha: "76babae85607b2acb9d216782d4ca8fdb8ae5ab03c87374db1ad0fcc571b42b6", positive: Some(Positive { fields: &[("kind", "warning"), ("body", "Inspect <note> & é🙂"), ("layoutHint", "compact")], charge: 62, text: "Warning: Inspect <note> & é🙂", canonical: "{\"blocks\":[{\"blockId\":\"N1\",\"childIds\":[],\"markRuns\":[],\"properties\":{},\"text\":\"Warning: Inspect <note> & é🙂\",\"type\":\"paragraph\"}],\"documentId\":\"codec-registry-example\",\"encoding\":\"utf8-json\",\"format\":\"solace.document\",\"formatVersion\":1,\"optionalFeatures\":[],\"requiredFeatures\":[],\"rootChildIds\":[\"N1\"],\"schema\":{\"id\":\"solace.review-core\",\"version\":1},\"segmentationProfile\":\"uax29-17.0.0-default-egc\",\"validationProfile\":\"core-validation-v1\"}".as_bytes(), bytes: 445, sha: "b79b3d2a6f51d9d26c37ba8314cd1a860d6b3e36cd45ddab4acc3ea8ce767141", losses: &[LossCode::CustomKindNormalized, LossCode::LayoutHintOmitted] }) },
    Fixture { name: "warningAbsent", raw: "NOTICE-DATA-1\ndocument=codec-registry-example\nblock=N1\nkind=warning\nbody=Inspect <note> & é🙂\n".as_bytes(), bytes: 97, sha: "df839e51c549ed66a1f065dd7546300d38bf037b6532890268e6f652472da324", positive: Some(Positive { fields: &[("kind", "warning"), ("body", "Inspect <note> & é🙂")], charge: 43, text: "Warning: Inspect <note> & é🙂", canonical: "{\"blocks\":[{\"blockId\":\"N1\",\"childIds\":[],\"markRuns\":[],\"properties\":{},\"text\":\"Warning: Inspect <note> & é🙂\",\"type\":\"paragraph\"}],\"documentId\":\"codec-registry-example\",\"encoding\":\"utf8-json\",\"format\":\"solace.document\",\"formatVersion\":1,\"optionalFeatures\":[],\"requiredFeatures\":[],\"rootChildIds\":[\"N1\"],\"schema\":{\"id\":\"solace.review-core\",\"version\":1},\"segmentationProfile\":\"uax29-17.0.0-default-egc\",\"validationProfile\":\"core-validation-v1\"}".as_bytes(), bytes: 445, sha: "b79b3d2a6f51d9d26c37ba8314cd1a860d6b3e36cd45ddab4acc3ea8ce767141", losses: &[LossCode::CustomKindNormalized] }) },
    Fixture { name: "noteAbsent", raw: "NOTICE-DATA-1\ndocument=codec-registry-example\nblock=N1\nkind=note\nbody=Inspect <note> & é🙂\n".as_bytes(), bytes: 94, sha: "a246f5d8272930b4fae899010bc30653eba0705bf4f0d62a48f9efd0de714b4a", positive: Some(Positive { fields: &[("kind", "note"), ("body", "Inspect <note> & é🙂")], charge: 40, text: "Note: Inspect <note> & é🙂", canonical: "{\"blocks\":[{\"blockId\":\"N1\",\"childIds\":[],\"markRuns\":[],\"properties\":{},\"text\":\"Note: Inspect <note> & é🙂\",\"type\":\"paragraph\"}],\"documentId\":\"codec-registry-example\",\"encoding\":\"utf8-json\",\"format\":\"solace.document\",\"formatVersion\":1,\"optionalFeatures\":[],\"requiredFeatures\":[],\"rootChildIds\":[\"N1\"],\"schema\":{\"id\":\"solace.review-core\",\"version\":1},\"segmentationProfile\":\"uax29-17.0.0-default-egc\",\"validationProfile\":\"core-validation-v1\"}".as_bytes(), bytes: 442, sha: "63121d2d833fc78926374192f3e8582cf1aca2e5248e91fc00d56d5d3e083eb6", losses: &[LossCode::CustomKindNormalized] }) },
    Fixture { name: "warningWide", raw: "NOTICE-DATA-1\ndocument=codec-registry-example\nblock=N1\nkind=warning\nbody=Inspect <note> & é🙂\nlayoutHint=wide\n".as_bytes(), bytes: 113, sha: "a12dae592bbf50d4bb88b71cf43f1e121a0571f8719d4e63ae0cfacffeb45d24", positive: Some(Positive { fields: &[("kind", "warning"), ("body", "Inspect <note> & é🙂"), ("layoutHint", "wide")], charge: 59, text: "Warning: Inspect <note> & é🙂", canonical: "{\"blocks\":[{\"blockId\":\"N1\",\"childIds\":[],\"markRuns\":[],\"properties\":{},\"text\":\"Warning: Inspect <note> & é🙂\",\"type\":\"paragraph\"}],\"documentId\":\"codec-registry-example\",\"encoding\":\"utf8-json\",\"format\":\"solace.document\",\"formatVersion\":1,\"optionalFeatures\":[],\"requiredFeatures\":[],\"rootChildIds\":[\"N1\"],\"schema\":{\"id\":\"solace.review-core\",\"version\":1},\"segmentationProfile\":\"uax29-17.0.0-default-egc\",\"validationProfile\":\"core-validation-v1\"}".as_bytes(), bytes: 445, sha: "b79b3d2a6f51d9d26c37ba8314cd1a860d6b3e36cd45ddab4acc3ea8ce767141", losses: &[LossCode::CustomKindNormalized, LossCode::LayoutHintOmitted] }) },
    Fixture { name: "body256", raw: "NOTICE-DATA-1\ndocument=codec-registry-example\nblock=N1\nkind=warning\nbody=éééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé\nlayoutHint=compact\n".as_bytes(), bytes: 349, sha: "efe920b6dc514ce733d4ceb22ce88b86f33e99c93cb196c3ca7f9e87a72cdd4b", positive: Some(Positive { fields: &[("kind", "warning"), ("body", "éééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé"), ("layoutHint", "compact")], charge: 295, text: "Warning: éééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé", canonical: "{\"blocks\":[{\"blockId\":\"N1\",\"childIds\":[],\"markRuns\":[],\"properties\":{},\"text\":\"Warning: éééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé\",\"type\":\"paragraph\"}],\"documentId\":\"codec-registry-example\",\"encoding\":\"utf8-json\",\"format\":\"solace.document\",\"formatVersion\":1,\"optionalFeatures\":[],\"requiredFeatures\":[],\"rootChildIds\":[\"N1\"],\"schema\":{\"id\":\"solace.review-core\",\"version\":1},\"segmentationProfile\":\"uax29-17.0.0-default-egc\",\"validationProfile\":\"core-validation-v1\"}".as_bytes(), bytes: 678, sha: "2c5e49036a4a4fc11234f3fa66fe0a385ef8ed973bf9391e2f3477af183ebb7d", losses: &[LossCode::CustomKindNormalized, LossCode::LayoutHintOmitted] }) },
    Fixture { name: "malformedHeader", raw: "NOTICE-DATA-0\ndocument=codec-registry-example\nblock=N1\nkind=warning\nbody=Inspect <note> & é🙂\nlayoutHint=compact\n".as_bytes(), bytes: 116, sha: "49d6fd31bdc5a15bdd99a872015b168e7ca4a54496547c0ad66d47c5ef1340dd", positive: None },
    Fixture { name: "malformedMissingLine", raw: "NOTICE-DATA-1\ndocument=codec-registry-example\nblock=N1\nbody=Inspect <note> & é🙂\nlayoutHint=compact\n".as_bytes(), bytes: 103, sha: "45071061434a16dff999f79db36a1f7546f75323074eb55f35d7c6f9f5002b1d", positive: None },
    Fixture { name: "malformedDuplicate", raw: "NOTICE-DATA-1\ndocument=codec-registry-example\nblock=N1\nkind=warning\nkind=note\nbody=Inspect <note> & é🙂\nlayoutHint=compact\n".as_bytes(), bytes: 126, sha: "c7a835b6328928514ed0efb6b7c49c4ce608e2adc4aab92c5707626e67e57324", positive: None },
    Fixture { name: "malformedReordered", raw: "NOTICE-DATA-1\ndocument=codec-registry-example\nkind=warning\nblock=N1\nbody=Inspect <note> & é🙂\nlayoutHint=compact\n".as_bytes(), bytes: 116, sha: "f5c9fec38b8a331f862097e135fa5e46c6b196b0a761b1d102ecdaba6b10ed50", positive: None },
    Fixture { name: "malformedUnknown", raw: "NOTICE-DATA-1\ndocument=codec-registry-example\nblock=N1\nkind=warning\nbody=Inspect <note> & é🙂\nlayoutHint=compact\nscript=active\n".as_bytes(), bytes: 130, sha: "8738d8057e77e7ddf786d7dd8641c448deea1377162c5532eacf13e6d8b9c809", positive: None },
    Fixture { name: "malformedCRLF", raw: "NOTICE-DATA-1\r\ndocument=codec-registry-example\r\nblock=N1\r\nkind=warning\r\nbody=Inspect <note> & é🙂\r\nlayoutHint=compact\r\n".as_bytes(), bytes: 122, sha: "403174ab71426a9968581dfc4f062184c0905a0c5575fe3ede2f4dda74204fff", positive: None },
    Fixture { name: "malformedNoTerminalLF", raw: "NOTICE-DATA-1\ndocument=codec-registry-example\nblock=N1\nkind=warning\nbody=Inspect <note> & é🙂\nlayoutHint=compact".as_bytes(), bytes: 115, sha: "da2acab13ae1b65bb6104c3cf9f19cb997a5902f950e55e929a40592e4593e6f", positive: None },
    Fixture { name: "malformedExtraBlank", raw: "NOTICE-DATA-1\ndocument=codec-registry-example\nblock=N1\nkind=warning\nbody=Inspect <note> & é🙂\nlayoutHint=compact\n\n".as_bytes(), bytes: 117, sha: "649a1c8d2f23f09d0babd017cabb14480ad9b146f59af7f31e6ab0f02b62b3e1", positive: None },
    Fixture { name: "malformedEmpty", raw: "".as_bytes(), bytes: 0, sha: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855", positive: None },
    Fixture { name: "byteCapAt", raw: "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx".as_bytes(), bytes: 4096, sha: "a2e659dacb4691e887ac0139f8893d04764ee197d70fb73d3190d56113d18e3e", positive: None },
    Fixture { name: "byteCapOver", raw: "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx".as_bytes(), bytes: 4097, sha: "3e97197f4b8d46a893067c94ab15e195e3d97fb5f24eede5ef047b571240d92b", positive: None },
    Fixture { name: "invalidKind", raw: "NOTICE-DATA-1\ndocument=codec-registry-example\nblock=N1\nkind=WARNING\nbody=Inspect <note> & é🙂\nlayoutHint=compact\n".as_bytes(), bytes: 116, sha: "053309c8303b7a3dd9664d6cad03872bffac9ca80dee1173acd8b979cf9e0279", positive: None },
    Fixture { name: "unknownKind", raw: "NOTICE-DATA-1\ndocument=codec-registry-example\nblock=N1\nkind=critical\nbody=Inspect <note> & é🙂\nlayoutHint=compact\n".as_bytes(), bytes: 117, sha: "104fb0f5b436cd8bc6d83cdd707f93453c7965047e10d6469ca29262518a0056", positive: None },
    Fixture { name: "invalidLayout", raw: "NOTICE-DATA-1\ndocument=codec-registry-example\nblock=N1\nkind=warning\nbody=Inspect <note> & é🙂\nlayoutHint=unknown\n".as_bytes(), bytes: 116, sha: "c96a95a18adb7ba05333a516b468cb19c0237a47ba6030079a076375932254c4", positive: None },
    Fixture { name: "body257", raw: "NOTICE-DATA-1\ndocument=codec-registry-example\nblock=N1\nkind=warning\nbody=ééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééa\nlayoutHint=compact\n".as_bytes(), bytes: 350, sha: "b48ad0b74ffe857ada997fb3e6f83b0e41111f4ac6706c2a892070442cc8c2e2", positive: None },
    Fixture { name: "emptyBody", raw: "NOTICE-DATA-1\ndocument=codec-registry-example\nblock=N1\nkind=warning\nbody=\nlayoutHint=compact\n".as_bytes(), bytes: 93, sha: "71f038a8c85aff3eb9903edb97b81e57ebc2f9142b6791af5359f9ad4c987f8e", positive: None },
    Fixture { name: "invalidUtf8", raw: &[0xff], bytes: 1, sha: "a8100ae6aa1940d0b663bb31cd466142ebbdbd5187131b92d93818987832eb89", positive: None },
];
struct Case {
    id: &'static str,
    stage: &'static str,
    fixture: Option<&'static str>,
    reason: Option<CodecRegistryError>,
    parser: usize,
    converter: usize,
}
const CASES: &[Case] = &[
    Case {
        id: "registry-exact-eight",
        stage: "Registry",
        fixture: None,
        reason: None,
        parser: 0,
        converter: 0,
    },
    Case {
        id: "registry-nine",
        stage: "Registry",
        fixture: None,
        reason: Some(CodecRegistryError::RegistryLimit),
        parser: 0,
        converter: 0,
    },
    Case {
        id: "registry-duplicate-identical",
        stage: "Registry",
        fixture: None,
        reason: Some(CodecRegistryError::DuplicateDescriptor),
        parser: 0,
        converter: 0,
    },
    Case {
        id: "registry-duplicate-conflicting-support",
        stage: "Registry",
        fixture: None,
        reason: Some(CodecRegistryError::DuplicateDescriptor),
        parser: 0,
        converter: 0,
    },
    Case {
        id: "descriptor-empty-id",
        stage: "Registry",
        fixture: None,
        reason: Some(CodecRegistryError::InvalidDescriptor),
        parser: 0,
        converter: 0,
    },
    Case {
        id: "descriptor-uppercase-id",
        stage: "Registry",
        fixture: None,
        reason: Some(CodecRegistryError::InvalidDescriptor),
        parser: 0,
        converter: 0,
    },
    Case {
        id: "descriptor-id-over64",
        stage: "Registry",
        fixture: None,
        reason: Some(CodecRegistryError::InvalidDescriptor),
        parser: 0,
        converter: 0,
    },
    Case {
        id: "descriptor-zero-version",
        stage: "Registry",
        fixture: None,
        reason: Some(CodecRegistryError::InvalidDescriptor),
        parser: 0,
        converter: 0,
    },
    Case {
        id: "descriptor-duplicate-loss",
        stage: "Registry",
        fixture: None,
        reason: Some(CodecRegistryError::InvalidDescriptor),
        parser: 0,
        converter: 0,
    },
    Case {
        id: "descriptor-unknown-source",
        stage: "Registry",
        fixture: None,
        reason: Some(CodecRegistryError::UnknownSourceSchema),
        parser: 0,
        converter: 0,
    },
    Case {
        id: "descriptor-wrong-target-schema",
        stage: "Registry",
        fixture: None,
        reason: Some(CodecRegistryError::UnsupportedTarget),
        parser: 0,
        converter: 0,
    },
    Case {
        id: "descriptor-wrong-target-version",
        stage: "Registry",
        fixture: None,
        reason: Some(CodecRegistryError::UnsupportedTarget),
        parser: 0,
        converter: 0,
    },
    Case {
        id: "descriptor-wrong-target-encoding",
        stage: "Registry",
        fixture: None,
        reason: Some(CodecRegistryError::UnsupportedTarget),
        parser: 0,
        converter: 0,
    },
    Case {
        id: "select-unknown-format",
        stage: "Select",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::UnknownFormat),
        parser: 0,
        converter: 0,
    },
    Case {
        id: "select-unknown-version",
        stage: "Select",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::UnsupportedVersion),
        parser: 0,
        converter: 0,
    },
    Case {
        id: "select-disabled-version",
        stage: "Select",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::Disabled),
        parser: 0,
        converter: 0,
    },
    Case {
        id: "select-wrong-encoding",
        stage: "Select",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::EncodingMismatch),
        parser: 0,
        converter: 0,
    },
    Case {
        id: "select-over-input-cap",
        stage: "Select",
        fixture: Some("byteCapOver"),
        reason: Some(CodecRegistryError::InputLimit),
        parser: 0,
        converter: 0,
    },
    Case {
        id: "malformedHeader",
        stage: "Parse",
        fixture: Some("malformedHeader"),
        reason: Some(CodecRegistryError::MalformedPayload),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "malformedMissingLine",
        stage: "Parse",
        fixture: Some("malformedMissingLine"),
        reason: Some(CodecRegistryError::MalformedPayload),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "malformedDuplicate",
        stage: "Parse",
        fixture: Some("malformedDuplicate"),
        reason: Some(CodecRegistryError::MalformedPayload),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "malformedReordered",
        stage: "Parse",
        fixture: Some("malformedReordered"),
        reason: Some(CodecRegistryError::MalformedPayload),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "malformedUnknown",
        stage: "Parse",
        fixture: Some("malformedUnknown"),
        reason: Some(CodecRegistryError::MalformedPayload),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "malformedCRLF",
        stage: "Parse",
        fixture: Some("malformedCRLF"),
        reason: Some(CodecRegistryError::MalformedPayload),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "malformedNoTerminalLF",
        stage: "Parse",
        fixture: Some("malformedNoTerminalLF"),
        reason: Some(CodecRegistryError::MalformedPayload),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "malformedExtraBlank",
        stage: "Parse",
        fixture: Some("malformedExtraBlank"),
        reason: Some(CodecRegistryError::MalformedPayload),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "malformedEmpty",
        stage: "Parse",
        fixture: Some("malformedEmpty"),
        reason: Some(CodecRegistryError::MalformedPayload),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "invalidUtf8",
        stage: "Parse",
        fixture: Some("invalidUtf8"),
        reason: Some(CodecRegistryError::MalformedPayload),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "byteCapAt",
        stage: "Parse",
        fixture: Some("byteCapAt"),
        reason: Some(CodecRegistryError::MalformedPayload),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "invalidKind",
        stage: "Source",
        fixture: Some("invalidKind"),
        reason: Some(CodecRegistryError::SourceSchemaRefused),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "unknownKind",
        stage: "Source",
        fixture: Some("unknownKind"),
        reason: Some(CodecRegistryError::SourceSchemaRefused),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "invalidLayout",
        stage: "Source",
        fixture: Some("invalidLayout"),
        reason: Some(CodecRegistryError::SourceSchemaRefused),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "body257",
        stage: "Source",
        fixture: Some("body257"),
        reason: Some(CodecRegistryError::SourceSchemaRefused),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "typed-source-wrong-body-type",
        stage: "Source",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::SourceSchemaRefused),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "typed-source-missing-body",
        stage: "Source",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::SourceSchemaRefused),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "typed-source-duplicate-kind",
        stage: "Source",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::SourceSchemaRefused),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "typed-source-unknown-property",
        stage: "Source",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::SourceSchemaRefused),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "typed-source-wrong-block-type",
        stage: "Source",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::SourceSchemaRefused),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "source-empty-body-valid-but-mapping-unsupported",
        stage: "Source",
        fixture: Some("emptyBody"),
        reason: Some(CodecRegistryError::UnsupportedSourceShape),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "undeclared-optional-layout-loss",
        stage: "Source",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::UndeclaredLoss),
        parser: 1,
        converter: 0,
    },
    Case {
        id: "prepare-warningCompact",
        stage: "Prepare",
        fixture: Some("warningCompact"),
        reason: None,
        parser: 1,
        converter: 1,
    },
    Case {
        id: "prepare-warningAbsent",
        stage: "Prepare",
        fixture: Some("warningAbsent"),
        reason: None,
        parser: 1,
        converter: 1,
    },
    Case {
        id: "prepare-noteAbsent",
        stage: "Prepare",
        fixture: Some("noteAbsent"),
        reason: None,
        parser: 1,
        converter: 1,
    },
    Case {
        id: "prepare-warningWide",
        stage: "Prepare",
        fixture: Some("warningWide"),
        reason: None,
        parser: 1,
        converter: 1,
    },
    Case {
        id: "prepare-body256",
        stage: "Prepare",
        fixture: Some("body256"),
        reason: None,
        parser: 1,
        converter: 1,
    },
    Case {
        id: "prepare-absent-layout-custom-only-declaration",
        stage: "Prepare",
        fixture: Some("warningAbsent"),
        reason: None,
        parser: 1,
        converter: 1,
    },
    Case {
        id: "convert-explicit-failure",
        stage: "Convert",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::ConversionFailed),
        parser: 1,
        converter: 1,
    },
    Case {
        id: "output-row-limit",
        stage: "Convert",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::OutputLimit),
        parser: 1,
        converter: 1,
    },
    Case {
        id: "output-supplied-text-limit",
        stage: "Convert",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::OutputLimit),
        parser: 1,
        converter: 1,
    },
    Case {
        id: "target-unknown-property",
        stage: "Target",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::TargetSchemaRefused),
        parser: 1,
        converter: 1,
    },
    Case {
        id: "target-unsupported-block",
        stage: "Target",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::TargetSchemaRefused),
        parser: 1,
        converter: 1,
    },
    Case {
        id: "target-invalid-heading",
        stage: "Target",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::TargetSchemaRefused),
        parser: 1,
        converter: 1,
    },
    Case {
        id: "target-duplicate-id",
        stage: "Target",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::TargetSchemaRefused),
        parser: 1,
        converter: 1,
    },
    Case {
        id: "target-missing-root",
        stage: "Target",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::TargetSchemaRefused),
        parser: 1,
        converter: 1,
    },
    Case {
        id: "target-cycle",
        stage: "Target",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::TargetSchemaRefused),
        parser: 1,
        converter: 1,
    },
    Case {
        id: "mapping-wrong-document",
        stage: "Mapping",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::MappingMismatch),
        parser: 1,
        converter: 1,
    },
    Case {
        id: "mapping-wrong-stable-id-root",
        stage: "Mapping",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::MappingMismatch),
        parser: 1,
        converter: 1,
    },
    Case {
        id: "mapping-wrong-prefix",
        stage: "Mapping",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::MappingMismatch),
        parser: 1,
        converter: 1,
    },
    Case {
        id: "mapping-wrong-plain-text",
        stage: "Mapping",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::MappingMismatch),
        parser: 1,
        converter: 1,
    },
    Case {
        id: "mapping-wrong-known-kind",
        stage: "Mapping",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::MappingMismatch),
        parser: 1,
        converter: 1,
    },
    Case {
        id: "mapping-added-bold",
        stage: "Mapping",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::MappingMismatch),
        parser: 1,
        converter: 1,
    },
    Case {
        id: "mapping-extra-valid-row",
        stage: "Mapping",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::MappingMismatch),
        parser: 1,
        converter: 1,
    },
    Case {
        id: "approval-exact-own-key",
        stage: "Approval",
        fixture: Some("warningCompact"),
        reason: None,
        parser: 1,
        converter: 1,
    },
    Case {
        id: "approval-cancel",
        stage: "Approval",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::Cancelled),
        parser: 1,
        converter: 1,
    },
    Case {
        id: "approval-foreign-same-lexical-candidate-key",
        stage: "Approval",
        fixture: Some("warningCompact"),
        reason: Some(CodecRegistryError::InvalidApproval),
        parser: 2,
        converter: 2,
    },
];
fn sha(raw: &[u8]) -> String {
    Sha256::digest(raw)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn pin(raw: &[u8], bytes: usize, digest: &str) {
    assert_eq!(raw.len(), bytes);
    assert_eq!(sha(raw), digest);
}
fn fixture(name: &str) -> &'static Fixture {
    FIXTURES.iter().find(|f| f.name == name).unwrap()
}
fn bid(s: &str) -> BlockId {
    BlockId::new(s).unwrap()
}
fn did(s: &str) -> DocumentId {
    DocumentId::new(s).unwrap()
}
fn identity(s: &str) -> SchemaIdentity {
    SchemaIdentity::new(s, 1).unwrap()
}
fn plain(s: &str) -> RichText {
    RichText::try_new(s.into(), vec![]).unwrap()
}
fn text_fields(fields: &[(&str, &str)]) -> PropertyRecord {
    fields
        .iter()
        .map(|(k, v)| ((*k).into(), PropertyValue::Text((*v).into())))
        .collect()
}
fn field(name: &str, required: bool, max: usize, values: Option<Vec<String>>) -> FieldRule {
    FieldRule {
        name: name.into(),
        required,
        rule: PropertyRule::Text {
            max_utf8_bytes: max,
            values,
        },
    }
}
fn source_registry() -> SchemaRegistry {
    SchemaRegistry::new(vec![
        SchemaDefinition::review_core(),
        SchemaDefinition {
            identity: identity("qa.notice-schema"),
            blocks: vec![BlockRule {
                block_type: "qa.notice".into(),
                properties: vec![
                    field("kind", true, 8, Some(vec!["note".into(), "warning".into()])),
                    field("body", true, 256, None),
                    field(
                        "layoutHint",
                        false,
                        7,
                        Some(vec!["compact".into(), "wide".into()]),
                    ),
                ],
            }],
        },
    ])
    .unwrap()
}
fn bind(registry: &SchemaRegistry, id: &str) -> BoundSchema {
    registry
        .bind(&identity(id), CORE_VALIDATION_PROFILE)
        .unwrap()
}
fn key(id: &str, version: u32) -> CodecKey {
    CodecKey {
        format_id: id.into(),
        format_version: version,
    }
}
fn entry(version: u32, support: SupportState) -> CodecEntry {
    CodecEntry {
        descriptor: CodecDescriptor {
            owner: "qa.notice".into(),
            key: key("qa.notice.data", version),
            encoding: ENCODING.into(),
            source_schema: identity("qa.notice-schema"),
            source_block_type: "qa.notice".into(),
            target: CodecTarget {
                format: "solace.document".into(),
                format_version: 1,
                encoding: "utf8-json".into(),
                schema: identity("solace.review-core"),
                validation_profile: CORE_VALIDATION_PROFILE.into(),
                segmentation_profile: "uax29-17.0.0-default-egc".into(),
            },
            support,
            mapping: ReviewedMapping::QaNoticeToParagraphV1,
            declared_losses: vec![LossCode::CustomKindNormalized, LossCode::LayoutHintOmitted],
        },
        parser: counted_parser,
        converter: counted_converter,
    }
}
thread_local! {
    static PARSER_CALLS: Cell<usize> = const { Cell::new(0) };
    static CONVERTER_CALLS: Cell<usize> = const { Cell::new(0) };
    static CASE_ID: Cell<&'static str> = const { Cell::new("") };
}
fn reset(case: &'static str) {
    CASE_ID.with(|v| v.set(case));
    PARSER_CALLS.with(|v| v.set(0));
    CONVERTER_CALLS.with(|v| v.set(0));
}
fn counts() -> (usize, usize) {
    (
        PARSER_CALLS.with(Cell::get),
        CONVERTER_CALLS.with(Cell::get),
    )
}

// This parser belongs to the trusted test host, not the codec or the bank. It
// receives only the exact input bytes. It does not validate typed source values
// or know any expected canonical output. Input framing is exact and finite.
fn parse_host(raw: &[u8], mode: &str) -> Result<SourceRecord, CodecRegistryError> {
    let bad = CodecRegistryError::MalformedPayload;
    let s = std::str::from_utf8(raw).map_err(|_| bad)?;
    if s.contains('\r') {
        return Err(bad);
    }
    let mut lines = s.strip_suffix('\n').ok_or(bad)?.split('\n');
    if lines.next() != Some("NOTICE-DATA-1") {
        return Err(bad);
    }
    let document = lines
        .next()
        .and_then(|s| s.strip_prefix("document="))
        .ok_or(bad)?;
    let id = lines
        .next()
        .and_then(|s| s.strip_prefix("block="))
        .ok_or(bad)?;
    let kind = lines
        .next()
        .and_then(|s| s.strip_prefix("kind="))
        .ok_or(bad)?;
    let body = lines
        .next()
        .and_then(|s| s.strip_prefix("body="))
        .ok_or(bad)?;
    let mut properties = text_fields(&[("kind", kind), ("body", body)]);
    if let Some(line) = lines.next() {
        let layout = line.strip_prefix("layoutHint=").ok_or(bad)?;
        properties.push(("layoutHint".into(), PropertyValue::Text(layout.into())));
    }
    if lines.next().is_some() {
        return Err(bad);
    }
    let mut block_type = "qa.notice";
    match mode {
        "typed-source-wrong-body-type" => properties[1].1 = PropertyValue::Boolean(true),
        "typed-source-missing-body" => {
            properties.remove(1);
        }
        "typed-source-duplicate-kind" => properties.push(properties[0].clone()),
        "typed-source-unknown-property" => {
            properties.push(("foo".into(), PropertyValue::Boolean(true)))
        }
        "typed-source-wrong-block-type" => block_type = "qa.other",
        _ => {}
    }
    Ok(SourceRecord {
        doc_id: DocumentId::new(document).map_err(|_| bad)?,
        block_id: BlockId::new(id).map_err(|_| bad)?,
        block_type: block_type.into(),
        properties,
    })
}
fn counted_parser(raw: &[u8]) -> Result<SourceRecord, CodecRegistryError> {
    PARSER_CALLS.with(|n| n.set(n.get() + 1));
    CASE_ID.with(|mode| parse_host(raw, mode.get()))
}
fn paragraph(id: BlockId, text: &str) -> SchemaBlockInput {
    SchemaBlockInput {
        id,
        block_type: "paragraph".into(),
        properties: vec![],
        child_ids: vec![],
        text: Some(plain(text)),
    }
}
fn source_text<'a>(record: &'a SourceRecord, key: &str) -> &'a str {
    let (_, PropertyValue::Text(value)) = record.properties.iter().find(|(k, _)| k == key).unwrap()
    else {
        panic!("only genuine checked source text reaches this callback");
    };
    value.as_str()
}
// Trusted explicit callback only; this independently constructed draft may
// deliberately violate the actual target schema or the exact reviewed mapping.
fn draft(source: &SourceRecord, mode: &str) -> Result<TargetDraft, CodecRegistryError> {
    if mode == "convert-explicit-failure" {
        return Err(CodecRegistryError::ConversionFailed);
    }
    let prefix = match source_text(source, "kind") {
        "warning" => "Warning: ",
        "note" => "Note: ",
        _ => panic!("unexpected unvalidated source kind"),
    };
    let text = format!("{prefix}{}", source_text(source, "body"));
    let mut d = TargetDraft {
        document_id: source.doc_id.clone(),
        root_child_ids: vec![source.block_id.clone()],
        blocks: vec![paragraph(source.block_id.clone(), &text)],
    };
    match mode {
        "output-row-limit" => {
            d.root_child_ids = (1..=9).map(|n| bid(&format!("N{n}"))).collect();
            d.blocks = d
                .root_child_ids
                .iter()
                .cloned()
                .map(|id| paragraph(id, "small"))
                .collect();
        }
        "output-supplied-text-limit" => d.blocks[0].text = Some(plain(&"x".repeat(4097))),
        "target-unknown-property" => d.blocks[0]
            .properties
            .push(("foo".into(), PropertyValue::Boolean(true))),
        "target-unsupported-block" => d.blocks[0].block_type = "qa.notice".into(),
        "target-invalid-heading" => {
            d.blocks[0].block_type = "heading".into();
            d.blocks[0].properties = vec![("level".into(), PropertyValue::Integer(0))];
        }
        "target-duplicate-id" => d.blocks.push(paragraph(source.block_id.clone(), &text)),
        "target-missing-root" => d.root_child_ids = vec![bid("Missing")],
        "target-cycle" => {
            d.root_child_ids = vec![bid("G")];
            d.blocks = vec![SchemaBlockInput {
                id: bid("G"),
                block_type: "group".into(),
                properties: vec![],
                child_ids: vec![bid("G")],
                text: None,
            }];
        }
        "mapping-wrong-document" => d.document_id = did("codec-registry-other"),
        "mapping-wrong-stable-id-root" => {
            d.root_child_ids = vec![bid("N2")];
            d.blocks[0].id = bid("N2");
        }
        "mapping-wrong-prefix" => d.blocks[0].text = Some(plain("Notice: Inspect <note> & é🙂")),
        "mapping-wrong-plain-text" => d.blocks[0].text = Some(plain("Warning: different")),
        "mapping-wrong-known-kind" => {
            d.blocks[0].block_type = "heading".into();
            d.blocks[0].properties = vec![("level".into(), PropertyValue::Integer(2))];
        }
        "mapping-added-bold" => {
            d.blocks[0].text =
                Some(RichText::try_new(text, vec![MarkSpan::new(0, 7, Mark::Bold)]).unwrap())
        }
        "mapping-extra-valid-row" => {
            d.root_child_ids.push(bid("N2"));
            d.blocks.push(paragraph(bid("N2"), "extra"));
        }
        _ => {}
    }
    Ok(d)
}
fn counted_converter(source: &SourceRecord) -> Result<TargetDraft, CodecRegistryError> {
    CONVERTER_CALLS.with(|n| n.set(n.get() + 1));
    CASE_ID.with(|mode| draft(source, mode.get()))
}

fn assert_model(
    snapshot: &SchemaBoundSnapshot,
    doc: &str,
    id: &str,
    text: &str,
    revision: Revision,
) {
    assert_eq!(snapshot.schema_identity(), &identity("solace.review-core"));
    assert_eq!(snapshot.validation_profile(), CORE_VALIDATION_PROFILE);
    assert_eq!(snapshot.model().document_id(), &did(doc));
    assert_eq!(snapshot.revision(), revision);
    assert_eq!(snapshot.root_child_ids(), &[bid(id)]);
    assert_eq!(snapshot.blocks().len(), 1);
    let block = &snapshot.blocks()[0];
    assert_eq!(block.id(), &bid(id));
    assert_eq!(block.block_type(), BlockType::Paragraph);
    assert_eq!(block.properties(), BlockProperties::Empty);
    assert!(block.child_ids().is_empty());
    assert_eq!(block.text(), Some(text));
    assert!(block.rich_text().unwrap().runs().is_empty());
}

// Keep a truly separate checked r1 owner and both actual queue Arc entries
// alive across the entire operation including valid candidate approval.
fn with_prior_owner<T>(review: &BoundSchema, work: impl FnOnce() -> T) -> T {
    let initial = review
        .admit_document(
            did("codec-registry-held"),
            Revision::initial(),
            vec![bid("P")],
            vec![paragraph(bid("P"), "held")],
        )
        .ok()
        .unwrap()
        .snapshot();
    let mut owner = TransactionSession::new(initial.clone());
    let context = owner.context();
    let TransactionOutcome::Changed(changed) = owner
        .apply(TransactionBatch {
            context,
            operations: vec![Operation::ReplaceText {
                target: bid("P"),
                start_byte: 4,
                end_byte: 4,
                text: "!".into(),
            }],
        })
        .unwrap()
    else {
        panic!("actual ordinary checked change")
    };
    let snapshot = owner.snapshot();
    let context = owner.context();
    assert_model(
        &initial,
        "codec-registry-held",
        "P",
        "held",
        Revision::initial(),
    );
    assert_model(
        &snapshot,
        "codec-registry-held",
        "P",
        "held!",
        changed.revision(),
    );
    assert_eq!(
        changed.revision(),
        Revision::initial().checked_next().unwrap()
    );
    let summary = owner.history_summary();
    let tops = (owner.undo_top(), owner.redo_top());
    assert_eq!((summary.undo_groups, summary.redo_groups), (1, 0));
    assert_eq!(tops.0.as_ref().unwrap().transactions, 1);
    assert!(tops.1.is_none());
    let intake = owner.history_handoffs().entries().clone();
    let outgoing = owner.outbound_handoffs().entries().clone();
    assert_eq!(intake.len(), 1);
    assert_eq!(outgoing.len(), 1);
    assert!(Arc::ptr_eq(&intake[0], &changed));
    assert!(Arc::ptr_eq(&outgoing[0], &changed));
    let intake_meta = (
        owner.history_handoffs().byte_charge(),
        owner.history_handoffs().barrier(),
        owner.history_handoffs().evicted_through(),
    );
    let outgoing_meta = (
        owner.outbound_handoffs().byte_charge(),
        owner.outbound_handoffs().gap(),
    );
    assert_eq!(intake_meta.0, changed.handoff_charge().unwrap());
    assert_eq!(outgoing_meta.0, changed.handoff_charge().unwrap());
    for id in ["P", "N1"] {
        assert!(!owner.is_retired_id(&bid(id)));
    }
    let result = work();
    assert!(Arc::ptr_eq(&snapshot, &owner.snapshot()));
    let now = owner.context();
    assert!(now.same_lineage(&context));
    assert_eq!(now.document_id, context.document_id);
    assert_eq!(now.base_revision, context.base_revision);
    assert_eq!(now.schema_identity, context.schema_identity);
    assert_eq!(now.validation_profile, context.validation_profile);
    assert_eq!(summary, owner.history_summary());
    assert_eq!(tops, (owner.undo_top(), owner.redo_top()));
    assert_eq!(intake.len(), owner.history_handoffs().entries().len());
    assert_eq!(outgoing.len(), owner.outbound_handoffs().entries().len());
    for (a, b) in intake.iter().zip(owner.history_handoffs().entries()) {
        assert!(Arc::ptr_eq(a, b));
    }
    for (a, b) in outgoing.iter().zip(owner.outbound_handoffs().entries()) {
        assert!(Arc::ptr_eq(a, b));
    }
    assert_eq!(
        intake_meta,
        (
            owner.history_handoffs().byte_charge(),
            owner.history_handoffs().barrier(),
            owner.history_handoffs().evicted_through()
        )
    );
    assert_eq!(
        outgoing_meta,
        (
            owner.outbound_handoffs().byte_charge(),
            owner.outbound_handoffs().gap()
        )
    );
    for id in ["P", "N1"] {
        assert!(!owner.is_retired_id(&bid(id)));
    }
    assert_model(
        &owner.snapshot(),
        "codec-registry-held",
        "P",
        "held!",
        changed.revision(),
    );
    assert_model(
        &initial,
        "codec-registry-held",
        "P",
        "held",
        Revision::initial(),
    );
    result
}

fn assert_registry(case: &Case, schemas: &SchemaRegistry) {
    let enabled = || entry(1, SupportState::Enabled);
    let entries = match case.id {
        "registry-exact-eight" | "registry-nine" => {
            let end = if case.id == "registry-nine" { 9 } else { 8 };
            (1..=end)
                .map(|v| {
                    entry(
                        v,
                        if v == 1 {
                            SupportState::Enabled
                        } else {
                            SupportState::Disabled
                        },
                    )
                })
                .collect()
        }
        "registry-duplicate-identical" => vec![enabled(), enabled()],
        "registry-duplicate-conflicting-support" => {
            vec![enabled(), entry(1, SupportState::Disabled)]
        }
        id => {
            let mut e = enabled();
            match id {
                "descriptor-empty-id" => e.descriptor.key.format_id.clear(),
                "descriptor-uppercase-id" => e.descriptor.key.format_id = "Qa.notice.data".into(),
                "descriptor-id-over64" => {
                    e.descriptor.key.format_id = format!("qa.{}", "a".repeat(62))
                }
                "descriptor-zero-version" => e.descriptor.key.format_version = 0,
                "descriptor-duplicate-loss" => {
                    e.descriptor.declared_losses = vec![
                        LossCode::CustomKindNormalized,
                        LossCode::CustomKindNormalized,
                    ]
                }
                "descriptor-unknown-source" => {
                    e.descriptor.source_schema = identity("qa.unregistered-schema")
                }
                "descriptor-wrong-target-schema" => {
                    e.descriptor.target.schema = identity("qa.notice-schema")
                }
                "descriptor-wrong-target-version" => e.descriptor.target.format_version = 2,
                "descriptor-wrong-target-encoding" => {
                    e.descriptor.target.encoding = "utf16-json".into()
                }
                _ => panic!("unmapped registry case {id}"),
            }
            vec![e]
        }
    };
    let result = CodecRegistry::new(entries, schemas);
    if let Some(reason) = &case.reason {
        assert_eq!(result.err().as_ref(), Some(reason), "{}", case.id);
    } else {
        assert_eq!(result.ok().unwrap().len(), 8);
    }
}
fn expected_preview(
    prepared: &PreparedConversion<'_>,
    f: &Fixture,
    expected: &Positive,
    descriptor: &CodecDescriptor,
) {
    assert_eq!(prepared.source_bytes(), f.raw);
    assert_eq!(prepared.descriptor(), descriptor);
    let preview = prepared.preview();
    assert_eq!(preview.document_id(), &did("codec-registry-example"));
    assert_eq!(preview.root_child_ids(), &[bid("N1")]);
    assert_eq!(preview.block_id(), &bid("N1"));
    assert_eq!(preview.block_type(), BlockType::Paragraph);
    assert_eq!(preview.text(), expected.text);
    assert_eq!(preview.losses(), expected.losses);
    assert_eq!(preview.source_property_charge(), expected.charge);
}
fn checked_positive(
    prepared: PreparedConversion<'_>,
    f: &Fixture,
    expected: &Positive,
    descriptor: &CodecDescriptor,
) {
    // No canonical bytes are requested or observed from the preview. Only an
    // explicit owner-of-this-private-candidate key consumes it for output.
    expected_preview(&prepared, f, expected, descriptor);
    let own = prepared.approval_key();
    let output = prepared.approve(Approval::Accept(own)).ok().unwrap();
    assert_eq!(output.source_bytes(), f.raw);
    assert_eq!(output.target_bytes(), expected.canonical);
    pin(output.target_bytes(), expected.bytes, expected.sha);
    let DecodedEnvelope::Editable(decoded) = decode_snapshot(output.target_bytes()).unwrap() else {
        panic!("genuinely editable ordinary target required");
    };
    assert_model(
        decoded.snapshot(),
        "codec-registry-example",
        "N1",
        expected.text,
        Revision::initial(),
    );
    assert_eq!(
        encode_snapshot(decoded.snapshot(), EncodeTarget::v1()).unwrap(),
        expected.canonical
    );
    // Explicit fresh, independent target owner, never the held active owner.
    let target = TransactionSession::new(decoded.into_snapshot());
    assert_model(
        &target.snapshot(),
        "codec-registry-example",
        "N1",
        expected.text,
        Revision::initial(),
    );
    assert_eq!(target.history_summary().undo_groups, 0);
    assert_eq!(target.history_summary().redo_groups, 0);
    assert!(target.history_handoffs().entries().is_empty());
    assert!(target.outbound_handoffs().entries().is_empty());
}
fn assert_case(case: &Case, schemas: &SchemaRegistry, source: &BoundSchema, review: &BoundSchema) {
    if case.stage == "Registry" {
        assert_registry(case, schemas);
        return;
    }
    let f = fixture(case.fixture.unwrap());
    let mut e = entry(1, SupportState::Enabled);
    if matches!(
        case.id,
        "undeclared-optional-layout-loss" | "prepare-absent-layout-custom-only-declaration"
    ) {
        e.descriptor.declared_losses = vec![LossCode::CustomKindNormalized];
    }
    let descriptor = e.descriptor.clone();
    let mut entries = vec![e];
    if case.stage == "Select" {
        entries.push(entry(2, SupportState::Disabled));
    }
    let registry = CodecRegistry::new(entries, schemas).ok().unwrap();
    let selected = match case.id {
        "select-unknown-format" => key("qa.unknown.data", 1),
        "select-unknown-version" => key("qa.notice.data", 3),
        "select-disabled-version" => key("qa.notice.data", 2),
        _ => key("qa.notice.data", 1),
    };
    let encoding = if case.id == "select-wrong-encoding" {
        "utf8-json"
    } else {
        ENCODING
    };

    // Independent direct real validator witness. These helpers deliberately
    // bypass the counting callback, to distinguish the source/target validator
    // reference outcome from the observed callback invocation counts.
    if matches!(
        case.stage,
        "Source" | "Prepare" | "Convert" | "Target" | "Mapping" | "Approval"
    ) {
        let record = parse_host(f.raw, case.id).unwrap();
        let validated = source.validate_properties(&record.block_type, &record.properties);
        if case.reason == Some(CodecRegistryError::SourceSchemaRefused) {
            assert!(validated.is_err());
        } else {
            let v = validated.unwrap();
            if let Some(expected) = &f.positive {
                assert_eq!(record.doc_id, did("codec-registry-example"));
                assert_eq!(record.block_id, bid("N1"));
                assert_eq!(record.block_type, "qa.notice");
                assert_eq!(record.properties, text_fields(expected.fields));
                assert_eq!(v.accounted_bytes(), expected.charge);
            } else if case.id == "source-empty-body-valid-but-mapping-unsupported" {
                assert_eq!(v.accounted_bytes(), 39);
            }
            if matches!(case.stage, "Target" | "Mapping") {
                let d = draft(&record, case.id).unwrap();
                let admitted = review.admit_document(
                    d.document_id,
                    Revision::initial(),
                    d.root_child_ids,
                    d.blocks,
                );
                assert_eq!(admitted.is_ok(), case.stage == "Mapping", "{}", case.id);
            }
        }
    }
    let prepared = registry.prepare(&selected, encoding, f.raw);
    if case.stage == "Approval" {
        let a = prepared.ok().unwrap();
        let expected = f.positive.as_ref().unwrap();
        match case.id {
            "approval-exact-own-key" => checked_positive(a, f, expected, &descriptor),
            "approval-cancel" => {
                expected_preview(&a, f, expected, &descriptor);
                assert_eq!(
                    a.approve(Approval::Cancel).err().as_ref(),
                    case.reason.as_ref()
                );
            }
            "approval-foreign-same-lexical-candidate-key" => {
                let b = registry.prepare(&selected, encoding, f.raw).ok().unwrap();
                expected_preview(&a, f, expected, &descriptor);
                expected_preview(&b, f, expected, &descriptor);
                let foreign = b.approval_key();
                assert_eq!(
                    a.approve(Approval::Accept(foreign)).err().as_ref(),
                    case.reason.as_ref()
                );
                assert_eq!(
                    b.approve(Approval::Cancel).err(),
                    Some(CodecRegistryError::Cancelled)
                );
            }
            _ => panic!("unmapped approval control"),
        }
    } else if let Some(reason) = &case.reason {
        assert_eq!(prepared.err().as_ref(), Some(reason), "{}", case.id);
    } else {
        checked_positive(
            prepared.ok().unwrap(),
            f,
            f.positive.as_ref().unwrap(),
            &descriptor,
        );
    }
}

#[test]
fn original_independent_registry_conversion_and_refusal_bank() {
    pin(
        BANK,
        67757,
        "5620568813f1562d0fce27479556224947bb490b96e199056559ee3cc31e60ba",
    );
    assert_eq!(FIXTURES.len(), 22);
    assert_eq!(CASES.len(), 65);
    for f in FIXTURES {
        pin(f.raw, f.bytes, f.sha);
        if let Some(expected) = &f.positive {
            pin(expected.canonical, expected.bytes, expected.sha);
        }
    }
    let schemas = source_registry();
    let source = bind(&schemas, "qa.notice-schema");
    let review = bind(&schemas, "solace.review-core");
    for c in CASES {
        reset(c.id);
        with_prior_owner(&review, || assert_case(c, &schemas, &source, &review));
        assert_eq!(counts(), (c.parser, c.converter), "{}", c.id);
        println!(
            "CODEC012_CASE {} {} {:?} callbacks={:?} active-owner-exact",
            c.id,
            c.stage,
            c.reason,
            counts()
        );
    }
}

#[test]
fn real_custom_properties_do_not_mint_live_custom_model() {
    let registry = source_registry();
    let source = bind(&registry, "qa.notice-schema");
    let f = fixture("warningCompact");
    let parsed = parse_host(f.raw, "").unwrap();
    let checked = source
        .validate_properties(&parsed.block_type, &parsed.properties)
        .unwrap();
    assert_eq!(checked.accounted_bytes(), 62);
    let denied = source.admit_document(
        parsed.doc_id,
        Revision::initial(),
        vec![parsed.block_id.clone()],
        vec![SchemaBlockInput {
            id: parsed.block_id,
            block_type: parsed.block_type,
            properties: parsed.properties,
            child_ids: vec![],
            text: None,
        }],
    );
    assert!(matches!(
        denied,
        Err(DocumentAdmissionError::Schema(
            SchemaError::UnsupportedSchema
        ))
    ));
    println!(
        "CODEC012_CUSTOM actual-validated-source-charge=62 actual-live-custom=UnsupportedSchema"
    );
}
