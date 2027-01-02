//! Immutable schema rules and bounded admission of known block properties.
//!
//! Values here are already decoded scalar strings/integers, not untrusted wire
//! syntax. The codec must reject invalid encodings and preserve only explicitly
//! allowed opaque transport material separately. Generic rule validation does
//! not add new live model shapes or execute extension code.

#[cfg(feature = "native-extension-metadata")]
use crate::extension_metadata::{ExtensionBooleanValue, reserved_identity};
use crate::{
    Revision,
    content_constraints::{
        CompiledConstraints, Diagnostic as ConstraintDiagnostic, NativeConstraintAdmissionError,
        compile_fixed_native_callout,
    },
    model::{
        Block, BlockId, BlockProperties, BlockType, Document, DocumentId, DocumentSnapshot,
        HeadingLevel, ModelError,
    },
    rich_text::RichText,
    tree_validation::MAX_BLOCK_COUNT,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

pub const CORE_VALIDATION_PROFILE: &str = "core-validation-v1";
const REVIEW_SCHEMA_ID: &str = "solace.review-core";
const REVIEW_SCHEMA_VERSION: u32 = 1;
const NATIVE_CALLOUT_SCHEMA_ID: &str = "solace.native-callout";
const NATIVE_CALLOUT_SCHEMA_VERSION: u32 = 1;
const MAX_IDENTIFIER_BYTES: usize = 256;
const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

/// Decoded records retain input order and duplicate names until validated.
/// No key normalization, coercion, default insertion or opaque sidecar payload.
pub type PropertyRecord = Vec<(String, PropertyValue)>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PropertyValue {
    Null,
    Boolean(bool),
    Integer(i64),
    Text(String),
    Array(Vec<PropertyValue>),
    Record(PropertyRecord),
}

/// Finite declarative rules; no executable predicates or plugin dispatch.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PropertyRule {
    Null,
    Boolean,
    Integer {
        minimum: i64,
        maximum: i64,
    },
    Text {
        max_utf8_bytes: usize,
        values: Option<Vec<String>>,
    },
    Array {
        item: Box<PropertyRule>,
        max_items: usize,
    },
    Record {
        fields: Vec<FieldRule>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FieldRule {
    pub name: String,
    pub required: bool,
    pub rule: PropertyRule,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockRule {
    pub block_type: String,
    pub properties: Vec<FieldRule>,
}

/// Exact schema identity and version. No latest-version or case fallback.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct SchemaIdentity {
    id: String,
    version: u32,
}

impl SchemaIdentity {
    pub fn new(id: &str, version: u32) -> Result<Self, SchemaError> {
        if id.is_empty() || id.len() > MAX_IDENTIFIER_BYTES || version == 0 {
            return Err(SchemaError::InvalidSchemaRule);
        }
        Ok(Self {
            id: id.into(),
            version,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }
    pub const fn version(&self) -> u32 {
        self.version
    }

    pub(crate) fn is_review(&self) -> bool {
        self.id == REVIEW_SCHEMA_ID && self.version == REVIEW_SCHEMA_VERSION
    }
    fn is_native_callout(&self) -> bool {
        self.id == NATIVE_CALLOUT_SCHEMA_ID && self.version == NATIVE_CALLOUT_SCHEMA_VERSION
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SchemaDefinition {
    pub identity: SchemaIdentity,
    pub blocks: Vec<BlockRule>,
}

impl SchemaDefinition {
    /// Closed review schema from the CORE-001/003 design. Other declared
    /// rules may be checked as values but do not become editable model types.
    pub fn review_core() -> Self {
        Self {
            identity: SchemaIdentity {
                id: REVIEW_SCHEMA_ID.into(),
                version: REVIEW_SCHEMA_VERSION,
            },
            blocks: vec![
                BlockRule {
                    block_type: "group".into(),
                    properties: vec![],
                },
                BlockRule {
                    block_type: "heading".into(),
                    properties: vec![FieldRule {
                        name: "level".into(),
                        required: true,
                        rule: PropertyRule::Integer {
                            minimum: 1,
                            maximum: 6,
                        },
                    }],
                },
                BlockRule {
                    block_type: "paragraph".into(),
                    properties: vec![],
                },
            ],
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PropertyLimit {
    BlockPropertyBytes,
    DocumentPropertyBytes,
    PropertyDepth,
}
impl PropertyLimit {
    pub const fn id(self) -> &'static str {
        match self {
            Self::BlockPropertyBytes => "block-property-bytes",
            Self::DocumentPropertyBytes => "document-property-bytes",
            Self::PropertyDepth => "property-depth",
        }
    }
    pub const fn maximum(self) -> usize {
        match self {
            Self::BlockPropertyBytes => 65_536,
            Self::DocumentPropertyBytes => 16_777_216,
            Self::PropertyDepth => 32,
        }
    }
}

/// Bounded, typed diagnostics only. Never contains rejected caller values,
/// arbitrary field paths, identifiers or exception text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SchemaError {
    UnsupportedSchema,
    UnsupportedValidationProfile,
    InvalidSchemaRule,
    UnknownBlockType,
    InvalidProperty,
    DuplicatePropertyKey,
    InvalidFieldShape,
    LimitExceeded(PropertyLimit),
}
impl SchemaError {
    pub const fn class(self) -> &'static str {
        match self {
            Self::DuplicatePropertyKey | Self::InvalidFieldShape => "malformed-data",
            Self::LimitExceeded(_) => "quota-rejected",
            _ => "schema-mismatch",
        }
    }
    pub const fn reason(self) -> &'static str {
        match self {
            Self::UnsupportedSchema | Self::InvalidSchemaRule => "unsupported-schema",
            Self::UnsupportedValidationProfile => "unsupported-validation-profile",
            Self::UnknownBlockType => "unknown-block-type",
            Self::InvalidProperty => "invalid-property",
            Self::DuplicatePropertyKey => "duplicate-property-key",
            Self::InvalidFieldShape => "invalid-field-shape",
            Self::LimitExceeded(_) => "limit-exceeded",
        }
    }
    pub const fn profile(self) -> &'static str {
        CORE_VALIDATION_PROFILE
    }
    pub const fn limit(self) -> Option<(PropertyLimit, usize)> {
        match self {
            Self::LimitExceeded(limit) => Some((limit, limit.maximum())),
            _ => None,
        }
    }
}

/// Immutable approved schema set after registration. Duplicate or redefined
/// identities are rejected rather than using first/last writer wins.
pub struct SchemaRegistry {
    definitions: BTreeMap<SchemaIdentity, Arc<SchemaDefinition>>,
}
impl SchemaRegistry {
    pub fn new(definitions: Vec<SchemaDefinition>) -> Result<Self, SchemaError> {
        let mut result = BTreeMap::new();
        for mut definition in definitions {
            // Reserved fixed native schema identity cannot bind a supplied
            // generic property declaration or alternate version.
            if definition.identity.id() == NATIVE_CALLOUT_SCHEMA_ID {
                return Err(SchemaError::InvalidSchemaRule);
            }
            #[cfg(feature = "native-extension-metadata")]
            if reserved_identity(definition.identity.id()) {
                return Err(SchemaError::InvalidSchemaRule);
            }
            canonicalize_definition(&mut definition)?;
            if definition.identity.is_review() && definition != SchemaDefinition::review_core() {
                return Err(SchemaError::InvalidSchemaRule);
            }
            let identity = definition.identity.clone();
            if result.insert(identity, Arc::new(definition)).is_some() {
                return Err(SchemaError::InvalidSchemaRule);
            }
        }
        Ok(Self {
            definitions: result,
        })
    }
    pub fn bind(
        &self,
        identity: &SchemaIdentity,
        validation_profile: &str,
    ) -> Result<BoundSchema, SchemaError> {
        if validation_profile != CORE_VALIDATION_PROFILE {
            return Err(SchemaError::UnsupportedValidationProfile);
        }
        self.definitions
            .get(identity)
            .cloned()
            .map(|definition| BoundSchema {
                definition,
                native_content: None,
                #[cfg(feature = "native-extension-metadata")]
                metadata_defaults: None,
            })
            .ok_or(SchemaError::UnsupportedSchema)
    }
}

fn canonicalize_definition(definition: &mut SchemaDefinition) -> Result<(), SchemaError> {
    if definition.blocks.is_empty() {
        return Err(SchemaError::InvalidSchemaRule);
    }
    definition
        .blocks
        .sort_by(|a, b| a.block_type.cmp(&b.block_type));
    if definition
        .blocks
        .windows(2)
        .any(|pair| pair[0].block_type == pair[1].block_type)
    {
        return Err(SchemaError::InvalidSchemaRule);
    }
    for block in &mut definition.blocks {
        if block.block_type.is_empty() || block.block_type.len() > MAX_IDENTIFIER_BYTES {
            return Err(SchemaError::InvalidSchemaRule);
        }
        canonicalize_fields(&mut block.properties, 1)?;
    }
    Ok(())
}

fn canonicalize_fields(fields: &mut [FieldRule], depth: usize) -> Result<(), SchemaError> {
    fields.sort_by(|a, b| a.name.cmp(&b.name));
    if fields.windows(2).any(|pair| pair[0].name == pair[1].name) {
        return Err(SchemaError::InvalidSchemaRule);
    }
    for field in fields {
        // A key must fit at least its own key charge, its value and root tag.
        if field.name.len() > PropertyLimit::BlockPropertyBytes.maximum() - 3 {
            return Err(SchemaError::InvalidSchemaRule);
        }
        canonicalize_rule(&mut field.rule, depth)?;
    }
    Ok(())
}
fn canonicalize_rule(rule: &mut PropertyRule, depth: usize) -> Result<(), SchemaError> {
    let maximum = PropertyLimit::BlockPropertyBytes.maximum();
    let invalid = SchemaError::InvalidSchemaRule;
    match rule {
        PropertyRule::Null | PropertyRule::Boolean => Ok(()),
        PropertyRule::Integer { minimum, maximum } => {
            if *minimum < -MAX_SAFE_INTEGER || *maximum > MAX_SAFE_INTEGER || *minimum > *maximum {
                Err(invalid)
            } else {
                Ok(())
            }
        }
        PropertyRule::Text {
            max_utf8_bytes,
            values,
        } => {
            if *max_utf8_bytes > maximum {
                return Err(invalid);
            }
            if let Some(values) = values {
                values.sort();
                if values.is_empty()
                    || values.windows(2).any(|pair| pair[0] == pair[1])
                    || values.iter().any(|value| value.len() > *max_utf8_bytes)
                {
                    return Err(invalid);
                }
            }
            Ok(())
        }
        PropertyRule::Array { item, max_items } => {
            if depth >= PropertyLimit::PropertyDepth.maximum() || *max_items > maximum {
                return Err(invalid);
            }
            canonicalize_rule(item, depth + 1)
        }
        PropertyRule::Record { fields } => {
            if depth >= PropertyLimit::PropertyDepth.maximum() {
                return Err(invalid);
            }
            canonicalize_fields(fields, depth + 1)
        }
    }
}

/// Exact selected schema, with immutable definitions held privately.
#[derive(Clone)]
pub struct BoundSchema {
    definition: Arc<SchemaDefinition>,
    // Only the explicit fixed native factory can populate this. All
    // ordinary registry bindings remain None and perform no content traversal.
    native_content: Option<Arc<CompiledConstraints>>,
    // Only the explicit finite native metadata compiler supplies this exact
    // immutable table. It is retained with the same bound admission rules.
    #[cfg(feature = "native-extension-metadata")]
    metadata_defaults: Option<Arc<[ExtensionBooleanValue]>>,
}

/// Borrowed original values, not a normalized or separately persisted model.
pub struct ValidatedProperties<'a> {
    properties: &'a PropertyRecord,
    accounted_bytes: usize,
}
impl<'a> ValidatedProperties<'a> {
    pub fn properties(&self) -> &'a [(String, PropertyValue)] {
        self.properties
    }
    pub const fn accounted_bytes(&self) -> usize {
        self.accounted_bytes
    }
}

impl BoundSchema {
    pub(crate) fn native_callout() -> Result<Self, ConstraintDiagnostic> {
        let constraints = compile_fixed_native_callout()?;
        let mut definition = SchemaDefinition::review_core();
        definition.identity = SchemaIdentity {
            id: NATIVE_CALLOUT_SCHEMA_ID.into(),
            version: NATIVE_CALLOUT_SCHEMA_VERSION,
        };
        Ok(Self {
            definition: Arc::new(definition),
            native_content: Some(Arc::new(constraints)),
            #[cfg(feature = "native-extension-metadata")]
            metadata_defaults: None,
        })
    }
    #[cfg(feature = "native-extension-metadata")]
    pub(crate) fn native_extension_metadata(
        identity: SchemaIdentity,
        defaults: Vec<ExtensionBooleanValue>,
    ) -> Self {
        // The private compiler has already validated finite canonical
        // names, versions, identity and defaults. All these complete fields
        // are required, so ordinary patch omission preserves old values.
        let mut definition = SchemaDefinition::review_core();
        definition.identity = identity;
        let paragraph = definition
            .blocks
            .iter_mut()
            .find(|block| block.block_type == "paragraph")
            .expect("known paragraph rule");
        paragraph.properties = defaults
            .iter()
            .map(|entry| FieldRule {
                name: entry.key().into(),
                required: true,
                rule: PropertyRule::Boolean,
            })
            .collect();
        Self {
            definition: Arc::new(definition),
            native_content: None,
            metadata_defaults: Some(defaults.into()),
        }
    }

    fn supports_known_model(&self) -> bool {
        #[cfg(feature = "native-extension-metadata")]
        if self.metadata_defaults.is_some() {
            return reserved_identity(self.identity().id()) && self.native_content.is_none();
        }
        (self.identity().is_review() && self.native_content.is_none())
            || (self.identity().is_native_callout() && self.native_content.is_some())
    }
    fn validate_native_content(
        &self,
        model: &DocumentSnapshot,
    ) -> Result<(), NativeConstraintAdmissionError> {
        if let Some(content) = &self.native_content {
            content
                .validate(model)
                .map_err(NativeConstraintAdmissionError::Constraint)?;
        }
        Ok(())
    }
    pub fn identity(&self) -> &SchemaIdentity {
        &self.definition.identity
    }
    pub const fn validation_profile(&self) -> &'static str {
        CORE_VALIDATION_PROFILE
    }

    /// Validate decoded shape/quota before closed-schema field matching.
    /// The bounded accounting pass cannot silently collapse repeated keys.
    pub fn validate_properties<'a>(
        &self,
        block_type: &str,
        properties: &'a PropertyRecord,
    ) -> Result<ValidatedProperties<'a>, SchemaError> {
        let bytes = account_block_property_entries(
            properties.iter().map(|(key, value)| (key.as_str(), value)),
        )?;
        let index = self
            .definition
            .blocks
            .binary_search_by(|block| block.block_type.as_str().cmp(block_type))
            .map_err(|_| SchemaError::UnknownBlockType)?;
        validate_fields(&self.definition.blocks[index].properties, properties)?;
        Ok(ValidatedProperties {
            properties,
            accounted_bytes: bytes,
        })
    }

    /// Account every block's property record, including empty records. Does
    /// not admit a topology or claim a generic schema maps to a live block.
    pub fn validate_document_property_total<'a>(
        &self,
        blocks: impl IntoIterator<Item = (&'a str, &'a PropertyRecord)>,
    ) -> Result<usize, SchemaError> {
        let mut bytes = 0;
        for (block_type, properties) in blocks {
            let checked = self.validate_properties(block_type, properties)?;
            add_charge(
                &mut bytes,
                checked.accounted_bytes,
                PropertyLimit::DocumentPropertyBytes,
            )?;
        }
        Ok(bytes)
    }

    /// Measure a real typed model block through the same immutable rules.
    /// Insertion staging can reuse this projection instead of a second
    /// schema table or independently guessed property accounting.
    pub(crate) fn validate_known_block(&self, block: &Block) -> Result<usize, SchemaError> {
        if !self.supports_known_model() {
            return Err(SchemaError::UnsupportedSchema);
        }
        let (block_type, properties) = known_block_properties(block)?;
        Ok(self
            .validate_properties(block_type, &properties)?
            .accounted_bytes())
    }

    /// Final admission for a consumed, private staged model under these
    /// exact retained rules. No schema rebind or externally writable snapshot.
    /// Return the independently recomputed property charge with the new view
    /// so the transaction can verify its incremental accounting.
    pub(crate) fn admit_staged_model(
        &self,
        document_id: DocumentId,
        revision: Revision,
        roots: Vec<BlockId>,
        blocks: Vec<Block>,
    ) -> Result<(Arc<SchemaBoundSnapshot>, usize), NativeConstraintAdmissionError> {
        let mut property_bytes = 0;
        for block in &blocks {
            add_charge(
                &mut property_bytes,
                self.validate_known_block(block)?,
                PropertyLimit::DocumentPropertyBytes,
            )?;
        }
        let document = Document::try_new(document_id, revision, roots, blocks)
            .map_err(DocumentAdmissionError::Model)?;
        let model = document.snapshot();
        self.validate_native_content(&model)?;
        Ok((
            Arc::new(SchemaBoundSnapshot {
                schema: self.clone(),
                model,
            }),
            property_bytes,
        ))
    }

    /// Atomic admission into CORE-006's current typed model. Only exact
    /// review-core v1 is representable, so custom rules cannot be mistaken
    /// for supported extension blocks or have their payload stripped.
    /// This is an immutable semantic snapshot, not encoded portable bytes or
    /// a mutable editor session; transaction and codec gates remain separate.
    pub fn admit_document(
        &self,
        document_id: DocumentId,
        revision: Revision,
        root_child_ids: Vec<BlockId>,
        blocks: Vec<SchemaBlockInput>,
    ) -> Result<SchemaBoundDocument, DocumentAdmissionError> {
        if !self.identity().is_review() {
            return Err(SchemaError::UnsupportedSchema.into());
        }
        let model = self.decode_known_model(document_id, revision, root_child_ids, blocks)?;
        let snapshot = Arc::new(SchemaBoundSnapshot {
            schema: self.clone(),
            model,
        });
        Ok(SchemaBoundDocument { snapshot })
    }

    /// The explicit native fixed-schema factory alone may mint this bound
    /// document. Validate the same retained descriptor as staging/replay
    /// before issuing an actual schema-bound snapshot. No public codec path.
    pub(crate) fn admit_native_callout_document(
        &self,
        document_id: DocumentId,
        revision: Revision,
        root_child_ids: Vec<BlockId>,
        blocks: Vec<SchemaBlockInput>,
    ) -> Result<Arc<SchemaBoundSnapshot>, NativeConstraintAdmissionError> {
        if !self.identity().is_native_callout() || self.native_content.is_none() {
            return Err(SchemaError::UnsupportedSchema.into());
        }
        let model = self.decode_known_model(document_id, revision, root_child_ids, blocks)?;
        self.validate_native_content(&model)?;
        Ok(Arc::new(SchemaBoundSnapshot {
            schema: self.clone(),
            model,
        }))
    }

    /// Build the explicit finite native schema snapshot, with only its bound
    /// default policy. The same existing known model admission checks exact
    /// structure, full property/text costs, identities and canonical rows.
    #[cfg(feature = "native-extension-metadata")]
    pub(crate) fn admit_native_extension_metadata(
        &self,
        document_id: DocumentId,
        revision: Revision,
        roots: Vec<BlockId>,
        blocks: Vec<SchemaBlockInput>,
    ) -> Result<Arc<SchemaBoundSnapshot>, DocumentAdmissionError> {
        if self.metadata_defaults.is_none() || !self.supports_known_model() {
            return Err(SchemaError::UnsupportedSchema.into());
        }
        let model = self.decode_known_model(document_id, revision, roots, blocks)?;
        Ok(Arc::new(SchemaBoundSnapshot {
            schema: self.clone(),
            model,
        }))
    }

    /// Explicit native insertion candidate; no defaulting during a patch.
    #[cfg(feature = "native-extension-metadata")]
    pub(crate) fn native_extension_paragraph(
        &self,
        id: BlockId,
        text: RichText,
        properties: PropertyRecord,
    ) -> Result<Block, DocumentAdmissionError> {
        if self.metadata_defaults.is_none() || !self.supports_known_model() {
            return Err(SchemaError::UnsupportedSchema.into());
        }
        let mut input = SchemaBlockInput {
            id,
            block_type: "paragraph".into(),
            properties,
            child_ids: vec![],
            text: Some(text),
        };
        self.materialize_metadata_defaults(std::slice::from_mut(&mut input))?;
        self.construct_known_block(input)
    }

    #[cfg(feature = "native-extension-metadata")]
    fn materialize_metadata_defaults(
        &self,
        blocks: &mut [SchemaBlockInput],
    ) -> Result<(), SchemaError> {
        let Some(defaults) = &self.metadata_defaults else {
            return Ok(());
        };
        let mut property_bytes = 0;
        for block in blocks {
            // First check bounded original decoded shape, including duplicates.
            // Only an actually omitted approved paragraph key receives its
            // bounded Boolean default; explicit false and wrong types do not.
            account_block_property_entries(
                block
                    .properties
                    .iter()
                    .map(|(key, value)| (key.as_str(), value)),
            )?;
            if block.block_type == "paragraph" {
                for entry in defaults.iter() {
                    if !block.properties.iter().any(|(key, _)| key == entry.key()) {
                        block
                            .properties
                            .push((entry.key().into(), PropertyValue::Boolean(entry.value())));
                    }
                }
            }
            let bytes = self
                .validate_properties(&block.block_type, &block.properties)?
                .accounted_bytes();
            // Stop at the existing actual document quota, before building
            // a complete table or any live model from further input rows.
            add_charge(
                &mut property_bytes,
                bytes,
                PropertyLimit::DocumentPropertyBytes,
            )?;
        }
        Ok(())
    }

    /// One known typed constructor for initial admission and property
    /// replacement. Required metadata must already be fully materialized:
    /// no defaulting or schema rebind at this seam.
    pub(crate) fn construct_known_block(
        &self,
        input: SchemaBlockInput,
    ) -> Result<Block, DocumentAdmissionError> {
        #[cfg(feature = "native-extension-metadata")]
        if self.metadata_defaults.is_some() && input.block_type == "paragraph" {
            self.validate_properties(&input.block_type, &input.properties)?;
            if !input.child_ids.is_empty() {
                return Err(SchemaError::InvalidFieldShape.into());
            }
            let text = input.text.ok_or(SchemaError::InvalidFieldShape)?;
            let mut metadata = Vec::with_capacity(input.properties.len());
            for (key, value) in input.properties {
                let PropertyValue::Boolean(value) = value else {
                    return Err(SchemaError::InvalidProperty.into());
                };
                metadata.push(ExtensionBooleanValue::new(key, value));
            }
            metadata.sort_by(|left, right| left.key().cmp(right.key()));
            return Ok(Block::paragraph_with_extension_metadata(
                input.id, text, metadata,
            ));
        }
        construct_block(input)
    }

    // Same existing typed known-model admission and accounting for ordinary
    // and explicitly supported native schema. Not a schema-bound snapshot
    // mint; the selected caller completes its exact policy first.
    fn decode_known_model(
        &self,
        document_id: DocumentId,
        revision: Revision,
        root_child_ids: Vec<BlockId>,
        blocks: Vec<SchemaBlockInput>,
    ) -> Result<Arc<DocumentSnapshot>, DocumentAdmissionError> {
        if blocks.len() > MAX_BLOCK_COUNT {
            return Err(DocumentAdmissionError::Model(
                ModelError::BlockCountExceeded,
            ));
        }
        // Each admitted block has one incoming root or parent reference. An
        // over-count already disproves admissibility before expansion.
        let mut references = root_child_ids.len();
        if references > MAX_BLOCK_COUNT {
            return Err(DocumentAdmissionError::Model(ModelError::InvalidParent));
        }
        for block in &blocks {
            references = references
                .checked_add(block.child_ids.len())
                .filter(|count| *count <= MAX_BLOCK_COUNT)
                .ok_or(DocumentAdmissionError::Model(ModelError::InvalidParent))?;
        }
        #[cfg(feature = "native-extension-metadata")]
        let blocks = {
            let mut blocks = blocks;
            self.materialize_metadata_defaults(&mut blocks)?;
            blocks
        };
        let decoded_property_bytes = self.validate_document_property_total(
            blocks
                .iter()
                .map(|block| (block.block_type.as_str(), &block.properties)),
        )?;
        let model_blocks = blocks
            .into_iter()
            .map(|input| self.construct_known_block(input))
            .collect::<Result<Vec<_>, _>>()?;
        // construct_block already checked each exact typed semantic payload.
        // Reuse the same bound-rule projection for actual model accounting;
        // a future model mapping cannot widen the accepted count or charge.
        let mut model_property_bytes = 0;
        for block in &model_blocks {
            add_charge(
                &mut model_property_bytes,
                self.validate_known_block(block)?,
                PropertyLimit::DocumentPropertyBytes,
            )?;
        }
        if model_property_bytes != decoded_property_bytes {
            return Err(SchemaError::InvalidProperty.into());
        }
        let document = Document::try_new(document_id, revision, root_child_ids, model_blocks)
            .map_err(DocumentAdmissionError::Model)?;
        Ok(document.snapshot())
    }
}

fn add_charge(total: &mut usize, charge: usize, limit: PropertyLimit) -> Result<(), SchemaError> {
    *total = total
        .checked_add(charge)
        .filter(|value| *value <= limit.maximum())
        .ok_or(SchemaError::LimitExceeded(limit))?;
    Ok(())
}
fn charge_block(total: &mut usize, charge: usize) -> Result<(), SchemaError> {
    add_charge(total, charge, PropertyLimit::BlockPropertyBytes)
}
fn check_depth(depth: usize) -> Result<(), SchemaError> {
    let limit = PropertyLimit::PropertyDepth;
    if depth > limit.maximum() {
        Err(SchemaError::LimitExceeded(limit))
    } else {
        Ok(())
    }
}
/// Bound a complete prospective record using borrowed exact values before
/// materializing a property candidate or cloning any changed names.
pub(crate) fn account_block_property_entries<'a>(
    entries: impl IntoIterator<Item = (&'a str, &'a PropertyValue)>,
) -> Result<usize, SchemaError> {
    let mut bytes = 0;
    account_supplied_properties(
        entries.into_iter().map(|(key, value)| (key, Some(value))),
        |amount| charge_block(&mut bytes, amount),
    )?;
    Ok(bytes)
}

/// Shared logical property accounting traversal. Charge each record/key/value
/// without cloning caller values. A partial supplied patch can name an explicit
/// unset using None (key charge only, not a synthetic null value); decoded
/// complete records always supply Some(value). The caller supplies the budget
/// so transaction input accounting does not accidentally use a projected
/// per-block resource cap. Shape, duplicate keys, numeric safety, and depth
/// retain exactly the same meaning for both scopes.
pub(crate) fn account_supplied_properties<'a, E>(
    entries: impl IntoIterator<Item = (&'a str, Option<&'a PropertyValue>)>,
    mut charge: impl FnMut(usize) -> Result<(), E>,
) -> Result<(), E>
where
    E: From<SchemaError>,
{
    account_entries(entries, 1, &mut charge)
}

fn account_entries<'a, E>(
    entries: impl IntoIterator<Item = (&'a str, Option<&'a PropertyValue>)>,
    depth: usize,
    charge: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<(), E>
where
    E: From<SchemaError>,
{
    check_depth(depth)?;
    charge(1)?;
    let mut seen = BTreeSet::new();
    for (key, value) in entries {
        // Bound the charge before retaining another duplicate-detection key.
        charge(1)?;
        charge(key.len())?;
        if !seen.insert(key) {
            return Err(SchemaError::DuplicatePropertyKey.into());
        }
        if let Some(value) = value {
            account_value(value, depth, charge)?;
        }
    }
    Ok(())
}

fn account_value<E>(
    value: &PropertyValue,
    enclosing_depth: usize,
    charge: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<(), E>
where
    E: From<SchemaError>,
{
    match value {
        PropertyValue::Null | PropertyValue::Boolean(_) => charge(1),
        PropertyValue::Integer(number) => {
            if !(-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER).contains(number) {
                return Err(SchemaError::InvalidFieldShape.into());
            }
            charge(9)
        }
        PropertyValue::Text(text) => {
            charge(1)?;
            charge(text.len())
        }
        PropertyValue::Record(record) => account_entries(
            record
                .iter()
                .map(|(key, value)| (key.as_str(), Some(value))),
            enclosing_depth + 1,
            charge,
        ),
        PropertyValue::Array(items) => {
            let depth = enclosing_depth + 1;
            check_depth(depth)?;
            charge(1)?;
            for item in items {
                account_value(item, depth, charge)?;
            }
            Ok(())
        }
    }
}

fn validate_fields(fields: &[FieldRule], record: &PropertyRecord) -> Result<(), SchemaError> {
    let mut present = BTreeSet::new();
    for (name, value) in record {
        let index = fields
            .binary_search_by(|field| field.name.as_str().cmp(name))
            .map_err(|_| SchemaError::InvalidProperty)?;
        let field = &fields[index];
        validate_rule(&field.rule, value)?;
        present.insert(index);
    }
    if fields
        .iter()
        .enumerate()
        .any(|(index, field)| field.required && !present.contains(&index))
    {
        return Err(SchemaError::InvalidProperty);
    }
    Ok(())
}
fn validate_rule(rule: &PropertyRule, value: &PropertyValue) -> Result<(), SchemaError> {
    match (rule, value) {
        (PropertyRule::Null, PropertyValue::Null)
        | (PropertyRule::Boolean, PropertyValue::Boolean(_)) => Ok(()),
        (PropertyRule::Integer { minimum, maximum }, PropertyValue::Integer(value))
            if (minimum..=maximum).contains(&value) =>
        {
            Ok(())
        }
        (
            PropertyRule::Text {
                max_utf8_bytes,
                values,
            },
            PropertyValue::Text(value),
        ) if value.len() <= *max_utf8_bytes
            && values
                .as_ref()
                .is_none_or(|values| values.binary_search(value).is_ok()) =>
        {
            Ok(())
        }
        (PropertyRule::Array { item, max_items }, PropertyValue::Array(values))
            if values.len() <= *max_items =>
        {
            for value in values {
                validate_rule(item, value)?;
            }
            Ok(())
        }
        (PropertyRule::Record { fields }, PropertyValue::Record(record)) => {
            validate_fields(fields, record)
        }
        _ => Err(SchemaError::InvalidProperty),
    }
}

/// Decoded known block shape supplied to model admission. Text is an already
/// checked rich-text value from CORE-010 (including plain text with no runs),
/// never a parallel mark table, opaque metadata, or unvalidated wire content.
/// The caller must reject invalid wire framing and limits before constructing
/// this typed input. Unsupported extension types remain refused.
pub struct SchemaBlockInput {
    pub id: BlockId,
    pub block_type: String,
    pub properties: PropertyRecord,
    pub child_ids: Vec<BlockId>,
    pub text: Option<RichText>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DocumentAdmissionError {
    Schema(SchemaError),
    Model(ModelError),
}
impl From<SchemaError> for DocumentAdmissionError {
    fn from(error: SchemaError) -> Self {
        Self::Schema(error)
    }
}
/// Single typed semantic projection used for both admission and prospective
/// staging. Never infer a known block from display text or arbitrary extras.
pub(crate) fn known_block_properties(
    block: &Block,
) -> Result<(&'static str, PropertyRecord), SchemaError> {
    match (block.block_type(), block.properties()) {
        (BlockType::Group, BlockProperties::Empty) => Ok(("group", vec![])),
        (BlockType::Paragraph, BlockProperties::Empty) => {
            #[cfg(feature = "native-extension-metadata")]
            let properties = block
                .extension_metadata()
                .iter()
                .map(|entry| (entry.key().into(), PropertyValue::Boolean(entry.value())))
                .collect();
            #[cfg(not(feature = "native-extension-metadata"))]
            let properties = vec![];
            Ok(("paragraph", properties))
        }
        (BlockType::Heading, BlockProperties::Heading { level }) => Ok((
            "heading",
            vec![(
                "level".into(),
                PropertyValue::Integer(i64::from(level.get())),
            )],
        )),
        _ => Err(SchemaError::InvalidFieldShape),
    }
}

pub(crate) fn construct_block(input: SchemaBlockInput) -> Result<Block, DocumentAdmissionError> {
    let SchemaBlockInput {
        id,
        block_type,
        properties,
        child_ids,
        text,
    } = input;
    let block = match (block_type.as_str(), text) {
        ("group", None) => Block::group(id, child_ids),
        ("paragraph", Some(text)) if child_ids.is_empty() => Block::paragraph_with_marks(id, text),
        ("heading", Some(text)) if child_ids.is_empty() => {
            let Some((name, PropertyValue::Integer(level))) = properties.first() else {
                return Err(SchemaError::InvalidProperty.into());
            };
            if name != "level" || properties.len() != 1 {
                return Err(SchemaError::InvalidProperty.into());
            }
            let level = u8::try_from(*level).map_err(|_| SchemaError::InvalidProperty)?;
            let level = HeadingLevel::new(level).map_err(|_| SchemaError::InvalidProperty)?;
            Block::heading_with_marks(id, level, text)
        }
        _ => return Err(SchemaError::InvalidFieldShape.into()),
    };
    // The current known records are empty or one named scalar field, so this
    // exact equality does not depend on record-key order. Generic decoded
    // property validation is independent and cannot enter this fixed model.
    let (actual_type, actual_properties) = known_block_properties(&block)?;
    if actual_type != block_type || actual_properties != properties {
        return Err(SchemaError::InvalidProperty.into());
    }
    Ok(block)
}

/// Actual CORE-006 semantic snapshot plus the exact schema/profile that
/// admitted it. No parallel block representation or lossy sidecar.
pub struct SchemaBoundSnapshot {
    schema: BoundSchema,
    model: Arc<DocumentSnapshot>,
}
impl SchemaBoundSnapshot {
    /// Internal staging must reuse the exact bound rule set retained with
    /// this snapshot, not bind a different registry under a same-looking ID.
    pub(crate) fn bound_schema(&self) -> &BoundSchema {
        &self.schema
    }
    pub fn schema_identity(&self) -> &SchemaIdentity {
        self.bound_schema().identity()
    }
    pub fn validation_profile(&self) -> &'static str {
        self.bound_schema().validation_profile()
    }
    pub fn model(&self) -> &DocumentSnapshot {
        &self.model
    }
    pub fn revision(&self) -> Revision {
        self.model.revision()
    }
    pub fn root_child_ids(&self) -> &[BlockId] {
        self.model.root_child_ids()
    }
    pub fn blocks(&self) -> &[Block] {
        self.model.blocks()
    }
}

/// Admission result for the current immutable model, not authority to mutate.
/// A bound snapshot continues to retain its exact rule set even if the
/// caller's registry is dropped. Rejected candidates never replace it.
pub struct SchemaBoundDocument {
    snapshot: Arc<SchemaBoundSnapshot>,
}
impl SchemaBoundDocument {
    pub fn schema_identity(&self) -> &SchemaIdentity {
        self.snapshot.schema_identity()
    }
    pub fn validation_profile(&self) -> &'static str {
        self.snapshot.validation_profile()
    }
    pub fn snapshot(&self) -> Arc<SchemaBoundSnapshot> {
        Arc::clone(&self.snapshot)
    }
}
