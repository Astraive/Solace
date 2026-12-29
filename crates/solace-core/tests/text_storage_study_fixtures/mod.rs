//! Original synthetic CORE029 unmarked native study. Literal independent
//! record expectations, actual simple RichText and experimental segments.
pub mod candidate;
use candidate::Segmented;
use solace_core::{
    rich_text::RichText,
    text_edits::{TextEditError, replace_rich_text},
    text_offsets::{Boundary, OffsetError, OffsetUnit, TextOffset, TextOffsets},
};
use std::{hint::black_box, time::Instant};

pub const SIZES: [usize; 3] = [65_520, 524_280, 1_048_560];
pub const PROFILES: [Profile; 2] = [Profile::Ascii, Profile::Mixed];
pub const ARMS: [Arm; 2] = [Arm::Simple, Arm::Segmented];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Ascii,
    Mixed,
}
impl Profile {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ascii => "ascii",
            Self::Mixed => "mixed",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        PROFILES.into_iter().find(|p| p.label() == s)
    }
    fn units(self) -> (usize, usize) {
        match self {
            Self::Ascii => (20, 20),
            Self::Mixed => (11, 6),
        }
    }
    fn pattern(self, step: usize) -> &'static str {
        match (self, step) {
            (Self::Ascii, 0) => "0123456789abcdefghij",
            (Self::Ascii, 1) => "0!123456789abcdefghij",
            (Self::Ascii, 2) => "0!Q456789abcdefghij",
            (Self::Ascii, 3 | 4) => "0!Q\u{301}456789abcdefghij",
            (Self::Ascii, 5) => "0!456789abcdefghij",
            (Self::Mixed, 0) => "Ae\u{301}👩‍💻אבZ",
            (Self::Mixed, 1) => "A!e\u{301}👩‍💻אבZ",
            (Self::Mixed, 2) => "A!Q👩‍💻אבZ",
            (Self::Mixed, 3 | 4) => "A!Q\u{301}👩‍💻אבZ",
            (Self::Mixed, 5) => "A!👩‍💻אבZ",
            _ => panic!("literal step outside reference"),
        }
    }
    // Explicit independently authored cluster partitions (not computed from
    // either implementation's segmentation). Only scalar-unit arithmetic.
    fn clusters(self, step: usize) -> Vec<&'static str> {
        const ASCII_TAIL: [&str; 16] = [
            "4", "5", "6", "7", "8", "9", "a", "b", "c", "d", "e", "f", "g", "h", "i", "j",
        ];
        match self {
            Self::Ascii => {
                let mut before = match step {
                    0 => vec!["0", "1", "2", "3"],
                    1 => vec!["0", "!", "1", "2", "3"],
                    2 => vec!["0", "!", "Q"],
                    3 | 4 => vec!["0", "!", "Q\u{301}"],
                    5 => vec!["0", "!"],
                    _ => panic!("step"),
                };
                before.extend(ASCII_TAIL);
                before
            }
            Self::Mixed => match step {
                0 => vec!["A", "e\u{301}", "👩‍💻", "א", "ב", "Z"],
                1 => vec!["A", "!", "e\u{301}", "👩‍💻", "א", "ב", "Z"],
                2 => vec!["A", "!", "Q", "👩‍💻", "א", "ב", "Z"],
                3 | 4 => vec!["A", "!", "Q\u{301}", "👩‍💻", "א", "ב", "Z"],
                5 => vec!["A", "!", "👩‍💻", "א", "ב", "Z"],
                _ => panic!("step"),
            },
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arm {
    Simple,
    Segmented,
}
impl Arm {
    pub fn label(self) -> &'static str {
        match self {
            Self::Simple => "simple",
            Self::Segmented => "segmented",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        ARMS.into_iter().find(|a| a.label() == s)
    }
}
enum State {
    Simple(RichText),
    Segmented(Segmented),
}
impl State {
    fn new(arm: Arm, source: String) -> Self {
        let rich = RichText::try_new(source, vec![]).unwrap();
        match arm {
            Arm::Simple => Self::Simple(rich),
            Arm::Segmented => Self::Segmented(Segmented::from_rich(&rich).unwrap()),
        }
    }
    fn replace(&self, a: i64, b: i64, insert: &str) -> Result<Self, TextEditError> {
        match self {
            Self::Simple(r) => replace_rich_text(r, a, b, insert).map(Self::Simple),
            Self::Segmented(r) => r.replace(a, b, insert).map(Self::Segmented),
        }
    }
    fn index(&self, queries: &[TextOffset]) -> Result<Vec<Boundary>, OffsetError> {
        match self {
            Self::Simple(r) => {
                let table = TextOffsets::try_new(r.text())?;
                queries.iter().map(|q| table.resolve(*q)).collect()
            }
            Self::Segmented(r) => r.index(queries),
        }
    }
    fn export(&self) -> String {
        match self {
            Self::Simple(r) => r.text().to_owned(),
            Self::Segmented(r) => r.export(),
        }
    }
    fn sharing(&self, old: &Self) -> (usize, usize, usize) {
        match (self, old) {
            (Self::Segmented(s), Self::Segmented(o)) => s.sharing(o),
            (Self::Simple(_), Self::Simple(_)) => (0, 0, 0),
            _ => panic!("different actual arm"),
        }
    }
}
#[derive(Clone, Copy)]
pub struct Fixture {
    n: usize,
    profile: Profile,
    record: usize,
}
impl Fixture {
    pub fn new(n: usize, profile: Profile) -> Self {
        assert!(SIZES.contains(&n));
        assert_eq!(n % 20, 0);
        let f = Self {
            n,
            profile,
            record: (n / 20) / 2,
        };
        assert_eq!(profile.pattern(0).len(), 20);
        assert_eq!(profile.pattern(0).encode_utf16().count(), profile.units().0);
        assert_eq!(profile.clusters(0).len(), profile.units().1);
        f
    }
    fn b(self) -> i64 {
        (self.record * 20) as i64
    }
    pub fn expected(self, step: usize) -> String {
        let motif = self.profile.pattern(0);
        let selected = self.profile.pattern(step);
        format!(
            "{}{}{}",
            motif.repeat(self.record),
            selected,
            motif.repeat(self.n / 20 - self.record - 1)
        )
    }
    fn triplets(self, step: usize) -> Vec<(u32, u32, u32)> {
        let (u, g) = self.profile.units();
        let clusters = self.profile.clusters(step);
        assert_eq!(clusters.concat(), self.profile.pattern(step));
        let mut out = vec![(0, 0, 0)];
        // Independent literal local boundary triplets, including exact
        // prefix before edited record and entire terminal extent.
        let (mut b, mut unit, mut egc) = (self.record * 20, self.record * u, self.record * g);
        out.push((b as u32, unit as u32, egc as u32));
        for c in clusters {
            b += c.len();
            unit += c.encode_utf16().count();
            egc += 1;
            out.push((b as u32, unit as u32, egc as u32));
        }
        let suffix = self.n / 20 - self.record - 1;
        out.push((
            (b + suffix * 20) as u32,
            (unit + suffix * u) as u32,
            (egc + suffix * g) as u32,
        ));
        out
    }
    fn queries(self, step: usize) -> (Vec<TextOffset>, Vec<(u32, u32, u32)>) {
        let pairs = self.triplets(step);
        let mut qs = vec![];
        let mut want = vec![];
        for &(b, u, g) in &pairs {
            for (unit, v) in [
                (OffsetUnit::Utf8Byte, b),
                (OffsetUnit::Utf16CodeUnit, u),
                (OffsetUnit::GraphemeOrdinal, g),
            ] {
                qs.push(TextOffset::new(unit, i64::from(v)));
                want.push((b, u, g));
            }
        }
        (qs, want)
    }
    fn verify_index(self, state: &State, step: usize) {
        let (queries, want) = self.queries(step);
        let actual = state
            .index(&queries)
            .expect("admitted same-text coordinate query");
        assert_eq!(
            actual.iter().map(tuple).collect::<Vec<_>>(),
            want,
            "exact literal boundary triplets step {step}"
        );
    }
    fn verify(self, state: &State, step: usize) {
        assert_eq!(
            state.export(),
            self.expected(step),
            "literal whole UTF8 text step {step}"
        );
        self.verify_index(state, step);
    }
    fn operation(self, step: usize) -> (i64, i64, &'static str) {
        let b = self.b();
        match step {
            1 => (b + 1, b + 1, "!"),
            2 => (b + 2, b + 5, "Q"),
            3 => (b + 3, b + 3, "\u{301}"),
            4 => (b + 3, b + 3, "X"),
            5 => (b + 2, b + 5, ""),
            _ => panic!("trace step"),
        }
    }
}
fn tuple(b: &Boundary) -> (u32, u32, u32) {
    (b.utf8_byte(), b.utf16_code_unit(), b.grapheme_ordinal())
}
fn kib(field: &str) -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let mut parts = status
        .lines()
        .find(|line| line.starts_with(field))?
        .split_whitespace();
    parts.next()?;
    let value = parts.next()?.parse().ok()?;
    (parts.next()? == "kB").then_some(value)
}
fn opt(v: Option<u64>) -> String {
    v.map_or_else(|| "NA".into(), |n| n.to_string())
}
pub struct Observation {
    n: usize,
    profile: Profile,
    arm: Arm,
    valid_edits: usize,
    refusals: usize,
    edit_ns: u128,
    edit_steps_ns: [u128; 4],
    index_ns: u128,
    export_ns: u128,
    before_rss: Option<u64>,
    after_rss: Option<u64>,
    hwm: Option<u64>,
    final_bytes: usize,
    segments: usize,
    shared_segments: usize,
    shared_payload_bytes: usize,
}
impl Observation {
    pub fn tsv(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\tPass",
            self.n,
            self.profile.label(),
            self.arm.label(),
            self.valid_edits,
            self.refusals,
            self.edit_ns,
            self.edit_steps_ns[0],
            self.edit_steps_ns[1],
            self.edit_steps_ns[2],
            self.edit_steps_ns[3],
            self.index_ns,
            self.export_ns,
            opt(self.before_rss),
            opt(self.after_rss),
            opt(self.hwm),
            self.final_bytes,
            self.segments,
            self.shared_segments,
            self.shared_payload_bytes
        )
    }
    pub fn correctness(&self) -> (usize, usize, usize) {
        (self.valid_edits, self.refusals, self.final_bytes)
    }
}
pub fn run(n: usize, profile: Profile, arm: Arm) -> Observation {
    let f = Fixture::new(n, profile);
    let original = State::new(arm, f.expected(0));
    f.verify(&original, 0);
    let before_rss = kib("VmRSS:");
    let mut current: Option<State> = None;
    let mut edit_ns = 0;
    let mut edit_steps_ns = [0u128; 4];
    let mut valid_edits = 0;
    let mut refusals = 0;
    for step in 1..=5 {
        let base = current.as_ref().unwrap_or(&original);
        let (a, b, insert) = f.operation(step);
        if step == 4 {
            assert!(
                matches!(
                    base.replace(a, b, insert),
                    Err(TextEditError::Offset(OffsetError::NotGraphemeBoundary))
                ),
                "invalid merged Q+acute inside EGC"
            );
            refusals += 1;
            f.verify(base, step);
            continue;
        }
        let t = Instant::now();
        let updated = base
            .replace(a, b, insert)
            .expect("actual valid immutable edit");
        black_box(&updated);
        let elapsed = t.elapsed().as_nanos();
        edit_ns += elapsed;
        edit_steps_ns[valid_edits] = elapsed;
        valid_edits += 1;
        f.verify(&updated, step);
        current = Some(updated);
    }
    let final_state = current.as_ref().unwrap();
    // Same original immutable representation remains held throughout run.
    let after_rss = kib("VmRSS:");
    let hwm = kib("VmHWM:");
    let (query, want) = f.queries(5);
    let t = Instant::now();
    let indexed = final_state.index(&query).unwrap();
    black_box(&indexed);
    let index_ns = t.elapsed().as_nanos();
    assert_eq!(indexed.iter().map(tuple).collect::<Vec<_>>(), want);
    let t = Instant::now();
    let text = final_state.export();
    black_box(&text);
    let export_ns = t.elapsed().as_nanos();
    assert_eq!(text, f.expected(5));
    f.verify(&original, 0);
    let (segments, shared_segments, shared_payload_bytes) = final_state.sharing(&original);
    if arm == Arm::Segmented {
        assert!(shared_segments > 0 && shared_payload_bytes > 0 && shared_payload_bytes <= n);
    }
    Observation {
        n,
        profile,
        arm,
        valid_edits,
        refusals,
        edit_ns,
        edit_steps_ns,
        index_ns,
        export_ns,
        before_rss,
        after_rss,
        hwm,
        final_bytes: text.len(),
        segments,
        shared_segments,
        shared_payload_bytes,
    }
}
pub fn extra_negative_controls() {
    use solace_core::rich_text::{Mark, MarkSpan};
    for arm in ARMS {
        let f = Fixture::new(SIZES[2], Profile::Mixed);
        let original = State::new(arm, f.expected(0));
        let b = f.b();
        for (a, end, insert, error) in [
            (
                b + 16,
                b + 16,
                "X",
                TextEditError::Offset(OffsetError::NotScalarBoundary),
            ),
            (
                b + 2,
                b + 2,
                "X",
                TextEditError::Offset(OffsetError::NotGraphemeBoundary),
            ),
            (b + 4, b + 1, "X", TextEditError::ReversedRange),
            (
                n_i64(f.n),
                n_i64(f.n),
                "12345678901234567",
                TextEditError::BlockTextBytesExceeded,
            ),
        ] {
            assert!(
                matches!(original.replace(a,end,insert),Err(actual) if actual==error),
                "typed original contrast"
            );
            f.verify(&original, 0);
        }
        // A real former boundary becomes interior of woman-ZWJ-laptop-ZWJ-
        // laptop. Preserve exact scalar string and refuse that stale byte.
        let f = Fixture::new(SIZES[0], Profile::Mixed);
        let original = State::new(arm, f.expected(0));
        let b = f.b();
        let next = original.replace(b + 15, b + 15, "‍💻").unwrap();
        let motif = Profile::Mixed.pattern(0);
        let want = format!(
            "{}Ae\u{301}👩‍💻‍💻אבZ{}",
            motif.repeat(f.record),
            motif.repeat(f.n / 20 - f.record - 1)
        );
        assert_eq!(next.export(), want);
        assert!(matches!(
            next.replace(b + 15, b + 15, "X"),
            Err(TextEditError::Offset(OffsetError::NotGraphemeBoundary))
        ));
        let probes = [
            TextOffset::new(OffsetUnit::Utf8Byte, b + 4),
            TextOffset::new(OffsetUnit::Utf8Byte, b + 22),
        ];
        let actual = next.index(&probes).unwrap();
        let (u, g) = ((11 * f.record) as u32, (6 * f.record) as u32);
        assert_eq!(
            actual.iter().map(tuple).collect::<Vec<_>>(),
            vec![
                ((b + 4) as u32, u + 3, g + 2),
                ((b + 22) as u32, u + 11, g + 3)
            ]
        );
        f.verify(&original, 0);
    }
    // An actual marked RichText is deliberately unsupported by the experimental
    // unmarked leaf, not falsely admitted with removed formatting.
    let marked = RichText::try_new("marked".into(), vec![MarkSpan::new(0, 3, Mark::Bold)]).unwrap();
    assert!(matches!(
        Segmented::from_rich(&marked),
        Err(candidate::Admission::MarkedUnsupported)
    ));
    // Naive per-chunk Unicode indexing must fail the independent reference.
    for parts in [vec!["e", "\u{301}"], vec!["👩", "‍", "💻"]] {
        let naive: u32 = parts
            .iter()
            .map(|p| TextOffsets::try_new(p).unwrap().end().grapheme_ordinal())
            .sum();
        assert!(
            naive > 1,
            "counterexample must distinguish naive segment-local indexing"
        );
        let text = parts.concat();
        let s = Segmented::from_chunks(parts.iter().map(|p| std::sync::Arc::from(*p)).collect())
            .unwrap();
        let actual = s
            .index(&[TextOffset::new(OffsetUnit::Utf8Byte, text.len() as i64)])
            .unwrap();
        assert_eq!(actual[0].grapheme_ordinal(), 1);
        let interior = parts[0].len() as i64;
        assert!(matches!(
            s.replace(interior, interior, "X"),
            Err(TextEditError::Offset(OffsetError::NotGraphemeBoundary))
        ));
        assert_eq!(s.export(), text);
    }
}
fn n_i64(n: usize) -> i64 {
    i64::try_from(n).unwrap()
}
