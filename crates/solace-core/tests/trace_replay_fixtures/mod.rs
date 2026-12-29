//! Original synthetic CORE026 oracle v1. Hand-authored before replay.
//! No production engine call, generated observation, or external data.
pub const FIXTURE_ID: &str = "native-mixed-engine-trace";
pub const REVISION: u32 = 1;
pub const DOCUMENT_ID: &str = "doc-native-mixed";
pub const ROOTS: &str = "G1,G2,H1";
pub const SCHEMA: &str = "solace.review-core@1";
pub const PROFILE: &str = "core-validation-v1";
pub const SEGMENTATION: &str = "uax29-17.0.0-default-egc";

#[derive(Clone, Copy, Debug)]
pub struct BlockLit {
    pub id: &'static str,
    pub parent: &'static str,
    pub kind: &'static str,
    pub properties: &'static str,
    pub children: &'static str,
    pub text: &'static str,
    pub marks: &'static str,
}
const fn block(
    id: &'static str,
    parent: &'static str,
    kind: &'static str,
    properties: &'static str,
    children: &'static str,
    text: &'static str,
    marks: &'static str,
) -> BlockLit {
    BlockLit {
        id,
        parent,
        kind,
        properties,
        children,
        text,
        marks,
    }
}
const G1: BlockLit = block("G1", "root", "group", "-", "P1", "-", "-");
const P1: BlockLit = block("P1", "G1", "paragraph", "-", "-", "alpha", "-");
const G2: BlockLit = block("G2", "root", "group", "-", "P2", "-", "-");
const P2: BlockLit = block("P2", "G2", "paragraph", "-", "-", "keep", "-");
const H1: BlockLit = block("H1", "root", "heading", "level=2", "-", "Notes", "-");
const G1_B: BlockLit = block("G1", "root", "group", "-", "P1,G3", "-", "-");
const G3_B: BlockLit = block("G3", "G1", "group", "-", "P3", "-", "-");
const G3_C: BlockLit = block("G3", "G2", "group", "-", "P3", "-", "-");
const P3: BlockLit = block("P3", "G3", "paragraph", "-", "-", "solar ink", "-");
const G2_C: BlockLit = block("G2", "root", "group", "-", "G3,P2", "-", "-");
const P3_D: BlockLit = block(
    "P3",
    "G3",
    "paragraph",
    "-",
    "-",
    "solar wind",
    "0..6:emphasis;6..10:bold,emphasis",
);
const H1_F: BlockLit = block("H1", "root", "heading", "level=3", "-", "Notes", "-");

pub const A: &[BlockLit] = &[G1, P1, G2, P2, H1];
const B: &[BlockLit] = &[G1_B, P1, G3_B, P3, G2, P2, H1];
const C: &[BlockLit] = &[G1, P1, G2_C, G3_C, P3, P2, H1];
const D: &[BlockLit] = &[G1, P1, G2_C, G3_C, P3_D, P2, H1];
const E: &[BlockLit] = A;
const F: &[BlockLit] = &[G1, P1, G2_C, G3_C, P3_D, P2, H1_F];

// Endpoint: stable ID, UTF8, UTF16, EGC ordinal, affinity, adjusted,
// last mechanical byte. For these deliberately ASCII strings all units agree.
pub const CARET: &str = "caret:P1:5:5:5:After:false:5";
const RANGE9: &str = "range:Backward|anchor=P3:9:9:9:Before:false:9|focus=P3:0:0:0:After:false:0|start=P3:0:0:0:After:false:0|end=P3:9:9:9:Before:false:9";
const RANGE10: &str = "range:Backward|anchor=P3:10:10:10:Before:false:10|focus=P3:0:0:0:After:false:0|start=P3:0:0:0:After:false:0|end=P3:10:10:10:Before:false:10";
const DELETED: &str = "unresolved:Anchor:DeletedAncestor,Focus:DeletedAncestor|surviving=-";

// Independently calculated logical history v1 group charges. Original
// revision labels are never replaced by observed fresh replay revisions.
#[derive(Clone, Copy, Debug)]
pub struct Group {
    pub revision: u8,
    pub bytes: usize,
}
const I: Group = Group {
    revision: 8,
    bytes: 415,
};
const M: Group = Group {
    revision: 9,
    bytes: 453,
};
const T: Group = Group {
    revision: 10,
    bytes: 737,
};
const X: Group = Group {
    revision: 17,
    bytes: 423,
};
const P: Group = Group {
    revision: 19,
    bytes: 277,
};

#[derive(Clone, Copy, Debug)]
pub struct Checkpoint {
    pub revision: u8,
    pub blocks: &'static [BlockLit],
    pub selection: &'static str,
    pub undo: &'static [Group],
    pub redo: &'static [Group],
    pub retired: &'static str,
}
const fn cp(
    revision: u8,
    blocks: &'static [BlockLit],
    selection: &'static str,
    undo: &'static [Group],
    redo: &'static [Group],
    retired: &'static str,
) -> Checkpoint {
    Checkpoint {
        revision,
        blocks,
        selection,
        undo,
        redo,
        retired,
    }
}

#[derive(Clone, Copy, Debug)]
pub enum ExpectedResult {
    Empty,
    SelectionOnly,
    NoChange,
    Rejected {
        class: &'static str,
        reason: &'static str,
        index: Option<usize>,
    },
    Ordinary {
        affected: &'static str,
        records: &'static [&'static str],
        counts: &'static [(usize, usize, usize, usize)],
    },
    Replay {
        direction: &'static str,
        records: usize,
        affected: &'static str,
    },
}
#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub id: &'static str,
    pub after: Checkpoint,
    pub result: ExpectedResult,
}
const fn st(id: &'static str, after: Checkpoint, result: ExpectedResult) -> Step {
    Step { id, after, result }
}
use ExpectedResult::{Empty, NoChange, Ordinary, Rejected, Replay, SelectionOnly};

pub const INITIAL: Checkpoint = cp(7, A, CARET, &[], &[], "-");
const A7: Checkpoint = INITIAL;
const B8_CARET: Checkpoint = cp(8, B, CARET, &[I], &[], "-");
const B8_RANGE: Checkpoint = cp(8, B, RANGE9, &[I], &[], "-");
const C9: Checkpoint = cp(9, C, RANGE9, &[I, M], &[], "-");
const D10: Checkpoint = cp(10, D, RANGE10, &[I, M, T], &[], "-");
const C11: Checkpoint = cp(11, C, RANGE9, &[I, M], &[T], "-");
const B12: Checkpoint = cp(12, B, RANGE9, &[I], &[T, M], "-");
const A13: Checkpoint = cp(13, A, CARET, &[], &[T, M, I], "G3,P3");
const B14: Checkpoint = cp(14, B, CARET, &[I], &[T, M], "-");
const C15: Checkpoint = cp(15, C, RANGE9, &[I, M], &[T], "-");
const D16: Checkpoint = cp(16, D, RANGE10, &[I, M, T], &[], "-");
const E17: Checkpoint = cp(17, E, DELETED, &[I, M, T, X], &[], "G3,P3");
const D18: Checkpoint = cp(18, D, RANGE10, &[I, M, T], &[X], "-");
const F19: Checkpoint = cp(19, F, RANGE10, &[I, M, T, P], &[], "-");

pub const STEPS: &[Step] = &[
    st("empty-undo", A7, Empty),
    st(
        "insert-nested",
        B8_CARET,
        Ordinary {
            affected: "G3,G1,P3",
            records: &[
                "insert|G1|1|G3|group|-|-|-|-",
                "insert|G3|0|P3|paragraph|-|-|solar ink|-",
            ],
            counts: &[(0, 6, 14, 21), (1, 7, 23, 22)],
        },
    ),
    st("select-backward", B8_RANGE, SelectionOnly),
    st(
        "move-subtree",
        C9,
        Ordinary {
            affected: "G3,G1,G2",
            records: &["move|G3|G1|1|G2|0"],
            counts: &[(0, 7, 23, 22)],
        },
    ),
    st(
        "replace-and-format",
        D10,
        Ordinary {
            affected: "P3",
            records: &[
                "splice|P3|6..9|wind|-",
                "marks|P3|6..10:6..10:bold",
                "marks|P3|0..10:0..6:emphasis;6..10:bold,emphasis",
            ],
            counts: &[(0, 7, 24, 22), (1, 7, 24, 22), (2, 7, 24, 22)],
        },
    ),
    st(
        "failed-staged-duplicate",
        D10,
        Rejected {
            class: "invalid-target",
            reason: "duplicate-block-id",
            index: Some(1),
        },
    ),
    st(
        "rejected-cycle",
        D10,
        Rejected {
            class: "invalid-target",
            reason: "cycle",
            index: Some(0),
        },
    ),
    st(
        "reject-stale",
        D10,
        Rejected {
            class: "stale-revision",
            reason: "base-revision-mismatch",
            index: None,
        },
    ),
    st("legal-noop", D10, NoChange),
    st(
        "undo-format",
        C11,
        Replay {
            direction: "Undo",
            records: 3,
            affected: "P3",
        },
    ),
    st(
        "undo-move",
        B12,
        Replay {
            direction: "Undo",
            records: 1,
            affected: "G3,G1,G2",
        },
    ),
    st(
        "undo-insert",
        A13,
        Replay {
            direction: "Undo",
            records: 2,
            affected: "G3,P3,G1",
        },
    ),
    st(
        "redo-retained-refusal",
        A13,
        Rejected {
            class: "invalid-target",
            reason: "duplicate-block-id",
            index: Some(0),
        },
    ),
    st(
        "redo-insert",
        B14,
        Replay {
            direction: "Redo",
            records: 2,
            affected: "G1,G3,P3",
        },
    ),
    st(
        "redo-move",
        C15,
        Replay {
            direction: "Redo",
            records: 1,
            affected: "G3,G1,G2",
        },
    ),
    st(
        "redo-format",
        D16,
        Replay {
            direction: "Redo",
            records: 3,
            affected: "P3",
        },
    ),
    st(
        "delete-anchored",
        E17,
        Ordinary {
            affected: "G3,P3,G2",
            records: &["delete|G3|G2|0|G3,P3"],
            counts: &[(0, 5, 14, 20)],
        },
    ),
    st(
        "undo-delete",
        D18,
        Replay {
            direction: "Undo",
            records: 1,
            affected: "G2,G3,P3",
        },
    ),
    st("nochange-retains-redo", D18, NoChange),
    st(
        "divergent-property",
        F19,
        Ordinary {
            affected: "H1",
            records: &["properties|H1|level=3"],
            counts: &[(0, 7, 24, 22)],
        },
    ),
    st("redo-empty", F19, Empty),
];
