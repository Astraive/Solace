//! Test-only data transcribed mechanically from independent QA CORE021 plan.
//! Exact source SHA256 dfd67cf392e669608847f198b52ce175b31dd0849093d40017cb6df85c6b5085.
//! This is data, not a mapper, accepted driver observation, or fixture admission.
//! Specialized candidate offsets remain HOLD and cannot be used as positive mapping expectations.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AnchorLit {
    pub document: &'static str,
    pub revision: &'static str,
    pub block: &'static str,
    pub byte: i64,
    pub after: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SelectionLit {
    Unrequested,
    Caret(AnchorLit),
    Range { anchor: AnchorLit, focus: AnchorLit },
}
const fn anchor(
    document: &'static str,
    revision: &'static str,
    block: &'static str,
    byte: i64,
    after: bool,
) -> AnchorLit {
    AnchorLit {
        document,
        revision,
        block,
        byte,
        after,
    }
}
#[derive(Clone, Copy, Debug)]
pub enum OpLit {
    Text {
        target: &'static str,
        start: i64,
        end: i64,
        text: &'static str,
    },
    Move {
        target: &'static str,
        parent: Option<&'static str>,
        index: usize,
    },
    Insert {
        parent: Option<&'static str>,
        index: usize,
        id: &'static str,
        text: &'static str,
    },
    Delete(&'static str),
    Mark {
        target: &'static str,
        start: i64,
        end: i64,
        mark: &'static str,
    },
    Split {
        target: &'static str,
        byte: i64,
        new_id: &'static str,
    },
    Join {
        left: &'static str,
        right: &'static str,
        survivor: &'static str,
    },
}
#[derive(Clone, Copy, Debug)]
pub struct BlockLit {
    pub id: &'static str,
    pub kind: &'static str,
    pub text: Option<&'static str>,
    pub children: &'static [&'static str],
    pub authored_boundaries: &'static [u32],
}
#[derive(Clone, Copy, Debug)]
pub struct BaseLit {
    pub id: &'static str,
    pub document: &'static str,
    pub roots: &'static [&'static str],
    pub blocks: &'static [BlockLit],
}
#[derive(Clone, Copy, Debug)]
pub struct ExpectedLit {
    pub kind: &'static str,
    pub revision: Option<&'static str>,
    pub anchor: Option<AnchorLit>,
    pub focus: Option<AnchorLit>,
    pub normalized_start: Option<AnchorLit>,
    pub normalized_end: Option<AnchorLit>,
    pub direction: Option<&'static str>,
    pub caret_adjusted: Option<bool>,
    pub anchor_adjusted: Option<bool>,
    pub focus_adjusted: Option<bool>,
    pub mechanical_byte: Option<i64>,
    pub class: Option<&'static str>,
    pub reason: Option<&'static str>,
    pub operation_index: Option<usize>,
    pub accepted_transitions: Option<usize>,
    pub reason_meaning: Option<&'static str>,
    pub affected_roles: &'static [&'static str],
    pub surviving_endpoint: Option<AnchorLit>,
    pub source_selection: Option<SelectionLit>,
    pub prior_selection: Option<SelectionLit>,
    pub no_fallback: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct CaseLit {
    pub id: &'static str,
    pub base: &'static str,
    pub source: SelectionLit,
    pub ops: &'static [OpLit],
    pub expected: ExpectedLit,
    pub expected_text: &'static [(&'static str, &'static str)],
    pub expected_boundaries: &'static [(&'static str, &'static [u32])],
    pub expected_root: Option<&'static [&'static str]>,
    pub expected_children: &'static [(&'static str, &'static [&'static str])],
    pub expected_text_preorder: Option<&'static [&'static str]>,
    pub source_direction: Option<&'static str>,
    // Some guarded cases have deliberately unapproved candidate arithmetic. This is not a target expected value.
    pub unapproved_candidate: Option<AnchorLit>,
    pub guard_note: Option<&'static str>,
    pub intermediate: Option<IntermediateLit>,
}
#[derive(Clone, Copy, Debug)]
pub struct IntermediateLit {
    pub first_text: &'static str,
    pub first_boundaries: &'static [u32],
    pub first_mechanical_byte: i64,
    pub first_mapped_byte: i64,
    pub first_adjusted: bool,
    pub second_text: &'static str,
    pub second_mapped_byte: i64,
    pub published_transitions: usize,
}
impl ExpectedLit {
    const EMPTY: Self = Self {
        kind: "",
        revision: None,
        anchor: None,
        focus: None,
        normalized_start: None,
        normalized_end: None,
        direction: None,
        caret_adjusted: None,
        anchor_adjusted: None,
        focus_adjusted: None,
        mechanical_byte: None,
        class: None,
        reason: None,
        operation_index: None,
        accepted_transitions: None,
        reason_meaning: None,
        affected_roles: &[],
        surviving_endpoint: None,
        source_selection: None,
        prior_selection: None,
        no_fallback: false,
    };
}
impl CaseLit {
    const EMPTY: Self = Self {
        id: "",
        base: "",
        source: SelectionLit::Unrequested,
        ops: &[],
        expected: ExpectedLit::EMPTY,
        expected_text: &[],
        expected_boundaries: &[],
        expected_root: None,
        expected_children: &[],
        expected_text_preorder: None,
        source_direction: None,
        unapproved_candidate: None,
        guard_note: None,
        intermediate: None,
    };
}

pub const BASES: &[BaseLit] = &[
    BaseLit {
        id: "mixed-v1",
        document: "qa-selection-doc",
        roots: &["P1", "P2"],
        blocks: &[
            BlockLit {
                id: "P1",
                kind: "paragraph",
                text: Some("Aé👩‍💻אבZ"),
                children: &[],
                authored_boundaries: &[0, 1, 4, 15, 17, 19, 20],
            },
            BlockLit {
                id: "P2",
                kind: "paragraph",
                text: Some("keep"),
                children: &[],
                authored_boundaries: &[0, 1, 2, 3, 4],
            },
        ],
    },
    BaseLit {
        id: "compose-v1",
        document: "qa-selection-doc",
        roots: &["P1"],
        blocks: &[BlockLit {
            id: "P1",
            kind: "paragraph",
            text: Some("ab"),
            children: &[],
            authored_boundaries: &[0, 1, 2],
        }],
    },
    BaseLit {
        id: "control-seam-v1",
        document: "qa-selection-doc",
        roots: &["P1"],
        blocks: &[BlockLit {
            id: "P1",
            kind: "paragraph",
            text: Some("a\r\ńb"),
            children: &[],
            authored_boundaries: &[0, 1, 3, 5, 6],
        }],
    },
    BaseLit {
        id: "move-v1",
        document: "qa-selection-doc",
        roots: &["L", "R"],
        blocks: &[
            BlockLit {
                id: "L",
                kind: "paragraph",
                text: Some("ab"),
                children: &[],
                authored_boundaries: &[0, 1, 2],
            },
            BlockLit {
                id: "R",
                kind: "paragraph",
                text: Some("cd"),
                children: &[],
                authored_boundaries: &[0, 1, 2],
            },
        ],
    },
    BaseLit {
        id: "tree-v1",
        document: "qa-selection-doc",
        roots: &["G", "H"],
        blocks: &[
            BlockLit {
                id: "G",
                kind: "group",
                text: None,
                children: &["P1", "P2"],
                authored_boundaries: &[],
            },
            BlockLit {
                id: "P1",
                kind: "paragraph",
                text: Some("ink"),
                children: &[],
                authored_boundaries: &[0, 1, 2, 3],
            },
            BlockLit {
                id: "P2",
                kind: "paragraph",
                text: Some("note"),
                children: &[],
                authored_boundaries: &[0, 1, 2, 3, 4],
            },
            BlockLit {
                id: "H",
                kind: "group",
                text: None,
                children: &["P3"],
                authored_boundaries: &[],
            },
            BlockLit {
                id: "P3",
                kind: "paragraph",
                text: Some("other"),
                children: &[],
                authored_boundaries: &[0, 1, 2, 3, 4, 5],
            },
        ],
    },
    BaseLit {
        id: "join-seam-v1",
        document: "qa-selection-doc",
        roots: &["L", "J", "U"],
        blocks: &[
            BlockLit {
                id: "L",
                kind: "paragraph",
                text: Some("a"),
                children: &[],
                authored_boundaries: &[0, 1],
            },
            BlockLit {
                id: "J",
                kind: "paragraph",
                text: Some("́b"),
                children: &[],
                authored_boundaries: &[0, 2, 3],
            },
            BlockLit {
                id: "U",
                kind: "paragraph",
                text: Some("keep"),
                children: &[],
                authored_boundaries: &[0, 1, 2, 3, 4],
            },
        ],
    },
];

pub const ORDINARY: &[CaseLit] = &[
    CaseLit {
        id: "sel-insert-affinity-before-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 15, false)),
        ops: &[OpLit::Text {
            target: "P1",
            start: 15,
            end: 15,
            text: "!",
        }],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 15, false)),
            caret_adjusted: Some(false),
            mechanical_byte: Some(15),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "Aé👩‍💻!אבZ")],
        expected_boundaries: &[("P1", &[0, 1, 4, 15, 16, 18, 20, 21])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-insert-affinity-after-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 15, true)),
        ops: &[OpLit::Text {
            target: "P1",
            start: 15,
            end: 15,
            text: "!",
        }],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 16, true)),
            caret_adjusted: Some(false),
            mechanical_byte: Some(16),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "Aé👩‍💻!אבZ")],
        expected_boundaries: &[("P1", &[0, 1, 4, 15, 16, 18, 20, 21])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-insert-backward-unicode-v1",
        base: "mixed-v1",
        source: SelectionLit::Range {
            anchor: anchor("qa-selection-doc", "R", "P1", 19, true),
            focus: anchor("qa-selection-doc", "R", "P1", 4, false),
        },
        ops: &[OpLit::Text {
            target: "P1",
            start: 15,
            end: 15,
            text: "!",
        }],
        expected: ExpectedLit {
            kind: "MappedRange",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 20, true)),
            focus: Some(anchor("qa-selection-doc", "successor(R)", "P1", 4, false)),
            normalized_start: Some(anchor("qa-selection-doc", "successor(R)", "P1", 4, false)),
            normalized_end: Some(anchor("qa-selection-doc", "successor(R)", "P1", 20, true)),
            direction: Some("backward"),
            anchor_adjusted: Some(false),
            focus_adjusted: Some(false),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "Aé👩‍💻!אבZ")],
        expected_boundaries: &[("P1", &[0, 1, 4, 15, 16, 18, 20, 21])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-replace-before-range-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 1, false)),
        ops: &[OpLit::Text {
            target: "P1",
            start: 4,
            end: 17,
            text: "Q",
        }],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 1, false)),
            caret_adjusted: Some(false),
            mechanical_byte: Some(1),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "AéQבZ")],
        expected_boundaries: &[("P1", &[0, 1, 4, 5, 7, 8])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-replace-inside-before-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 15, false)),
        ops: &[OpLit::Text {
            target: "P1",
            start: 4,
            end: 17,
            text: "Q",
        }],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 4, false)),
            caret_adjusted: Some(false),
            mechanical_byte: Some(4),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "AéQבZ")],
        expected_boundaries: &[("P1", &[0, 1, 4, 5, 7, 8])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-replace-inside-after-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 15, true)),
        ops: &[OpLit::Text {
            target: "P1",
            start: 4,
            end: 17,
            text: "Q",
        }],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 5, true)),
            caret_adjusted: Some(false),
            mechanical_byte: Some(5),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "AéQבZ")],
        expected_boundaries: &[("P1", &[0, 1, 4, 5, 7, 8])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-replace-trailing-before-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 17, false)),
        ops: &[OpLit::Text {
            target: "P1",
            start: 4,
            end: 17,
            text: "Q",
        }],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 5, false)),
            caret_adjusted: Some(false),
            mechanical_byte: Some(5),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "AéQבZ")],
        expected_boundaries: &[("P1", &[0, 1, 4, 5, 7, 8])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-replace-trailing-after-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 17, true)),
        ops: &[OpLit::Text {
            target: "P1",
            start: 4,
            end: 17,
            text: "Q",
        }],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 5, true)),
            caret_adjusted: Some(false),
            mechanical_byte: Some(5),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "AéQבZ")],
        expected_boundaries: &[("P1", &[0, 1, 4, 5, 7, 8])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-replace-suffix-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 19, true)),
        ops: &[OpLit::Text {
            target: "P1",
            start: 4,
            end: 17,
            text: "Q",
        }],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 7, true)),
            caret_adjusted: Some(false),
            mechanical_byte: Some(7),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "AéQבZ")],
        expected_boundaries: &[("P1", &[0, 1, 4, 5, 7, 8])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-delete-text-15-before-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 15, false)),
        ops: &[OpLit::Text {
            target: "P1",
            start: 4,
            end: 17,
            text: "",
        }],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 4, false)),
            caret_adjusted: Some(false),
            mechanical_byte: Some(4),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "AéבZ")],
        expected_boundaries: &[("P1", &[0, 1, 4, 6, 7])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-delete-text-15-after-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 15, true)),
        ops: &[OpLit::Text {
            target: "P1",
            start: 4,
            end: 17,
            text: "",
        }],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 4, true)),
            caret_adjusted: Some(false),
            mechanical_byte: Some(4),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "AéבZ")],
        expected_boundaries: &[("P1", &[0, 1, 4, 6, 7])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-delete-text-17-before-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 17, false)),
        ops: &[OpLit::Text {
            target: "P1",
            start: 4,
            end: 17,
            text: "",
        }],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 4, false)),
            caret_adjusted: Some(false),
            mechanical_byte: Some(4),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "AéבZ")],
        expected_boundaries: &[("P1", &[0, 1, 4, 6, 7])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-delete-text-17-after-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 17, true)),
        ops: &[OpLit::Text {
            target: "P1",
            start: 4,
            end: 17,
            text: "",
        }],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 4, true)),
            caret_adjusted: Some(false),
            mechanical_byte: Some(4),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "AéבZ")],
        expected_boundaries: &[("P1", &[0, 1, 4, 6, 7])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-delete-text-backward-v1",
        base: "mixed-v1",
        source: SelectionLit::Range {
            anchor: anchor("qa-selection-doc", "R", "P1", 19, true),
            focus: anchor("qa-selection-doc", "R", "P1", 4, false),
        },
        ops: &[OpLit::Text {
            target: "P1",
            start: 4,
            end: 17,
            text: "",
        }],
        expected: ExpectedLit {
            kind: "MappedRange",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 6, true)),
            focus: Some(anchor("qa-selection-doc", "successor(R)", "P1", 4, false)),
            normalized_start: Some(anchor("qa-selection-doc", "successor(R)", "P1", 4, false)),
            normalized_end: Some(anchor("qa-selection-doc", "successor(R)", "P1", 6, true)),
            direction: Some("backward"),
            anchor_adjusted: Some(false),
            focus_adjusted: Some(false),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "AéבZ")],
        expected_boundaries: &[("P1", &[0, 1, 4, 6, 7])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-collapse-focus-affinity-v1",
        base: "mixed-v1",
        source: SelectionLit::Range {
            anchor: anchor("qa-selection-doc", "R", "P1", 17, false),
            focus: anchor("qa-selection-doc", "R", "P1", 15, true),
        },
        ops: &[OpLit::Text {
            target: "P1",
            start: 4,
            end: 17,
            text: "",
        }],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 4, true)),
            caret_adjusted: Some(false),
            mechanical_byte: Some(4),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "AéבZ")],
        expected_boundaries: &[("P1", &[0, 1, 4, 6, 7])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-resegment-combining-before-v1",
        base: "compose-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 1, false)),
        ops: &[OpLit::Text {
            target: "P1",
            start: 1,
            end: 1,
            text: "́",
        }],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 0, false)),
            caret_adjusted: Some(true),
            mechanical_byte: Some(1),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "áb")],
        expected_boundaries: &[("P1", &[0, 3, 4])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-resegment-combining-after-v1",
        base: "compose-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 1, true)),
        ops: &[OpLit::Text {
            target: "P1",
            start: 1,
            end: 1,
            text: "́",
        }],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 3, true)),
            caret_adjusted: Some(false),
            mechanical_byte: Some(3),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "áb")],
        expected_boundaries: &[("P1", &[0, 3, 4])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-resegment-delete-crlf-before-v1",
        base: "control-seam-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 3, false)),
        ops: &[OpLit::Text {
            target: "P1",
            start: 1,
            end: 3,
            text: "",
        }],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 0, false)),
            caret_adjusted: Some(true),
            mechanical_byte: Some(1),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "áb")],
        expected_boundaries: &[("P1", &[0, 3, 4])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-resegment-delete-crlf-after-v1",
        base: "control-seam-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 3, true)),
        ops: &[OpLit::Text {
            target: "P1",
            start: 1,
            end: 3,
            text: "",
        }],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 3, true)),
            caret_adjusted: Some(true),
            mechanical_byte: Some(1),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "áb")],
        expected_boundaries: &[("P1", &[0, 3, 4])],
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-ordered-two-op-before-v1",
        base: "compose-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 1, false)),
        ops: &[
            OpLit::Text {
                target: "P1",
                start: 1,
                end: 1,
                text: "́",
            },
            OpLit::Text {
                target: "P1",
                start: 0,
                end: 0,
                text: "X",
            },
        ],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 0, false)),
            caret_adjusted: Some(true),
            mechanical_byte: Some(0),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "Xáb")],
        expected_boundaries: &[("P1", &[0, 1, 4, 5])],
        intermediate: Some(IntermediateLit {
            first_text: "áb",
            first_boundaries: &[0, 3, 4],
            first_mechanical_byte: 1,
            first_mapped_byte: 0,
            first_adjusted: true,
            second_text: "Xáb",
            second_mapped_byte: 0,
            published_transitions: 1,
        }),
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-ordered-two-op-after-v1",
        base: "compose-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 1, true)),
        ops: &[
            OpLit::Text {
                target: "P1",
                start: 1,
                end: 1,
                text: "́",
            },
            OpLit::Text {
                target: "P1",
                start: 0,
                end: 0,
                text: "X",
            },
        ],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 4, true)),
            caret_adjusted: Some(false),
            mechanical_byte: Some(4),
            ..ExpectedLit::EMPTY
        },
        expected_text: &[("P1", "Xáb")],
        expected_boundaries: &[("P1", &[0, 1, 4, 5])],
        intermediate: Some(IntermediateLit {
            first_text: "áb",
            first_boundaries: &[0, 3, 4],
            first_mechanical_byte: 3,
            first_mapped_byte: 3,
            first_adjusted: false,
            second_text: "Xáb",
            second_mapped_byte: 4,
            published_transitions: 1,
        }),
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-move-reverses-direction-v1",
        base: "move-v1",
        source: SelectionLit::Range {
            anchor: anchor("qa-selection-doc", "R", "L", 1, false),
            focus: anchor("qa-selection-doc", "R", "R", 1, true),
        },
        ops: &[OpLit::Move {
            target: "R",
            parent: None,
            index: 0,
        }],
        expected: ExpectedLit {
            kind: "MappedRange",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "L", 1, false)),
            focus: Some(anchor("qa-selection-doc", "successor(R)", "R", 1, true)),
            normalized_start: Some(anchor("qa-selection-doc", "successor(R)", "R", 1, true)),
            normalized_end: Some(anchor("qa-selection-doc", "successor(R)", "L", 1, false)),
            direction: Some("backward"),
            anchor_adjusted: Some(false),
            focus_adjusted: Some(false),
            ..ExpectedLit::EMPTY
        },
        expected_text_preorder: Some(&["R", "L"]),
        source_direction: Some("forward"),
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-move-subtree-stable-descendant-v1",
        base: "tree-v1",
        source: SelectionLit::Range {
            anchor: anchor("qa-selection-doc", "R", "P3", 2, true),
            focus: anchor("qa-selection-doc", "R", "P1", 1, false),
        },
        ops: &[OpLit::Move {
            target: "G",
            parent: Some("H"),
            index: 1,
        }],
        expected: ExpectedLit {
            kind: "MappedRange",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P3", 2, true)),
            focus: Some(anchor("qa-selection-doc", "successor(R)", "P1", 1, false)),
            normalized_start: Some(anchor("qa-selection-doc", "successor(R)", "P3", 2, true)),
            normalized_end: Some(anchor("qa-selection-doc", "successor(R)", "P1", 1, false)),
            direction: Some("forward"),
            anchor_adjusted: Some(false),
            focus_adjusted: Some(false),
            ..ExpectedLit::EMPTY
        },
        expected_root: Some(&["H"]),
        expected_children: &[("H", &["P3", "G"]), ("G", &["P1", "P2"])],
        expected_text_preorder: Some(&["P3", "P1", "P2"]),
        source_direction: Some("backward"),
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-insert-unrelated-block-v1",
        base: "tree-v1",
        source: SelectionLit::Range {
            anchor: anchor("qa-selection-doc", "R", "P1", 1, false),
            focus: anchor("qa-selection-doc", "R", "P3", 2, true),
        },
        ops: &[OpLit::Insert {
            parent: Some("G"),
            index: 1,
            id: "Pnew",
            text: "Z",
        }],
        expected: ExpectedLit {
            kind: "MappedRange",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "P1", 1, false)),
            focus: Some(anchor("qa-selection-doc", "successor(R)", "P3", 2, true)),
            normalized_start: Some(anchor("qa-selection-doc", "successor(R)", "P1", 1, false)),
            normalized_end: Some(anchor("qa-selection-doc", "successor(R)", "P3", 2, true)),
            direction: Some("forward"),
            anchor_adjusted: Some(false),
            focus_adjusted: Some(false),
            ..ExpectedLit::EMPTY
        },
        expected_text_preorder: Some(&["P1", "Pnew", "P2", "P3"]),
        source_direction: Some("forward"),
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-delete-block-caret-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 15, true)),
        ops: &[OpLit::Delete("P1")],
        expected: ExpectedLit {
            kind: "Unresolved",
            revision: Some("successor(R)"),
            reason_meaning: Some("selected block deleted"),
            affected_roles: &["caret"],
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        expected_text_preorder: Some(&["P2"]),
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-delete-ancestor-focus-v1",
        base: "tree-v1",
        source: SelectionLit::Range {
            anchor: anchor("qa-selection-doc", "R", "P3", 2, true),
            focus: anchor("qa-selection-doc", "R", "P1", 1, false),
        },
        ops: &[OpLit::Delete("G")],
        expected: ExpectedLit {
            kind: "Unresolved",
            revision: Some("successor(R)"),
            reason_meaning: Some("selected endpoint ancestor deleted"),
            affected_roles: &["focus"],
            surviving_endpoint: Some(anchor("qa-selection-doc", "successor(R)", "P3", 2, true)),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        expected_text_preorder: Some(&["P3"]),
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-delete-ancestor-both-v1",
        base: "tree-v1",
        source: SelectionLit::Range {
            anchor: anchor("qa-selection-doc", "R", "P1", 1, false),
            focus: anchor("qa-selection-doc", "R", "P2", 3, true),
        },
        ops: &[OpLit::Delete("G")],
        expected: ExpectedLit {
            kind: "Unresolved",
            revision: Some("successor(R)"),
            reason_meaning: Some("both selected endpoint ancestors deleted"),
            affected_roles: &["anchor", "focus"],
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        expected_text_preorder: Some(&["P3"]),
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-delete-equal-text-new-id-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 4, true)),
        ops: &[
            OpLit::Delete("P1"),
            OpLit::Insert {
                parent: None,
                index: 0,
                id: "Pnew",
                text: "Aé👩‍💻אבZ",
            },
        ],
        expected: ExpectedLit {
            kind: "Unresolved",
            revision: Some("successor(R)"),
            reason_meaning: Some(
                "old stable identity removed, equal text under fresh ID not substitute",
            ),
            affected_roles: &["caret"],
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        expected_text_preorder: Some(&["Pnew", "P2"]),
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-unrequested-v1",
        base: "mixed-v1",
        source: SelectionLit::Unrequested,
        ops: &[OpLit::Text {
            target: "P1",
            start: 15,
            end: 15,
            text: "!",
        }],
        expected: ExpectedLit {
            kind: "Unrequested",
            revision: Some("successor(R)"),
            ..ExpectedLit::EMPTY
        },
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-nochange-same-position-v1",
        base: "move-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "L", 1, true)),
        ops: &[OpLit::Move {
            target: "L",
            parent: None,
            index: 0,
        }],
        expected: ExpectedLit {
            kind: "NoChange",
            revision: Some("R"),
            accepted_transitions: Some(0),
            source_selection: Some(SelectionLit::Caret(anchor(
                "qa-selection-doc",
                "R",
                "L",
                1,
                true,
            ))),
            ..ExpectedLit::EMPTY
        },
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-nochange-netzero-v1",
        base: "compose-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 1, false)),
        ops: &[
            OpLit::Text {
                target: "P1",
                start: 1,
                end: 1,
                text: "!",
            },
            OpLit::Text {
                target: "P1",
                start: 1,
                end: 2,
                text: "",
            },
        ],
        expected: ExpectedLit {
            kind: "NoChange",
            revision: Some("R"),
            accepted_transitions: Some(0),
            source_selection: Some(SelectionLit::Caret(anchor(
                "qa-selection-doc",
                "R",
                "P1",
                1,
                false,
            ))),
            ..ExpectedLit::EMPTY
        },
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-rollback-later-invalid-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 15, true)),
        ops: &[
            OpLit::Text {
                target: "P1",
                start: 15,
                end: 15,
                text: "!",
            },
            OpLit::Mark {
                target: "P1",
                start: 2,
                end: 4,
                mark: "bold",
            },
        ],
        expected: ExpectedLit {
            kind: "Rejected",
            revision: Some("R"),
            class: Some("invalid-range"),
            reason: Some("not-grapheme-boundary"),
            operation_index: Some(1),
            accepted_transitions: Some(0),
            prior_selection: Some(SelectionLit::Caret(anchor(
                "qa-selection-doc",
                "R",
                "P1",
                15,
                true,
            ))),
            ..ExpectedLit::EMPTY
        },
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-stale-direct-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "previous(R)", "P1", 4, true)),
        expected: ExpectedLit {
            kind: "RejectedResolution",
            revision: Some("R"),
            class: Some("stale-revision"),
            reason: Some("base-revision-mismatch"),
            accepted_transitions: Some(0),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-wrong-document-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("different-lineage", "R", "P1", 4, true)),
        expected: ExpectedLit {
            kind: "RejectedResolution",
            revision: Some("R"),
            class: Some("invalid-target"),
            reason: Some("wrong-document"),
            accepted_transitions: Some(0),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-range-mixed-revisions-v1",
        base: "mixed-v1",
        source: SelectionLit::Range {
            anchor: anchor("qa-selection-doc", "R", "P1", 4, false),
            focus: anchor("qa-selection-doc", "previous(R)", "P1", 15, true),
        },
        expected: ExpectedLit {
            kind: "RejectedResolution",
            revision: Some("R"),
            class: Some("stale-revision"),
            reason: Some("base-revision-mismatch"),
            accepted_transitions: Some(0),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-invalid-scalar-input-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 3, false)),
        expected: ExpectedLit {
            kind: "RejectedResolution",
            revision: Some("R"),
            class: Some("invalid-range"),
            reason: Some("not-scalar-boundary"),
            accepted_transitions: Some(0),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-invalid-grapheme-input-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 2, true)),
        expected: ExpectedLit {
            kind: "RejectedResolution",
            revision: Some("R"),
            class: Some("invalid-range"),
            reason: Some("not-grapheme-boundary"),
            accepted_transitions: Some(0),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-invalid-outside-input-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 21, true)),
        expected: ExpectedLit {
            kind: "RejectedResolution",
            revision: Some("R"),
            class: Some("invalid-range"),
            reason: Some("offset-outside-text"),
            accepted_transitions: Some(0),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-invalid-collapsed-conflict-v1",
        base: "mixed-v1",
        source: SelectionLit::Range {
            anchor: anchor("qa-selection-doc", "R", "P1", 4, false),
            focus: anchor("qa-selection-doc", "R", "P1", 4, true),
        },
        expected: ExpectedLit {
            kind: "RejectedResolution",
            revision: Some("R"),
            class: Some("invalid-range"),
            reason: Some("conflicting-affinity"),
            accepted_transitions: Some(0),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-missing-block-input-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "not-live", 0, true)),
        expected: ExpectedLit {
            kind: "RejectedResolution",
            revision: Some("R"),
            class: Some("invalid-target"),
            reason: Some("missing-block"),
            accepted_transitions: Some(0),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-nontext-input-v1",
        base: "tree-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "G", 0, true)),
        expected: ExpectedLit {
            kind: "RejectedResolution",
            revision: Some("R"),
            class: Some("invalid-target"),
            reason: Some("non-text-target"),
            accepted_transitions: Some(0),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-missing-continuity-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor(
            "qa-selection-doc",
            "previous(previous(R))",
            "P1",
            4,
            true,
        )),
        expected: ExpectedLit {
            kind: "MappingUnavailable",
            revision: Some("R"),
            reason_meaning: Some("missing exact source/one contiguous accepted transition"),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        ..CaseLit::EMPTY
    },
];

pub const GUARDED: &[CaseLit] = &[
    CaseLit {
        id: "sel-split-affected-before-cut-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 1, false)),
        ops: &[OpLit::Split {
            target: "P1",
            byte: 4,
            new_id: "P1b",
        }],
        expected: ExpectedLit {
            kind: "Unresolved",
            revision: Some("successor(R)"),
            reason_meaning: Some(
                "specialized affected identity remapping policy not reviewed; no guessed retained/alternate ID or offset; legal model edit may still accept",
            ),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        unapproved_candidate: Some(anchor("qa-selection-doc", "successor(R)", "P1", 1, false)),
        guard_note: Some(
            "Hold; exactUnapprovedCandidate is proposed coordinate arithmetic ONLY, not approved expected runtime mapping; requires explicit rule with both survivor identities, seam resegmentation and accepted mapping representation",
        ),
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-split-affected-after-cut-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 15, true)),
        ops: &[OpLit::Split {
            target: "P1",
            byte: 4,
            new_id: "P1b",
        }],
        expected: ExpectedLit {
            kind: "Unresolved",
            revision: Some("successor(R)"),
            reason_meaning: Some(
                "specialized affected identity remapping policy not reviewed; no guessed retained/alternate ID or offset; legal model edit may still accept",
            ),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        unapproved_candidate: Some(anchor("qa-selection-doc", "successor(R)", "P1b", 11, true)),
        guard_note: Some(
            "Hold; exactUnapprovedCandidate is proposed coordinate arithmetic ONLY, not approved expected runtime mapping; requires explicit rule with both survivor identities, seam resegmentation and accepted mapping representation",
        ),
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-split-at-cut-before-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 4, false)),
        ops: &[OpLit::Split {
            target: "P1",
            byte: 4,
            new_id: "P1b",
        }],
        expected: ExpectedLit {
            kind: "Unresolved",
            revision: Some("successor(R)"),
            reason_meaning: Some(
                "specialized affected identity remapping policy not reviewed; no guessed retained/alternate ID or offset; legal model edit may still accept",
            ),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        unapproved_candidate: Some(anchor("qa-selection-doc", "successor(R)", "P1", 4, false)),
        guard_note: Some(
            "Hold; exactUnapprovedCandidate is proposed coordinate arithmetic ONLY, not approved expected runtime mapping; requires explicit rule with both survivor identities, seam resegmentation and accepted mapping representation",
        ),
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-split-at-cut-after-v1",
        base: "mixed-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "P1", 4, true)),
        ops: &[OpLit::Split {
            target: "P1",
            byte: 4,
            new_id: "P1b",
        }],
        expected: ExpectedLit {
            kind: "Unresolved",
            revision: Some("successor(R)"),
            reason_meaning: Some(
                "specialized affected identity remapping policy not reviewed; no guessed retained/alternate ID or offset; legal model edit may still accept",
            ),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        unapproved_candidate: Some(anchor("qa-selection-doc", "successor(R)", "P1b", 0, true)),
        guard_note: Some(
            "Hold; exactUnapprovedCandidate is proposed coordinate arithmetic ONLY, not approved expected runtime mapping; requires explicit rule with both survivor identities, seam resegmentation and accepted mapping representation",
        ),
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-join-removed-right-seam-before-v1",
        base: "join-seam-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "J", 0, false)),
        ops: &[OpLit::Join {
            left: "L",
            right: "J",
            survivor: "L",
        }],
        expected: ExpectedLit {
            kind: "Unresolved",
            revision: Some("successor(R)"),
            reason_meaning: Some(
                "specialized affected identity remapping policy not reviewed; no guessed retained/alternate ID or offset; legal model edit may still accept",
            ),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        unapproved_candidate: Some(anchor("qa-selection-doc", "successor(R)", "L", 0, false)),
        guard_note: Some(
            "Hold; exactUnapprovedCandidate is proposed coordinate arithmetic ONLY, not approved expected runtime mapping; requires explicit rule with both survivor identities, seam resegmentation and accepted mapping representation",
        ),
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-join-removed-right-seam-after-v1",
        base: "join-seam-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "J", 0, true)),
        ops: &[OpLit::Join {
            left: "L",
            right: "J",
            survivor: "L",
        }],
        expected: ExpectedLit {
            kind: "Unresolved",
            revision: Some("successor(R)"),
            reason_meaning: Some(
                "specialized affected identity remapping policy not reviewed; no guessed retained/alternate ID or offset; legal model edit may still accept",
            ),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        unapproved_candidate: Some(anchor("qa-selection-doc", "successor(R)", "L", 3, true)),
        guard_note: Some(
            "Hold; exactUnapprovedCandidate is proposed coordinate arithmetic ONLY, not approved expected runtime mapping; requires explicit rule with both survivor identities, seam resegmentation and accepted mapping representation",
        ),
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-join-removed-left-seam-before-v1",
        base: "join-seam-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "L", 1, false)),
        ops: &[OpLit::Join {
            left: "L",
            right: "J",
            survivor: "J",
        }],
        expected: ExpectedLit {
            kind: "Unresolved",
            revision: Some("successor(R)"),
            reason_meaning: Some(
                "specialized affected identity remapping policy not reviewed; no guessed retained/alternate ID or offset; legal model edit may still accept",
            ),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        unapproved_candidate: Some(anchor("qa-selection-doc", "successor(R)", "J", 0, false)),
        guard_note: Some(
            "Hold; exactUnapprovedCandidate is proposed coordinate arithmetic ONLY, not approved expected runtime mapping; requires explicit rule with both survivor identities, seam resegmentation and accepted mapping representation",
        ),
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-join-retained-survivor-shift-after-v1",
        base: "join-seam-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "J", 2, true)),
        ops: &[OpLit::Join {
            left: "L",
            right: "J",
            survivor: "J",
        }],
        expected: ExpectedLit {
            kind: "Unresolved",
            revision: Some("successor(R)"),
            reason_meaning: Some(
                "specialized affected identity remapping policy not reviewed; no guessed retained/alternate ID or offset; legal model edit may still accept",
            ),
            no_fallback: true,
            ..ExpectedLit::EMPTY
        },
        unapproved_candidate: Some(anchor("qa-selection-doc", "successor(R)", "J", 3, true)),
        guard_note: Some(
            "Hold; exactUnapprovedCandidate is proposed coordinate arithmetic ONLY, not approved expected runtime mapping; requires explicit rule with both survivor identities, seam resegmentation and accepted mapping representation",
        ),
        ..CaseLit::EMPTY
    },
    CaseLit {
        id: "sel-split-join-unrelated-anchor-v1",
        base: "join-seam-v1",
        source: SelectionLit::Caret(anchor("qa-selection-doc", "R", "U", 2, false)),
        ops: &[OpLit::Join {
            left: "L",
            right: "J",
            survivor: "L",
        }],
        expected: ExpectedLit {
            kind: "MappedCaret",
            revision: Some("successor(R)"),
            anchor: Some(anchor("qa-selection-doc", "successor(R)", "U", 2, false)),
            caret_adjusted: Some(false),
            mechanical_byte: Some(2),
            ..ExpectedLit::EMPTY
        },
        guard_note: Some(
            "unaffected stable anchor rule accepted; specialized mapping transport/continuity remains to verify",
        ),
        ..CaseLit::EMPTY
    },
];
