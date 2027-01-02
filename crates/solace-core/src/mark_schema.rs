//! CORE-033 stage A: a finite, opt-in native attributed-text *candidate* value.
//!
//! This is a data-only checked local helper, not an accepted document schema,
//! transaction authority, history record, portable/wire representation, or
//! changing the default attribute-free RichText model. Each value retains its
//! exact immutable compiled policy. Edits produce a new checked candidate;
//! refusal cannot mutate the original text, typed marks or policy.

use crate::model::MAX_BLOCK_TEXT_BYTES;
use crate::text_offsets::{Affinity, OffsetError, OffsetUnit, TextOffset, TextOffsets};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

const MAX_MARKS: usize = 16;
const MAX_ATTRIBUTE_DESCRIPTORS: usize = 8;
const MAX_DESCRIPTOR_ATTRIBUTES: usize = 128;
const MAX_TOKEN_VALUES: usize = 16;
const MAX_NAME_OR_TOKEN_BYTES: usize = 256;
const MAX_INPUT_SPANS: usize = 4096;
const MAX_CANONICAL_RUNS: usize = 4096;
const MAX_REFERENCES: usize = 32768;
const MAX_ATTRIBUTE_BYTES: usize = 1_048_576;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MarkSchemaPhase {
    Compile,
    Admit,
    Apply,
    Remove,
    Replace,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MarkSchemaReason {
    InvalidSchemaIdentity,
    InvalidVersion,
    InvalidMarkId,
    DuplicateMark,
    UnknownExclusion,
    SelfExclusion,
    DuplicateExclusion,
    AsymmetricExclusion,
    InvalidAttributeId,
    DuplicateAttribute,
    InvalidAttributeDefinition,
    DescriptorLimit,
    UnknownMark,
    UnknownAttribute,
    DuplicateAttributeValue,
    MissingRequiredAttribute,
    WrongAttributeType,
    AttributeValueOutOfRange,
    UnknownToken,
    AttributeBytesLimit,
    SpanLimit,
    CanonicalRunLimit,
    ReferenceLimit,
    TextLimit,
    InvalidRange,
    OffsetNotScalarBoundary,
    OffsetNotGraphemeBoundary,
    MarkPayloadConflict,
    ExcludedMarks,
}

/// Bounded categories only. No caller identity, names, text, offsets, or
/// raw payloads in diagnostics; this is not a stable host/wire error schema.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MarkSchemaDiagnostic {
    phase: MarkSchemaPhase,
    reason: MarkSchemaReason,
}
impl MarkSchemaDiagnostic {
    pub const fn phase(&self) -> MarkSchemaPhase {
        self.phase
    }
    pub const fn reason(&self) -> MarkSchemaReason {
        self.reason
    }
}
fn failure(phase: MarkSchemaPhase, reason: MarkSchemaReason) -> MarkSchemaDiagnostic {
    MarkSchemaDiagnostic { phase, reason }
}
type Checked<T> = Result<T, MarkSchemaDiagnostic>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MarkSchemaDescriptor {
    pub schema_id: String,
    pub version: u32,
    pub marks: Vec<MarkDescriptor>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MarkDescriptor {
    pub id: String,
    pub attributes: Vec<AttributeDescriptor>,
    pub excludes: Vec<String>,
    pub edges: EdgeInheritance,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EdgeInheritance {
    pub start: bool,
    pub end: bool,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttributeDescriptor {
    pub id: String,
    pub required: bool,
    pub kind: AttributeKind,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AttributeKind {
    Boolean,
    Integer { minimum: i64, maximum: i64 },
    Token { values: Vec<String> },
}

fn valid_segment(value: &str) -> bool {
    let mut bytes = value.bytes();
    value.len() <= MAX_NAME_OR_TOKEN_BYTES
        && bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && !value.ends_with('-')
}
fn valid_name(value: &str) -> bool {
    if value.len() > MAX_NAME_OR_TOKEN_BYTES {
        return false;
    }
    let Some((namespace, rest)) = value.split_once('.') else {
        return false;
    };
    namespace != "solace" && valid_segment(namespace) && rest.split('.').all(valid_segment)
}

#[derive(Clone, Debug)]
struct MarkPolicy {
    attributes: BTreeMap<String, AttributeDescriptor>,
    excludes: BTreeSet<String>,
    edges: EdgeInheritance,
}
#[derive(Debug)]
struct SchemaData {
    id: String,
    version: u32,
    marks: BTreeMap<String, MarkPolicy>,
}

/// Successful compilation owns all descriptor data and exposes no mutation or
/// callbacks. Version 1 is the exact opt-in candidate version; no fallback to
/// a built-in or differently versioned schema.
#[derive(Clone, Debug)]
pub struct CompiledMarkSchema(Arc<SchemaData>);
impl CompiledMarkSchema {
    pub fn compile(raw: MarkSchemaDescriptor) -> Checked<Self> {
        use MarkSchemaPhase::Compile;
        use MarkSchemaReason::*;
        if !valid_name(&raw.schema_id) {
            return Err(failure(Compile, InvalidSchemaIdentity));
        }
        if raw.version != 1 {
            return Err(failure(Compile, InvalidVersion));
        }
        if raw.marks.len() > MAX_MARKS {
            return Err(failure(Compile, DescriptorLimit));
        }

        let mut marks = BTreeMap::new();
        let mut descriptor_attributes = 0;
        for mark in raw.marks {
            if !valid_name(&mark.id) {
                return Err(failure(Compile, InvalidMarkId));
            }
            if marks.contains_key(&mark.id) {
                return Err(failure(Compile, DuplicateMark));
            }
            if mark.attributes.len() > MAX_ATTRIBUTE_DESCRIPTORS || mark.excludes.len() > MAX_MARKS
            {
                return Err(failure(Compile, DescriptorLimit));
            }
            descriptor_attributes += mark.attributes.len();
            if descriptor_attributes > MAX_DESCRIPTOR_ATTRIBUTES {
                return Err(failure(Compile, DescriptorLimit));
            }
            let mut attributes = BTreeMap::new();
            for attribute in mark.attributes {
                if !valid_segment(&attribute.id) {
                    return Err(failure(Compile, InvalidAttributeId));
                }
                if attributes.contains_key(&attribute.id) {
                    return Err(failure(Compile, DuplicateAttribute));
                }
                match &attribute.kind {
                    AttributeKind::Boolean => {}
                    AttributeKind::Integer { minimum, maximum } if minimum <= maximum => {}
                    AttributeKind::Integer { .. } => {
                        return Err(failure(Compile, InvalidAttributeDefinition));
                    }
                    AttributeKind::Token { values } => {
                        if values.len() > MAX_TOKEN_VALUES {
                            return Err(failure(Compile, DescriptorLimit));
                        }
                        let unique: BTreeSet<_> = values.iter().collect();
                        if values.is_empty()
                            || unique.len() != values.len()
                            || values.iter().any(|token| !valid_segment(token))
                        {
                            return Err(failure(Compile, InvalidAttributeDefinition));
                        }
                    }
                }
                attributes.insert(attribute.id.clone(), attribute);
            }
            let mut excludes = BTreeSet::new();
            for excluded in mark.excludes {
                if excluded == mark.id {
                    return Err(failure(Compile, SelfExclusion));
                }
                if !valid_name(&excluded) {
                    return Err(failure(Compile, UnknownExclusion));
                }
                if !excludes.insert(excluded) {
                    return Err(failure(Compile, DuplicateExclusion));
                }
            }
            marks.insert(
                mark.id,
                MarkPolicy {
                    attributes,
                    excludes,
                    edges: mark.edges,
                },
            );
        }
        // Resolve all forward references against the same completed descriptor
        // inventory. Incompatibility must be explicit and symmetric.
        for (id, mark) in &marks {
            for excluded in &mark.excludes {
                let Some(other) = marks.get(excluded) else {
                    return Err(failure(Compile, UnknownExclusion));
                };
                if !other.excludes.contains(id) {
                    return Err(failure(Compile, AsymmetricExclusion));
                }
            }
        }
        Ok(Self(Arc::new(SchemaData {
            id: raw.schema_id,
            version: raw.version,
            marks,
        })))
    }

    pub fn schema_id(&self) -> &str {
        &self.0.id
    }
    pub fn version(&self) -> u32 {
        self.0.version
    }

    fn key(&self, phase: MarkSchemaPhase, raw: MarkInput) -> Checked<CanonicalMark> {
        use MarkSchemaReason::*;
        let Some(mark) = self.0.marks.get(&raw.id) else {
            return Err(failure(phase, UnknownMark));
        };
        let mut attrs = BTreeMap::new();
        for (id, value) in raw.attributes {
            let Some(descriptor) = mark.attributes.get(&id) else {
                return Err(failure(phase, UnknownAttribute));
            };
            if attrs.contains_key(&id) {
                return Err(failure(phase, DuplicateAttributeValue));
            }
            match (&descriptor.kind, &value) {
                (AttributeKind::Boolean, AttributeValue::Boolean(_)) => {}
                (AttributeKind::Integer { minimum, maximum }, AttributeValue::Integer(n)) => {
                    if n < minimum || n > maximum {
                        return Err(failure(phase, AttributeValueOutOfRange));
                    }
                }
                (AttributeKind::Token { values }, AttributeValue::Token(token)) => {
                    if !values.contains(token) {
                        return Err(failure(phase, UnknownToken));
                    }
                }
                _ => return Err(failure(phase, WrongAttributeType)),
            }
            attrs.insert(id, value);
        }
        if mark
            .attributes
            .values()
            .any(|a| a.required && !attrs.contains_key(&a.id))
        {
            return Err(failure(phase, MissingRequiredAttribute));
        }
        Ok(CanonicalMark(Arc::new(MarkKey {
            id: raw.id,
            attributes: attrs.into_iter().collect(),
        })))
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum AttributeValue {
    Boolean(bool),
    Integer(i64),
    Token(String),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MarkInput {
    pub id: String,
    pub attributes: Vec<(String, AttributeValue)>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MarkApplication {
    pub start_byte: i64,
    pub end_byte: i64,
    pub mark: MarkInput,
}

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
struct MarkKey {
    id: String,
    attributes: Vec<(String, AttributeValue)>,
}

/// Exact lexical discriminator and sorted typed attribute identity. The shared
/// immutable key bounds repeated canonical-run storage; equality/order are
/// value-based, not pointer-based. Omitted optional values remain absent.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct CanonicalMark(Arc<MarkKey>);
impl CanonicalMark {
    pub fn id(&self) -> &str {
        &self.0.id
    }
    pub fn attributes(&self) -> &[(String, AttributeValue)] {
        &self.0.attributes
    }

    fn logical_bytes(&self) -> usize {
        // Logical declared identity/payload bytes, not allocation/memory
        // accounting or a performance claim. Every component was bounded
        // by the compiled descriptor before the key could be constructed.
        self.id().len()
            + self
                .attributes()
                .iter()
                .map(|(id, value)| {
                    id.len()
                        + 1
                        + match value {
                            AttributeValue::Boolean(_) => 1,
                            AttributeValue::Integer(_) => 8,
                            AttributeValue::Token(token) => token.len(),
                        }
                })
                .sum::<usize>()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttributedRun {
    start_byte: usize,
    end_byte: usize,
    marks: Vec<CanonicalMark>,
}
impl AttributedRun {
    pub const fn start_byte(&self) -> usize {
        self.start_byte
    }
    pub const fn end_byte(&self) -> usize {
        self.end_byte
    }
    pub fn marks(&self) -> &[CanonicalMark] {
        &self.marks
    }
}

#[derive(Clone)]
struct Span {
    start: usize,
    end: usize,
    key: CanonicalMark,
}

fn offset_error(phase: MarkSchemaPhase, error: OffsetError) -> MarkSchemaDiagnostic {
    use MarkSchemaReason::*;
    failure(
        phase,
        match error {
            OffsetError::BlockTextBytesExceeded => TextLimit,
            OffsetError::NotScalarBoundary => OffsetNotScalarBoundary,
            OffsetError::NotGraphemeBoundary => OffsetNotGraphemeBoundary,
            _ => InvalidRange,
        },
    )
}
fn table<'a>(phase: MarkSchemaPhase, text: &'a str) -> Checked<TextOffsets<'a>> {
    TextOffsets::try_new(text).map_err(|error| offset_error(phase, error))
}
fn range(
    phase: MarkSchemaPhase,
    offsets: &TextOffsets<'_>,
    start: i64,
    end: i64,
    allow_empty: bool,
) -> Checked<(usize, usize)> {
    if start > end || (!allow_empty && start == end) {
        return Err(failure(phase, MarkSchemaReason::InvalidRange));
    }
    let byte = |value| {
        offsets
            .resolve(TextOffset::new(OffsetUnit::Utf8Byte, value))
            .map_err(|error| offset_error(phase, error))
            .map(|boundary| boundary.utf8_byte() as usize)
    };
    Ok((byte(start)?, byte(end)?))
}
fn charge(phase: MarkSchemaPhase, sum: &mut usize, key: &CanonicalMark) -> Checked<()> {
    *sum = sum
        .checked_add(key.logical_bytes())
        .filter(|n| *n <= MAX_ATTRIBUTE_BYTES)
        .ok_or_else(|| failure(phase, MarkSchemaReason::AttributeBytesLimit))?;
    Ok(())
}

fn compatible(
    schema: &CompiledMarkSchema,
    phase: MarkSchemaPhase,
    keys: &[CanonicalMark],
) -> Checked<()> {
    // At most 16 distinct discriminator identities may coexist. The first
    // adjacent equal discriminator represents differing exact payload keys:
    // identical keys are already merged in the active counted set.
    if keys.windows(2).any(|pair| pair[0].id() == pair[1].id()) {
        return Err(failure(phase, MarkSchemaReason::MarkPayloadConflict));
    }
    for (index, key) in keys.iter().enumerate() {
        let policy = &schema.0.marks[key.id()];
        if keys[index + 1..]
            .iter()
            .any(|other| policy.excludes.contains(other.id()))
        {
            return Err(failure(phase, MarkSchemaReason::ExcludedMarks));
        }
    }
    Ok(())
}

// Sweep exact half-open intervals, never allocate per-byte formatting. The
// raw input cap bounds admission events; edits expand at most the bounded
// canonical references and their two surviving fragments plus inherited keys.
// Output charges canonical nonempty run count and exact mark references, and
// bounds unique logical key payloads independently of the raw input charge.
fn normalize(
    schema: &CompiledMarkSchema,
    phase: MarkSchemaPhase,
    spans: Vec<Span>,
) -> Checked<Vec<AttributedRun>> {
    use MarkSchemaReason::*;
    let mut events = BTreeMap::<usize, Vec<(bool, CanonicalMark)>>::new();
    let mut unique = BTreeSet::new();
    let mut unique_bytes = 0;
    for span in spans {
        if span.start >= span.end {
            return Err(failure(phase, InvalidRange));
        }
        if unique.insert(span.key.clone()) {
            charge(phase, &mut unique_bytes, &span.key)?;
        }
        events
            .entry(span.start)
            .or_default()
            .push((true, span.key.clone()));
        events.entry(span.end).or_default().push((false, span.key));
    }
    let mut active = BTreeMap::<CanonicalMark, usize>::new();
    let mut last_pos = None;
    let mut runs: Vec<AttributedRun> = Vec::new();
    let mut references = 0usize;
    for (pos, changes) in events {
        if let Some(previous) = last_pos {
            if previous < pos && !active.is_empty() {
                let keys: Vec<_> = active.keys().cloned().collect();
                compatible(schema, phase, &keys)?;
                if let Some(last) = runs
                    .last_mut()
                    .filter(|last| last.end_byte == previous && last.marks == keys)
                {
                    last.end_byte = pos;
                } else {
                    if runs.len() == MAX_CANONICAL_RUNS {
                        return Err(failure(phase, CanonicalRunLimit));
                    }
                    references = references
                        .checked_add(keys.len())
                        .filter(|n| *n <= MAX_REFERENCES)
                        .ok_or_else(|| failure(phase, ReferenceLimit))?;
                    runs.push(AttributedRun {
                        start_byte: previous,
                        end_byte: pos,
                        marks: keys,
                    });
                }
            }
        }
        // End before start at this exact coordinate: adjacent conflicting
        // payloads are allowed without overlap; duplicate exact spans count.
        for (_, key) in changes.iter().filter(|(starts, _)| !starts) {
            let count = active
                .get_mut(key)
                .ok_or_else(|| failure(phase, InvalidRange))?;
            *count = count
                .checked_sub(1)
                .ok_or_else(|| failure(phase, InvalidRange))?;
            if *count == 0 {
                active.remove(key);
            }
        }
        for (_, key) in changes.into_iter().filter(|(starts, _)| *starts) {
            *active.entry(key).or_default() += 1;
        }
        last_pos = Some(pos);
    }
    if !active.is_empty() {
        return Err(failure(phase, InvalidRange));
    }
    Ok(runs)
}

/// Immutable local text and canonical typed formatting under its exact
/// compiled data profile. Accessors are read-only, no independent edit
/// authority or conversion to the existing document model is exposed.
#[derive(Clone, Debug)]
pub struct AttributedText {
    schema: CompiledMarkSchema,
    text: String,
    runs: Vec<AttributedRun>,
}
impl AttributedText {
    pub fn admit(
        schema: &CompiledMarkSchema,
        text: String,
        spans: Vec<MarkApplication>,
    ) -> Checked<Self> {
        use MarkSchemaPhase::Admit;
        if text.len() > MAX_BLOCK_TEXT_BYTES {
            return Err(failure(Admit, MarkSchemaReason::TextLimit));
        }
        if spans.len() > MAX_INPUT_SPANS {
            return Err(failure(Admit, MarkSchemaReason::SpanLimit));
        }
        let mut canonical = Vec::with_capacity(spans.len());
        let mut raw_charge = 0usize;
        {
            let offsets = table(Admit, &text)?;
            for span in spans {
                let (start, end) = range(Admit, &offsets, span.start_byte, span.end_byte, false)?;
                let key = schema.key(Admit, span.mark)?;
                // Admission charges each provided raw span even when exact
                // duplicates later union to a single canonical key.
                charge(Admit, &mut raw_charge, &key)?;
                canonical.push(Span { start, end, key });
            }
        }
        let runs = normalize(schema, Admit, canonical)?;
        Ok(Self {
            schema: schema.clone(),
            text,
            runs,
        })
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn runs(&self) -> &[AttributedRun] {
        &self.runs
    }
    pub fn schema(&self) -> &CompiledMarkSchema {
        &self.schema
    }

    // Merge adjacent canonical segments for each exact key before local edits.
    // This preserves continuity across normalized sets with other keys and
    // ensures an insertion boundary is interpreted by exact key, not by run.
    fn coverage(&self) -> BTreeMap<CanonicalMark, Vec<(usize, usize)>> {
        let mut result = BTreeMap::<_, Vec<(usize, usize)>>::new();
        for run in &self.runs {
            for key in &run.marks {
                let intervals = result.entry(key.clone()).or_default();
                if let Some(last) = intervals.last_mut().filter(|last| last.1 == run.start_byte) {
                    last.1 = run.end_byte;
                } else {
                    intervals.push((run.start_byte, run.end_byte));
                }
            }
        }
        result
    }
    fn existing_spans(&self) -> Vec<Span> {
        self.coverage()
            .into_iter()
            .flat_map(|(key, ranges)| {
                ranges.into_iter().map(move |(start, end)| Span {
                    start,
                    end,
                    key: key.clone(),
                })
            })
            .collect()
    }
    fn candidate(&self, phase: MarkSchemaPhase, text: String, spans: Vec<Span>) -> Checked<Self> {
        let runs = normalize(&self.schema, phase, spans)?;
        Ok(Self {
            schema: self.schema.clone(),
            text,
            runs,
        })
    }
    pub fn apply(&self, start_byte: i64, end_byte: i64, mark: MarkInput) -> Checked<Self> {
        use MarkSchemaPhase::Apply;
        let (start, end) = {
            let offsets = table(Apply, &self.text)?;
            range(Apply, &offsets, start_byte, end_byte, false)?
        };
        let key = self.schema.key(Apply, mark)?;
        let mut spans = self.existing_spans();
        spans.push(Span { start, end, key });
        self.candidate(Apply, self.text.clone(), spans)
    }
    pub fn remove_exact(&self, start_byte: i64, end_byte: i64, mark: MarkInput) -> Checked<Self> {
        use MarkSchemaPhase::Remove;
        let (start, end) = {
            let offsets = table(Remove, &self.text)?;
            range(Remove, &offsets, start_byte, end_byte, false)?
        };
        let key = self.schema.key(Remove, mark)?;
        let mut spans = Vec::new();
        for old in self.existing_spans() {
            if old.key != key || old.start >= end || old.end <= start {
                spans.push(old);
            } else {
                if old.start < start {
                    spans.push(Span {
                        start: old.start,
                        end: start,
                        key: old.key.clone(),
                    });
                }
                if end < old.end {
                    spans.push(Span {
                        start: end,
                        end: old.end,
                        key: old.key,
                    });
                }
            }
        }
        self.candidate(Remove, self.text.clone(), spans)
    }

    pub fn replace_text(&self, start_byte: i64, end_byte: i64, replacement: &str) -> Checked<Self> {
        use MarkSchemaPhase::Replace;
        use MarkSchemaReason::{InvalidRange, TextLimit};
        let (start, end) = {
            let offsets = table(Replace, &self.text)?;
            range(Replace, &offsets, start_byte, end_byte, true)?
        };
        let new_len = self
            .text
            .len()
            .checked_sub(end - start)
            .and_then(|len| len.checked_add(replacement.len()))
            .filter(|len| *len <= MAX_BLOCK_TEXT_BYTES)
            .ok_or_else(|| failure(Replace, TextLimit))?;
        let inserted_end = start
            .checked_add(replacement.len())
            .filter(|pos| *pos <= new_len)
            .ok_or_else(|| failure(Replace, InvalidRange))?;
        if &self.text[start..end] == replacement {
            return Ok(self.clone());
        }

        let mut text = String::with_capacity(new_len);
        text.push_str(&self.text[..start]);
        text.push_str(replacement);
        text.push_str(&self.text[end..]);

        let mut projected = Vec::new();
        // Exact retained key coverage determines inheritance. Distinct
        // payloads never satisfy the same-key continuity rule.
        for (key, intervals) in self.coverage() {
            let edges = self.schema.0.marks[key.id()].edges;
            let inherited = if start == end {
                intervals.iter().any(|&(left, right)| {
                    (left < start && start < right)
                        || (left == start && edges.start)
                        || (right == start && edges.end)
                })
            } else {
                intervals
                    .iter()
                    .any(|&(left, right)| left <= start && right >= end)
            };
            for (left, right) in intervals {
                let before_end = right.min(start);
                if left < before_end {
                    projected.push(Span {
                        start: left,
                        end: before_end,
                        key: key.clone(),
                    });
                }
                let after_start = left.max(end);
                if after_start < right {
                    let shift = |pos: usize| {
                        inserted_end
                            .checked_add(pos - end)
                            .filter(|n| *n <= new_len)
                            .ok_or_else(|| failure(Replace, InvalidRange))
                    };
                    projected.push(Span {
                        start: shift(after_start)?,
                        end: shift(right)?,
                        key: key.clone(),
                    });
                }
            }
            if inherited && start < inserted_end {
                projected.push(Span {
                    start,
                    end: inserted_end,
                    key,
                });
            }
        }

        // Only derived already-valid scalar spans may shift to the edges of
        // newly formed indivisible EGCs. Caller endpoints were strictly
        // checked above, and never escape through this mapping path.
        {
            let offsets = table(Replace, &text)?;
            for span in &mut projected {
                let mapped = |pos: usize, affinity| {
                    let candidate =
                        u32::try_from(pos).map_err(|_| failure(Replace, InvalidRange))?;
                    offsets
                        .adjust_mapped_byte(candidate, affinity)
                        .map(|(boundary, _)| boundary.utf8_byte() as usize)
                        .map_err(|error| offset_error(Replace, error))
                };
                span.start = mapped(span.start, Affinity::Before)?;
                span.end = mapped(span.end, Affinity::After)?;
            }
        }
        // Alignment can create real overlap between independently surviving
        // keys. The same canonical sweep refuses conflicts/exclusions rather
        // than dropping payloads or manufacturing a partial result.
        self.candidate(Replace, text, projected)
    }
}
