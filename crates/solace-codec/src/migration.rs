//! Exact portable migration registry. The production compatibility window
//! remains v1-only; there are no registered historical conversion routes.
//! A normal current-version import is not a migration.
use crate::encode::{ENCODING, FORMAT, FORMAT_VERSION, SEGMENTATION_PROFILE};
use solace_core::block_schema::CORE_VALIDATION_PROFILE;

/// Complete identity used to select a reviewed exact source/target pair.
/// No latest, wildcard, guessed route or feature-version substitution.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MigrationIdentity<'a> {
    pub format: &'a str,
    pub format_version: u32,
    pub encoding: &'a str,
    pub schema_id: &'a str,
    pub schema_version: u32,
    pub validation_profile: &'a str,
    pub segmentation_profile: &'a str,
    pub required_features: &'a [&'a str],
    pub optional_features: &'a [&'a str],
}

/// The current known-only portable writer identity. Optional opaque data
/// still belongs to the separate guarded carrier, not a migration route.
pub const CURRENT_IDENTITY: MigrationIdentity<'static> = MigrationIdentity {
    format: FORMAT,
    format_version: FORMAT_VERSION,
    encoding: ENCODING,
    schema_id: "solace.review-core",
    schema_version: 1,
    validation_profile: CORE_VALIDATION_PROFILE,
    segmentation_profile: SEGMENTATION_PROFILE,
    required_features: &[],
    optional_features: &[],
};

/// Reviewed static route description; does not grant consent, register a
/// caller converter, or imply a host import or deployment capability.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MigrationRoute {
    pub id: &'static str,
    pub revision: u32,
    pub source: MigrationIdentity<'static>,
    pub target: MigrationIdentity<'static>,
    pub permitted_loss_fields: &'static [&'static str],
}

/// The MVP has no real historical formats or production migrators.
pub const fn migration_routes() -> &'static [MigrationRoute] {
    &[]
}

/// A missing exact pair remains unregistered. The registry cannot be
/// modified at runtime and a descriptor never executes an arbitrary route.
pub fn registered_migration(
    source: &MigrationIdentity<'_>,
    target: &MigrationIdentity<'_>,
) -> Option<&'static MigrationRoute> {
    migration_routes()
        .iter()
        .find(|route| route.source == *source && route.target == *target)
}

// The owner's approved fixture qualification is not part of production,
// including the public empty registry above. No feature switch enables it.
#[cfg(test)]
pub(crate) mod fixture;
#[cfg(test)]
mod fixture_tests;
