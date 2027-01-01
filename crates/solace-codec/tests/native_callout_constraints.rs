//! CORE-032 explicit native fixed-callout codec qualification.
//! Reconstructed after workspace loss from the unchanged independent literal
//! oracle. This is a new test source, not a byte-identity claim for the old
//! measured fixture. No expectation is derived from implementation output.
use sha2::{Digest, Sha256};
use solace_codec::{
    decode::{
        DecodedEnvelope, NativeCalloutDecodeError, OpaqueAssociation,
        decode_native_callout_snapshot, decode_snapshot,
    },
    decode_error::DecodeError,
    encode::{EncodeError, EncodeTarget, encode_native_callout_snapshot, encode_snapshot},
    import_preview::{PreviewOutcome, preview_import},
};
use solace_core::{
    Revision,
    block_moves::MoveTarget,
    block_schema::{CORE_VALIDATION_PROFILE, PropertyValue, SchemaBlockInput, SchemaIdentity},
    block_store::Parent,
    content_constraints::{
        CompiledConstraints, ConstrainedSnapshotView, ConstrainedTransactionSession, Definition,
        Diagnostic, NativeCalloutSchema, NativeConstraintAdmissionError, Phase, Reason, Role, Slot,
    },
    model::{
        Block, BlockId, BlockProperties,
        BlockType::{self, Group, Heading, Paragraph},
        DocumentId, HeadingLevel,
    },
    rich_text::RichText,
    selection_mapping::{AnchorRequest, SelectionMapping, SelectionRequest},
    text_offsets::{Affinity, OffsetUnit, TextOffset},
    transactions::{Operation, TransactionBatch, TransactionOutcome},
};
use std::sync::Arc;

struct Fixture {
    key: &'static str,
    source: &'static [u8],
    bytes: usize,
    sha256: &'static str,
}
const FIXTURES: &[Fixture] = &[
    Fixture { key: "initialCanonical", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 814, sha256: "3d04c895bcca497be30a1d6984c0e20c0c042fef65ef8907758398db41c96ac3" },
    Fixture { key: "finalCanonical", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","Q","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body!","type":"paragraph"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"},{"blockId":"N","childIds":["R"],"properties":{},"type":"group"},{"blockId":"R","childIds":[],"markRuns":[],"properties":{},"text":"next","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 912, sha256: "0ef2e83e96d73bf64b71787b0003e5968a532ebfbcfa5dc0c55f6909cbe0f69e" },
    Fixture { key: "ordinaryReviewInitialCanonical", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.review-core","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 811, sha256: "8c9b883c6a34db63c8e56ff9e75c151b0d89e007becc94667cf0b26ddff6f283" },
    Fixture { key: "ordinaryReviewFinalCanonical", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","Q","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body!","type":"paragraph"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"},{"blockId":"N","childIds":["R"],"properties":{},"type":"group"},{"blockId":"R","childIds":[],"markRuns":[],"properties":{},"text":"next","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.review-core","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 909, sha256: "7e407b67d22e37e2f007018895807e3209592ee1dc35b6ae316b5c7cf5cff136" },
    Fixture { key: "alternateInput", source: br##"{
  "blocks": [
    {
      "blockId": "Q",
      "childIds": [],
      "markRuns": [],
      "properties": {},
      "text": "nest",
      "type": "paragraph"
    },
    {
      "blockId": "N",
      "childIds": [
        "Q"
      ],
      "properties": {},
      "type": "group"
    },
    {
      "blockId": "P",
      "childIds": [],
      "markRuns": [],
      "properties": {},
      "text": "body",
      "type": "paragraph"
    },
    {
      "blockId": "B",
      "childIds": [
        "P",
        "N"
      ],
      "properties": {},
      "type": "group"
    },
    {
      "blockId": "T",
      "childIds": [],
      "markRuns": [],
      "properties": {
        "level": 2
      },
      "text": "Title",
      "type": "heading"
    },
    {
      "blockId": "C",
      "childIds": [
        "T",
        "B"
      ],
      "properties": {},
      "type": "group"
    }
  ],
  "documentId": "original-callout-stage-d",
  "encoding": "utf8-json",
  "format": "solace.document",
  "formatVersion": 1,
  "optionalFeatures": [],
  "requiredFeatures": [],
  "rootChildIds": [
    "C"
  ],
  "schema": {
    "id": "solace.native-callout",
    "version": 1
  },
  "segmentationProfile": "uax29-17.0.0-default-egc",
  "validationProfile": "core-validation-v1"
}
"##, bytes: 1269, sha256: "1a3a35cf140f6d07def2e6fbd82cdb8e565660fdfcb553303d080f99f728c9f2" },
    Fixture { key: "wrongSchema", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.unadmitted","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 810, sha256: "819189459146d54dc7b4cd962efa08cd48af27fd5d7bb42b702980278bbd62d1" },
    Fixture { key: "explicitReviewSchema", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.review-core","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 811, sha256: "8c9b883c6a34db63c8e56ff9e75c151b0d89e007becc94667cf0b26ddff6f283" },
    Fixture { key: "wrongSchemaVersion", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":2},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 814, sha256: "7a98a122e9b623b30756548fc02a86af389a5921f4a67adee9863ce6f27b81a0" },
    Fixture { key: "wrongFormatVersion", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":2,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 814, sha256: "d9e575bdfebb050a0d682357e430db5374e0468966b545370ae230f4a3940537" },
    Fixture { key: "wrongProfile", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v2"}"##, bytes: 814, sha256: "309195aac1b405a0b1840cde00132dc34448f78b0cae822685edc771ca479be0" },
    Fixture { key: "wrongSegmentation", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-16.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 814, sha256: "6f803bae50c33fe891846cef08676b5dd7f38e4f5b954d5a450a8a1e163da9ba" },
    Fixture { key: "wrongEncoding", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"other","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 810, sha256: "89f751605100b7dc954e380f8ca0443c136f8815b8c659e52f5a5a289fd62edb" },
    Fixture { key: "missingTitle", source: br##"{"blocks":[{"blockId":"C","childIds":["B"],"properties":{},"type":"group"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 709, sha256: "65dd5fc8945ea76e29cf8976f21999f06b6368cfe71b963f5bc7913b016539e1" },
    Fixture { key: "emptyTitle", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 809, sha256: "48e34436dc979383dde9e050b2c9d57d294738e1bde3b3a6aa7053bb295dd608" },
    Fixture { key: "swappedTitle", source: br##"{"blocks":[{"blockId":"C","childIds":["B","T"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 814, sha256: "b8fa0f39aeb9599053a1ef9a5ba6f965db45d4b148edbafda1f4a859e165f74f" },
    Fixture { key: "overcapBody", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","S1","S2","S3","S4","S5","S6","S7","S8","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"},{"blockId":"S1","childIds":[],"markRuns":[],"properties":{},"text":"extra","type":"paragraph"},{"blockId":"S2","childIds":[],"markRuns":[],"properties":{},"text":"extra","type":"paragraph"},{"blockId":"S3","childIds":[],"markRuns":[],"properties":{},"text":"extra","type":"paragraph"},{"blockId":"S4","childIds":[],"markRuns":[],"properties":{},"text":"extra","type":"paragraph"},{"blockId":"S5","childIds":[],"markRuns":[],"properties":{},"text":"extra","type":"paragraph"},{"blockId":"S6","childIds":[],"markRuns":[],"properties":{},"text":"extra","type":"paragraph"},{"blockId":"S7","childIds":[],"markRuns":[],"properties":{},"text":"extra","type":"paragraph"},{"blockId":"S8","childIds":[],"markRuns":[],"properties":{},"text":"extra","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 1614, sha256: "7ab711fdd0886b1eb98dfb5a38f65aa1a68e80259a66b8c676f329d094b35bfa" },
    Fixture { key: "unknownBlockType", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"unadmitted-type"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 820, sha256: "5b2ce7dc2c5ca165e0280e426a932cdb5262edb75fe4ea7f3d54aa549a0aece5" },
    Fixture { key: "duplicateEnvelopeField", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 832, sha256: "dc2ce7c40573edcd3a53c41de0de326e348ed0222a5993a7d41564de5be4f9ce" },
    Fixture { key: "malformedBlocks", source: br##"{"blocks":{"bad":true},"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 338, sha256: "a2cd55e83c7605fc6712e5ff5fbdd1e6d13d3eeb88ce33717a70d26defaaa9d8" },
    Fixture { key: "unknownTopField", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1","unknownField":"unadmitted"}"##, bytes: 842, sha256: "d39e27e5b5aa6f84ca93fdf5d0cdbfb7a9504e75cb4044a319ffb0589deccc9c" },
    Fixture { key: "requiredFeature", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":["example.fixture-note@1"],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 838, sha256: "753dd335a6e317932ad58d6e53d7490ac9b777894c33dca4f20c96949717906f" },
    Fixture { key: "validOptionalDeclared", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":["example.fixture-note@1"],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 838, sha256: "aa08595cb41a88d8947ede650c62950139f29e47badd3d65905d6a539d1ed56d" },
    Fixture { key: "validOptionalDocumentBag", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","extensionData":{"example.fixture-note@1":{"note":"quiet","values":[1,true]}},"format":"solace.document","formatVersion":1,"optionalFeatures":["example.fixture-note@1"],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 916, sha256: "7f2433a22759d3c83e4e80d329b5bba6184bbf721d0af6fd777f30fa45c9fa64" },
    Fixture { key: "validOptionalBlockBag", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"extensionData":{"example.fixture-note@1":{"note":"quiet","values":[1,true]}},"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":["example.fixture-note@1"],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 916, sha256: "b536a55d9ad5be4d15914c7cb41374e2f5b4806cd85995e365e048a1e8bd8d26" },
    Fixture { key: "undeclaredBag", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1","extensionData":{"example.fixture-note@1":{"note":"quiet","values":[1,true]}}}"##, bytes: 892, sha256: "d7ceeda88ecaf535d12c5ad641d5951e511c7143fbe844e42684b3af2f930765" },
    Fixture { key: "optionalMalformedBag", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":["example.fixture-note@1"],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1","extensionData":[]}"##, bytes: 857, sha256: "4a2180a580aa2e474539f3e17c23921ab5e466ece503b16bf749612fb1a9c01b" },
    Fixture { key: "optionalDuplicateDeclaration", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":["example.fixture-note@1","example.fixture-note@1"],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.native-callout","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 863, sha256: "069767e1051395965697811246c243673c03205b3e60033aa385b0043667bb80" },
    Fixture { key: "ordinaryReviewOptional", source: br##"{"blocks":[{"blockId":"C","childIds":["T","B"],"properties":{},"type":"group"},{"blockId":"T","childIds":[],"markRuns":[],"properties":{"level":2},"text":"Title","type":"heading"},{"blockId":"B","childIds":["P","N"],"properties":{},"type":"group"},{"blockId":"P","childIds":[],"markRuns":[],"properties":{},"text":"body","type":"paragraph"},{"blockId":"N","childIds":["Q"],"properties":{},"type":"group"},{"blockId":"Q","childIds":[],"markRuns":[],"properties":{},"text":"nest","type":"paragraph"}],"documentId":"original-callout-stage-d","encoding":"utf8-json","extensionData":{"example.fixture-note@1":{"note":"quiet","values":[1,true]}},"format":"solace.document","formatVersion":1,"optionalFeatures":["example.fixture-note@1"],"requiredFeatures":[],"rootChildIds":["C"],"schema":{"id":"solace.review-core","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"}"##, bytes: 913, sha256: "20ec5d9db5a7fa1c431dc268440767bd65528bd348cec3a2c27a2b661288fda5" },
];

fn fixture(key: &str) -> &'static Fixture {
    FIXTURES.iter().find(|f| f.key == key).unwrap()
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
fn assert_literal(actual: &[u8], key: &str) {
    let want = fixture(key);
    assert_eq!(actual, want.source);
    assert_eq!(actual.len(), want.bytes);
    assert_eq!(hex(&Sha256::digest(actual)), want.sha256);
}
fn id(name: &str) -> BlockId {
    BlockId::new(name).unwrap()
}
fn document() -> DocumentId {
    DocumentId::new("original-callout-stage-d").unwrap()
}
fn revision(n: u64) -> Revision {
    Revision::from_bridge_v1_bytes(n.to_le_bytes())
}

type Row = (
    &'static str,
    BlockType,
    Option<&'static str>,
    Option<u8>,
    &'static [&'static str],
);
const INITIAL: &[Row] = &[
    ("C", Group, None, None, &["T", "B"]),
    ("T", Heading, Some("Title"), Some(2), &[]),
    ("B", Group, None, None, &["P", "N"]),
    ("P", Paragraph, Some("body"), None, &[]),
    ("N", Group, None, None, &["Q"]),
    ("Q", Paragraph, Some("nest"), None, &[]),
];
const FINAL: &[Row] = &[
    ("C", Group, None, None, &["T", "B"]),
    ("T", Heading, Some("Title"), Some(2), &[]),
    ("B", Group, None, None, &["P", "Q", "N"]),
    ("P", Paragraph, Some("body!"), None, &[]),
    ("Q", Paragraph, Some("nest"), None, &[]),
    ("N", Group, None, None, &["R"]),
    ("R", Paragraph, Some("next"), None, &[]),
];
const MISSINGTITLE: &[Row] = &[
    ("C", Group, None, None, &["B"]),
    ("B", Group, None, None, &["P", "N"]),
    ("P", Paragraph, Some("body"), None, &[]),
    ("N", Group, None, None, &["Q"]),
    ("Q", Paragraph, Some("nest"), None, &[]),
];
const EMPTYTITLE: &[Row] = &[
    ("C", Group, None, None, &["T", "B"]),
    ("T", Heading, Some(""), Some(2), &[]),
    ("B", Group, None, None, &["P", "N"]),
    ("P", Paragraph, Some("body"), None, &[]),
    ("N", Group, None, None, &["Q"]),
    ("Q", Paragraph, Some("nest"), None, &[]),
];
const SWAPPEDTITLE: &[Row] = &[
    ("C", Group, None, None, &["B", "T"]),
    ("T", Heading, Some("Title"), Some(2), &[]),
    ("B", Group, None, None, &["P", "N"]),
    ("P", Paragraph, Some("body"), None, &[]),
    ("N", Group, None, None, &["Q"]),
    ("Q", Paragraph, Some("nest"), None, &[]),
];
const OVERCAPBODY: &[Row] = &[
    ("C", Group, None, None, &["T", "B"]),
    ("T", Heading, Some("Title"), Some(2), &[]),
    (
        "B",
        Group,
        None,
        None,
        &["P", "S1", "S2", "S3", "S4", "S5", "S6", "S7", "S8", "N"],
    ),
    ("P", Paragraph, Some("body"), None, &[]),
    ("N", Group, None, None, &["Q"]),
    ("Q", Paragraph, Some("nest"), None, &[]),
    ("S1", Paragraph, Some("extra"), None, &[]),
    ("S2", Paragraph, Some("extra"), None, &[]),
    ("S3", Paragraph, Some("extra"), None, &[]),
    ("S4", Paragraph, Some("extra"), None, &[]),
    ("S5", Paragraph, Some("extra"), None, &[]),
    ("S6", Paragraph, Some("extra"), None, &[]),
    ("S7", Paragraph, Some("extra"), None, &[]),
    ("S8", Paragraph, Some("extra"), None, &[]),
];

fn inputs(rows: &[Row]) -> Vec<SchemaBlockInput> {
    rows.iter()
        .map(|&(name, kind, text, level, children)| SchemaBlockInput {
            id: id(name),
            block_type: match kind {
                Group => "group",
                Heading => "heading",
                Paragraph => "paragraph",
            }
            .into(),
            properties: level
                .map(|n| vec![("level".into(), PropertyValue::Integer(i64::from(n)))])
                .unwrap_or_default(),
            child_ids: children.iter().map(|name| id(name)).collect(),
            text: text.map(|value| RichText::try_new(value.into(), vec![]).unwrap()),
        })
        .collect()
}
fn factory() -> NativeCalloutSchema {
    let f = NativeCalloutSchema::new().unwrap();
    assert_eq!(
        f.schema_identity(),
        &SchemaIdentity::new("solace.native-callout", 1).unwrap()
    );
    assert_eq!(f.validation_profile(), CORE_VALIDATION_PROFILE);
    f
}
fn direct(
    f: &NativeCalloutSchema,
    rows: &[Row],
) -> Result<ConstrainedTransactionSession, NativeConstraintAdmissionError> {
    f.admit_session(document(), Revision::initial(), vec![id("C")], inputs(rows))
}
fn model(view: &ConstrainedSnapshotView, number: u64, rows: &[Row]) {
    assert_eq!(
        view.schema_identity(),
        &SchemaIdentity::new("solace.native-callout", 1).unwrap()
    );
    assert_eq!(view.validation_profile(), CORE_VALIDATION_PROFILE);
    let model = view.model();
    assert_eq!(model.document_id(), &document());
    assert_eq!(model.revision(), revision(number));
    assert_eq!(model.root_child_ids(), &[id("C")]);
    assert_eq!(model.blocks().len(), rows.len());
    for (block, &(name, kind, text, level, children)) in model.blocks().iter().zip(rows) {
        assert_eq!(block.id(), &id(name));
        assert_eq!(block.block_type(), kind);
        assert_eq!(block.text(), text);
        let props = level
            .map(|n| BlockProperties::Heading {
                level: HeadingLevel::new(n).unwrap(),
            })
            .unwrap_or(BlockProperties::Empty);
        assert_eq!(block.properties(), props);
        assert_eq!(
            block
                .child_ids()
                .iter()
                .map(BlockId::as_str)
                .collect::<Vec<_>>(),
            children
        );
        assert!(block.rich_text().is_none_or(|rich| rich.runs().is_empty()));
    }
}
fn initial_owner(s: &ConstrainedTransactionSession, rows: &[Row]) {
    model(&s.view(), 0, rows);
    let c = s.context();
    assert_eq!(c.document_id, document());
    assert_eq!(c.base_revision, Revision::initial());
    assert_eq!(c.schema_identity.id(), "solace.native-callout");
    assert_eq!(c.schema_identity.version(), 1);
    assert_eq!(c.validation_profile, CORE_VALIDATION_PROFILE);
    let history = s.history_summary();
    assert_eq!((history.undo_groups, history.redo_groups), (0, 0));
    assert!(s.undo_top().is_none() && s.redo_top().is_none());
    assert!(
        s.history_handoffs().entries().is_empty() && s.outbound_handoffs().entries().is_empty()
    );
}
fn encode_checked(f: &NativeCalloutSchema, v: &ConstrainedSnapshotView, key: &str) {
    let b = encode_native_callout_snapshot(v, f, EncodeTarget::v1()).unwrap();
    assert_literal(&b, key);
    println!(
        "CORE032D_BYTES {key} bytes={} sha256={}",
        b.len(),
        hex(&Sha256::digest(&b))
    );
}
fn source_session(
    f: &NativeCalloutSchema,
    key: &str,
    rows: &[Row],
) -> ConstrainedTransactionSession {
    let source = fixture(key).source;
    let value = decode_native_callout_snapshot(source, f).unwrap();
    assert_literal(value.source_bytes(), key);
    assert_eq!(value.source_bytes().as_ptr(), source.as_ptr());
    let session = value.into_session();
    initial_owner(&session, rows);
    session
}
fn move_block(name: &str, parent: &str, index: usize) -> Operation {
    Operation::Move {
        target: MoveTarget::Block(id(name)),
        parent: Parent::Block(id(parent)),
        index,
    }
}
#[test]
fn independent_literal_source_hashes() {
    assert_eq!(FIXTURES.len(), 28);
    for f in FIXTURES {
        assert_literal(f.source, f.key);
        println!(
            "CORE032D_SOURCE {} bytes={} sha256={}",
            f.key,
            f.source.len(),
            hex(&Sha256::digest(f.source))
        );
    }
}
#[test]
fn actual_native_direct_and_explicit_codec_roundtrip_same_fixed_policy() {
    let f = factory();
    let initial = direct(&f, INITIAL).unwrap();
    initial_owner(&initial, INITIAL);
    let direct_view = initial.view();
    encode_checked(&f, &direct_view, "initialCanonical");
    println!(
        "CORE032D_CASE explicit-candidate-direct-initial revision=0 schema={}",
        initial.context().schema_identity.id()
    );
    let mut s = source_session(&f, "initialCanonical", INITIAL);
    let c0 = s.context();
    assert!(!initial.context().same_lineage(&c0));
    let held = s.view();
    encode_checked(&f, &held, "initialCanonical");
    println!(
        "CORE032D_CASE explicit-candidate-decode-canonical actual_source_bytes={} fresh_lineage=true revision=0",
        fixture("initialCanonical").source.len()
    );
    let alt = source_session(&f, "alternateInput", INITIAL);
    assert!(!alt.context().same_lineage(&c0));
    assert!(!alt.context().same_lineage(&initial.context()));
    assert_ne!(
        fixture("alternateInput").source,
        fixture("initialCanonical").source
    );
    encode_checked(&f, &alt.view(), "initialCanonical");
    println!(
        "CORE032D_CASE explicit-decode-shuffled-pretty actual_source_bytes={} canonical=true",
        fixture("alternateInput").source.len()
    );
    let select = SelectionRequest::Caret(AnchorRequest::new(
        c0.clone(),
        id("P"),
        TextOffset::new(OffsetUnit::Utf8Byte, 4),
        Affinity::After,
    ));
    let result = s
        .apply_with_selection(
            TransactionBatch {
                context: c0.clone(),
                operations: vec![
                    move_block("T", "C", 1),
                    move_block("T", "C", 0),
                    Operation::ReplaceText {
                        target: id("P"),
                        start_byte: 4,
                        end_byte: 4,
                        text: "!".into(),
                    },
                    Operation::Insert {
                        parent: Parent::Block(id("N")),
                        index: 1,
                        block: Block::paragraph(id("R"), "next".into()),
                    },
                    move_block("Q", "B", 1),
                ],
            },
            select,
        )
        .unwrap();
    let c1 = s.context();
    assert!(c0.same_lineage(&c1));
    assert_eq!(c1.base_revision, revision(1));
    assert!(result.selection().context().same_lineage(&c1));
    assert_eq!(result.selection().context().base_revision, revision(1));
    let SelectionMapping::MappedCaret(caret) = result.selection().mapping() else {
        panic!("actual mapped caret")
    };
    let offset = caret.boundary();
    assert_eq!(caret.block_id(), &id("P"));
    assert_eq!(
        (
            offset.utf8_byte(),
            offset.utf16_code_unit(),
            offset.grapheme_ordinal()
        ),
        (5, 5, 5)
    );
    assert_eq!(caret.affinity(), Affinity::After);
    let TransactionOutcome::Changed(delta) = result.transaction() else {
        panic!("actual change")
    };
    assert_eq!(delta.effects().len(), 5);
    assert_eq!(delta.base_revision(), revision(0));
    assert_eq!(delta.revision(), revision(1));
    let h = s.history_summary();
    assert_eq!((h.undo_groups, h.redo_groups), (1, 0));
    assert_eq!(s.history_handoffs().entries().len(), 1);
    assert_eq!(s.outbound_handoffs().entries().len(), 1);
    assert!(Arc::ptr_eq(
        delta,
        s.history_handoffs().entries().back().unwrap()
    ));
    assert!(Arc::ptr_eq(
        delta,
        s.outbound_handoffs().entries().back().unwrap()
    ));
    let final_view = s.view();
    model(&final_view, 1, FINAL);
    model(&held, 0, INITIAL);
    model(&direct_view, 0, INITIAL);
    encode_checked(&f, &final_view, "finalCanonical");
    println!(
        "CORE032D_CASE native-checked-five-op-edit actual_effects={} caret={}/{}/{} undo={} history={} outbound={}",
        delta.effects().len(),
        offset.utf8_byte(),
        offset.utf16_code_unit(),
        offset.grapheme_ordinal(),
        h.undo_groups,
        s.history_handoffs().entries().len(),
        s.outbound_handoffs().entries().len()
    );
    let fresh = source_session(&f, "finalCanonical", FINAL);
    assert!(!fresh.context().same_lineage(&c1));
    encode_checked(&f, &fresh.view(), "finalCanonical");
    model(&s.view(), 1, FINAL);
    assert!(std::ptr::eq(final_view.model(), s.view().model()));
    assert_eq!(s.history_summary(), h);
    assert!(Arc::ptr_eq(
        delta,
        s.history_handoffs().entries().back().unwrap()
    ));
    assert!(Arc::ptr_eq(
        delta,
        s.outbound_handoffs().entries().back().unwrap()
    ));
    println!(
        "CORE032D_CASE fresh-explicit-final-reimport revision=0 fresh_lineage=true history_empty=true old_model_retained=true"
    );
}
type OrdinaryReason = (&'static str, &'static str, &'static str);
fn assert_decode(error: DecodeError, want: OrdinaryReason) {
    let DecodeError::Rejected(d) = error else {
        panic!("typed rejected diagnostic")
    };
    assert_eq!((d.class().id(), d.reason(), d.profile()), want);
    assert!(d.limit().is_none());
}
fn local_constraints() -> CompiledConstraints {
    fn slot(name: &str, min: usize, max: usize) -> Slot {
        Slot {
            allowed: vec![name.into()],
            min,
            max,
            fallback: if min > 0 { vec![name.into()] } else { vec![] },
        }
    }
    fn role(name: &str, kind: BlockType, nonempty_text: bool, slots: Vec<Slot>) -> Role {
        Role {
            name: name.into(),
            kind,
            nonempty_text,
            slots,
        }
    }
    CompiledConstraints::compile(&Definition {
        root: "Callout".into(),
        roles: vec![
            role(
                "Callout",
                Group,
                false,
                vec![slot("Title", 1, 1), slot("Body", 1, 1)],
            ),
            role("Title", Heading, true, vec![]),
            role(
                "Body",
                Group,
                false,
                vec![slot("Paragraph", 1, 8), slot("Nested", 0, 4)],
            ),
            role("Nested", Group, false, vec![slot("Paragraph", 1, 8)]),
            role("Paragraph", Paragraph, false, vec![]),
        ],
    })
    .unwrap()
}
#[test]
fn default_codec_preview_opaque_and_explicit_writer_boundaries() {
    let f = factory();
    let src = fixture("ordinaryReviewInitialCanonical").source;
    let DecodedEnvelope::Editable(ordinary) = decode_snapshot(src).unwrap() else {
        panic!("ordinary review must remain editable")
    };
    assert_literal(ordinary.source_bytes(), "ordinaryReviewInitialCanonical");
    assert_eq!(ordinary.source_bytes().as_ptr(), src.as_ptr());
    assert_eq!(
        ordinary.snapshot().schema_identity(),
        &SchemaIdentity::new("solace.review-core", 1).unwrap()
    );
    assert_eq!(
        ordinary.snapshot().validation_profile(),
        CORE_VALIDATION_PROFILE
    );
    assert_literal(
        &encode_snapshot(ordinary.snapshot(), EncodeTarget::v1()).unwrap(),
        "ordinaryReviewInitialCanonical",
    );
    println!(
        "CORE032D_CASE ordinary-known-review-unchanged actual=Editable bytes={}",
        src.len()
    );
    let ordinary_view =
        ConstrainedTransactionSession::new(ordinary.into_snapshot(), local_constraints()).unwrap();
    let optional_src = fixture("ordinaryReviewOptional").source;
    let DecodedEnvelope::InspectionOnly(optional) = decode_snapshot(optional_src).unwrap() else {
        panic!("optional review must remain inspection only")
    };
    assert_literal(optional.source_bytes(), "ordinaryReviewOptional");
    assert_eq!(optional.source_bytes().as_ptr(), optional_src.as_ptr());
    assert_eq!(optional.optional_features(), &["example.fixture-note@1"]);
    assert_eq!(optional.opaque_entries().len(), 1);
    let bag = &optional.opaque_entries()[0];
    assert_eq!(bag.association(), &OpaqueAssociation::Document);
    assert_eq!(bag.feature_token(), "example.fixture-note@1");
    assert_eq!(
        bag.canonical_value_bytes(),
        br#"{"note":"quiet","values":[1,true]}"#
    );
    println!(
        "CORE032D_CASE ordinary-known-review-optional-existing-unchanged actual=InspectionOnly optional={:?}",
        optional.optional_features()
    );
    let unsupported = (
        "schema-mismatch",
        "unsupported-schema",
        "portable-format-v1",
    );
    let src = fixture("initialCanonical").source;
    let error = decode_snapshot(src)
        .err()
        .expect("default must refuse fixed candidate");
    assert_decode(error, unsupported);
    println!("CORE032D_CASE default-candidate-decode-refused actual={error:?}");
    let preview = preview_import(src);
    assert_eq!(preview.outcome(), PreviewOutcome::RejectedUnsupported);
    assert_decode(preview.diagnostic().unwrap(), unsupported);
    println!(
        "CORE032D_CASE default-candidate-preview-refused outcome={:?}",
        preview.outcome()
    );
    let error =
        encode_native_callout_snapshot(&ordinary_view.view(), &f, EncodeTarget::v1()).unwrap_err();
    assert_eq!(error, EncodeError::UnsupportedSchema);
    println!("CORE032D_CASE explicit-candidate-encode-stageB-review-view-refused actual={error:?}");
    let s = direct(&f, INITIAL).unwrap();
    let held = s.view();
    let cases = [
        (
            "candidate-target-required",
            EncodeTarget {
                required_features: &["example.fixture-note@1"],
                ..EncodeTarget::v1()
            },
            EncodeError::UnsupportedRequiredFeature,
        ),
        (
            "candidate-target-optional",
            EncodeTarget {
                optional_features: &["example.fixture-note@1"],
                ..EncodeTarget::v1()
            },
            EncodeError::OpaqueExtensionPreservationRequired,
        ),
        (
            "candidate-wrong-target-version",
            EncodeTarget {
                format_version: 2,
                ..EncodeTarget::v1()
            },
            EncodeError::UnsupportedFormatVersion,
        ),
    ];
    for (label, target, want) in cases {
        let error = encode_native_callout_snapshot(&held, &f, target).unwrap_err();
        assert_eq!(error, want);
        println!("CORE032D_ENCODE_REFUSAL {label} actual={error:?}");
    }
    initial_owner(&s, INITIAL);
    assert!(std::ptr::eq(held.model(), s.view().model()));
    encode_checked(&f, &held, "initialCanonical");
}
enum ExpectedRefusal {
    Ordinary(OrdinaryReason),
    Constraint(Diagnostic, &'static [Row]),
    UnsupportedOptional,
}
const REFUSALS: &[(&str, &str, ExpectedRefusal)] = &[
    (
        "wrong-candidate-schema",
        "wrongSchema",
        ExpectedRefusal::Ordinary((
            "schema-mismatch",
            "unsupported-schema",
            "portable-format-v1",
        )),
    ),
    (
        "explicit-candidate-review-schema-refused",
        "explicitReviewSchema",
        ExpectedRefusal::Ordinary((
            "schema-mismatch",
            "unsupported-schema",
            "portable-format-v1",
        )),
    ),
    (
        "wrong-candidate-schema-version",
        "wrongSchemaVersion",
        ExpectedRefusal::Ordinary((
            "schema-mismatch",
            "unsupported-schema",
            "portable-format-v1",
        )),
    ),
    (
        "wrong-format-version",
        "wrongFormatVersion",
        ExpectedRefusal::Ordinary((
            "schema-mismatch",
            "unsupported-format-version",
            "portable-format-v1",
        )),
    ),
    (
        "wrong-validation-profile",
        "wrongProfile",
        ExpectedRefusal::Ordinary((
            "schema-mismatch",
            "unsupported-validation-profile",
            "portable-format-v1",
        )),
    ),
    (
        "wrong-segmentation-profile",
        "wrongSegmentation",
        ExpectedRefusal::Ordinary((
            "schema-mismatch",
            "unsupported-segmentation-profile",
            "portable-format-v1",
        )),
    ),
    (
        "wrong-encoding",
        "wrongEncoding",
        ExpectedRefusal::Ordinary((
            "schema-mismatch",
            "unsupported-format-encoding",
            "portable-format-v1",
        )),
    ),
    (
        "missing-title",
        "missingTitle",
        ExpectedRefusal::Constraint(
            Diagnostic {
                phase: Phase::Validate,
                reason: Reason::MissingRequiredSlot,
                role: Some(1),
                slot: Some(0),
                preorder: Some(0),
                next_child: Some(0),
            },
            MISSINGTITLE,
        ),
    ),
    (
        "empty-title",
        "emptyTitle",
        ExpectedRefusal::Constraint(
            Diagnostic {
                phase: Phase::Validate,
                reason: Reason::TitleTextRequired,
                role: Some(4),
                slot: None,
                preorder: Some(1),
                next_child: None,
            },
            EMPTYTITLE,
        ),
    ),
    (
        "swapped-title-body",
        "swappedTitle",
        ExpectedRefusal::Constraint(
            Diagnostic {
                phase: Phase::Validate,
                reason: Reason::MissingRequiredSlot,
                role: Some(1),
                slot: Some(0),
                preorder: Some(0),
                next_child: Some(0),
            },
            SWAPPEDTITLE,
        ),
    ),
    (
        "ninth-body-paragraph",
        "overcapBody",
        ExpectedRefusal::Constraint(
            Diagnostic {
                phase: Phase::Validate,
                reason: Reason::CardinalityExceeded,
                role: Some(0),
                slot: Some(0),
                preorder: Some(2),
                next_child: Some(8),
            },
            OVERCAPBODY,
        ),
    ),
    (
        "unknown-block-type",
        "unknownBlockType",
        ExpectedRefusal::Ordinary((
            "schema-mismatch",
            "unknown-block-type",
            "core-validation-v1",
        )),
    ),
    (
        "duplicate-envelope-field",
        "duplicateEnvelopeField",
        ExpectedRefusal::Ordinary((
            "malformed-data",
            "duplicate-property-key",
            "portable-format-v1",
        )),
    ),
    (
        "malformed-block-array",
        "malformedBlocks",
        ExpectedRefusal::Ordinary((
            "malformed-data",
            "invalid-field-shape",
            "portable-format-v1",
        )),
    ),
    (
        "unknown-top-field",
        "unknownTopField",
        ExpectedRefusal::Ordinary((
            "schema-mismatch",
            "unsupported-format-field",
            "portable-format-v1",
        )),
    ),
    (
        "required-feature-unsupported",
        "requiredFeature",
        ExpectedRefusal::Ordinary((
            "schema-mismatch",
            "unsupported-required-feature",
            "portable-format-v1",
        )),
    ),
    (
        "valid-optional-only-declared",
        "validOptionalDeclared",
        ExpectedRefusal::UnsupportedOptional,
    ),
    (
        "valid-optional-document-sidecar",
        "validOptionalDocumentBag",
        ExpectedRefusal::UnsupportedOptional,
    ),
    (
        "valid-optional-block-sidecar",
        "validOptionalBlockBag",
        ExpectedRefusal::UnsupportedOptional,
    ),
    (
        "undeclared-extension-bag",
        "undeclaredBag",
        ExpectedRefusal::Ordinary((
            "malformed-data",
            "invalid-field-shape",
            "portable-format-v1",
        )),
    ),
    (
        "malformed-declared-optional-bag",
        "optionalMalformedBag",
        ExpectedRefusal::Ordinary((
            "malformed-data",
            "invalid-field-shape",
            "portable-format-v1",
        )),
    ),
    (
        "duplicate-optional-declaration",
        "optionalDuplicateDeclaration",
        ExpectedRefusal::Ordinary((
            "malformed-data",
            "invalid-field-shape",
            "portable-format-v1",
        )),
    ),
];
#[test]
fn explicit_codec_refuses_exact_header_shape_and_same_native_constraints() {
    let f = factory();
    assert_eq!(REFUSALS.len(), 22);
    for (label, key, want) in REFUSALS {
        let src = fixture(key).source;
        let error = decode_native_callout_snapshot(src, &f)
            .err()
            .expect("no admitted native candidate");
        match (want, error) {
            (ExpectedRefusal::Ordinary(expected), NativeCalloutDecodeError::Decode(actual)) => {
                assert_decode(actual, *expected);
                println!("CORE032D_DECODE_REFUSAL {label} actual={actual:?}");
            }
            (
                ExpectedRefusal::Constraint(expected, rows),
                NativeCalloutDecodeError::Constraint(actual),
            ) => {
                assert_eq!(&actual, expected);
                let direct_error = direct(&f, rows)
                    .err()
                    .expect("native direct must also refuse");
                assert_eq!(
                    direct_error,
                    NativeConstraintAdmissionError::Constraint(actual)
                );
                println!("CORE032D_DECODE_REFUSAL {label} actual={error:?} direct_same=true");
            }
            (
                ExpectedRefusal::UnsupportedOptional,
                NativeCalloutDecodeError::UnsupportedOptional,
            ) => {
                println!("CORE032D_DECODE_REFUSAL {label} actual={error:?}");
            }
            _ => panic!("unexpected typed native error {label}: {error:?}"),
        }
    }
}
