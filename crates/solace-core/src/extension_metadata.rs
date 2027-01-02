//! Explicit native namespaced Boolean block metadata, gated off by default.
//!
//! A compiled schema owns a finite immutable table of exact names, declared
//! versions and defaults. This is local typed semantic data, never an
//! ownership/permission tag or an opaque portable field. No extension code,
//! network, generic schema binding or codec/wire authority is introduced.

use crate::{
    Revision,
    block_schema::{
        BoundSchema, DocumentAdmissionError, PropertyRecord, SchemaBlockInput, SchemaBoundSnapshot,
        SchemaIdentity,
    },
    model::{Block, BlockId, DocumentId},
    rich_text::RichText,
};
use std::{collections::BTreeSet, sync::Arc};

const NATIVE_SCHEMA_FAMILY: &str = "solace.native-extension-metadata";
const MAX_FIELDS: usize = 4;
const MAX_NAMESPACE_BYTES: usize = 32;
const MAX_FIELD_BYTES: usize = 64;
const MAX_KEY_BYTES: usize = 128;

pub(crate) fn reserved_identity(id: &str) -> bool {
    id == NATIVE_SCHEMA_FAMILY
        || id
            .strip_prefix(NATIVE_SCHEMA_FAMILY)
            .is_some_and(|suffix| suffix.starts_with('/'))
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BooleanField {
    pub name: String,
    pub version: u16,
    pub default: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetadataNamespace {
    pub namespace: String,
    pub fields: Vec<BooleanField>,
}

/// Finite diagnostics without rejected input names, values or caller data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MetadataRegistryError {
    EmptyRegistry,
    FieldLimit,
    DuplicateNamespace,
    DuplicateField,
    ReservedNamespace,
    InvalidNamespace,
    InvalidFieldName,
    InvalidVersion,
    IdentityLimit,
}

/// One immutable exact known field value in a typed native paragraph.
/// Only the admitted schema and checked property path can construct table
/// entries; the public API exposes borrowed names and copied Booleans.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExtensionBooleanValue {
    key: String,
    value: bool,
}
impl ExtensionBooleanValue {
    pub(crate) fn new(key: String, value: bool) -> Self {
        Self { key, value }
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub const fn value(&self) -> bool {
        self.value
    }
}

fn segment(input: &str) -> bool {
    let mut bytes = input.bytes();
    bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && !input.ends_with('-')
}

fn valid_namespace(input: &str) -> bool {
    input.len() <= MAX_NAMESPACE_BYTES && input.contains('.') && input.split('.').all(segment)
}

/// The exact immutable native schema, not a mutable generic registry or
/// document/session authority. Distinct field versions or defaults produce
/// distinct canonical schema identity. Generic schemas cannot bind this
/// reserved identity family.
#[derive(Clone)]
pub struct ExtensionMetadataSchema {
    bound: BoundSchema,
}
impl ExtensionMetadataSchema {
    pub fn compile(namespaces: Vec<MetadataNamespace>) -> Result<Self, MetadataRegistryError> {
        use MetadataRegistryError::*;
        if namespaces.is_empty() {
            return Err(EmptyRegistry);
        }
        if namespaces.len() > MAX_FIELDS {
            return Err(FieldLimit);
        }
        let mut total = 0usize;
        for namespace in &namespaces {
            if namespace.fields.is_empty() {
                return Err(EmptyRegistry);
            }
            total = total
                .checked_add(namespace.fields.len())
                .filter(|count| *count <= MAX_FIELDS)
                .ok_or(FieldLimit)?;
        }

        let mut seen_namespaces = BTreeSet::new();
        let mut defaults = Vec::with_capacity(total);
        for MetadataNamespace { namespace, fields } in namespaces {
            if !valid_namespace(&namespace) {
                return Err(InvalidNamespace);
            }
            let first = namespace.split('.').next().ok_or(InvalidNamespace)?;
            if matches!(first, "solace" | "core" | "host" | "system") {
                return Err(ReservedNamespace);
            }
            if !seen_namespaces.insert(namespace.clone()) {
                return Err(DuplicateNamespace);
            }
            let mut seen_fields = BTreeSet::new();
            for BooleanField {
                name,
                version,
                default,
            } in fields
            {
                if name.len() > MAX_FIELD_BYTES || !segment(&name) {
                    return Err(InvalidFieldName);
                }
                if version == 0 {
                    return Err(InvalidVersion);
                }
                if !seen_fields.insert(name.clone()) {
                    return Err(DuplicateField);
                }
                let key = format!("ext/{namespace}/{name}@v{version}");
                if key.len() > MAX_KEY_BYTES {
                    return Err(InvalidFieldName);
                }
                defaults.push(ExtensionBooleanValue::new(key, default));
            }
        }
        defaults.sort_by(|left, right| left.key().cmp(right.key()));
        // Each name is already delimiter-free in its segments, and field
        // registration count/UTF-8 extents are bounded before concatenation.
        let identity_entries = defaults
            .iter()
            .map(|entry| format!("{}={}", entry.key(), u8::from(entry.value())))
            .collect::<Vec<_>>()
            .join(";");
        let identity =
            SchemaIdentity::new(&format!("{NATIVE_SCHEMA_FAMILY}/{identity_entries}"), 1)
                .map_err(|_| IdentityLimit)?;
        Ok(Self {
            bound: BoundSchema::native_extension_metadata(identity, defaults),
        })
    }

    pub fn identity(&self) -> &SchemaIdentity {
        self.bound.identity()
    }

    /// Explicit native initial admission: missing registered paragraph fields
    /// materialize their declared defaults. Explicit false is not omission.
    /// No generic/portable decoding and no mutable session authority.
    pub fn admit_snapshot(
        &self,
        document_id: DocumentId,
        revision: Revision,
        roots: Vec<BlockId>,
        blocks: Vec<SchemaBlockInput>,
    ) -> Result<Arc<SchemaBoundSnapshot>, DocumentAdmissionError> {
        self.bound
            .admit_native_extension_metadata(document_id, revision, roots, blocks)
    }

    /// Explicit native typed insertion candidate. The actual current owner
    /// still checks its bound schema, identity freshness and stage guards.
    /// Omitted defaults materialize only here and explicit initial admission,
    /// never in an update patch or a replay of previously admitted rows.
    pub fn paragraph(
        &self,
        id: BlockId,
        text: RichText,
        properties: PropertyRecord,
    ) -> Result<Block, DocumentAdmissionError> {
        self.bound.native_extension_paragraph(id, text, properties)
    }
}
