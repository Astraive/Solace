//! Finite native whole-document diagnostics. No source strings, keys,
//! offsets, arbitrary causes, or fabricated operation index are retained.
use crate::encode::{PORTABLE_PROFILE, PortableLimit};
use solace_core::{
    block_schema::CORE_VALIDATION_PROFILE,
    public_errors::{PublicClass, PublicLimit, PublicReason},
};
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecodeLimit {
    Portable(PortableLimit),
    Core(PublicLimit),
}
impl DecodeLimit {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Portable(value) => value.id(),
            Self::Core(value) => value.id(),
        }
    }
    pub const fn maximum(self) -> usize {
        match self {
            Self::Portable(value) => value.maximum(),
            Self::Core(value) => value.maximum() as usize,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PortableReason {
    InvalidFieldShape,
    InvalidScalarEncoding,
    InvalidNumberEncoding,
    DuplicatePropertyKey,
    UnsupportedFormat,
    UnsupportedFormatVersion,
    UnsupportedEncoding,
    UnsupportedSchema,
    UnsupportedValidationProfile,
    UnsupportedSegmentationProfile,
    UnsupportedRequiredFeature,
    UnsupportedFormatField,
}
impl PortableReason {
    const fn class(self) -> PublicClass {
        match self {
            Self::InvalidFieldShape
            | Self::InvalidScalarEncoding
            | Self::InvalidNumberEncoding
            | Self::DuplicatePropertyKey => PublicClass::MalformedData,
            _ => PublicClass::SchemaMismatch,
        }
    }
    const fn id(self) -> &'static str {
        match self {
            Self::InvalidFieldShape => "invalid-field-shape",
            Self::InvalidScalarEncoding => "invalid-scalar-encoding",
            Self::InvalidNumberEncoding => "invalid-number-encoding",
            Self::DuplicatePropertyKey => "duplicate-property-key",
            Self::UnsupportedFormat => "unsupported-format",
            Self::UnsupportedFormatVersion => "unsupported-format-version",
            Self::UnsupportedEncoding => "unsupported-format-encoding",
            Self::UnsupportedSchema => "unsupported-schema",
            Self::UnsupportedValidationProfile => "unsupported-validation-profile",
            Self::UnsupportedSegmentationProfile => "unsupported-segmentation-profile",
            Self::UnsupportedRequiredFeature => "unsupported-required-feature",
            Self::UnsupportedFormatField => "unsupported-format-field",
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Reason {
    Portable(PortableReason),
    Core(PublicReason),
    Limit(DecodeLimit),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DecodeDiagnostic(Reason);
impl DecodeDiagnostic {
    pub(crate) const fn is_unsupported_meaning(self) -> bool {
        matches!(
            self.0,
            Reason::Portable(
                PortableReason::UnsupportedFormat
                    | PortableReason::UnsupportedFormatVersion
                    | PortableReason::UnsupportedEncoding
                    | PortableReason::UnsupportedSchema
                    | PortableReason::UnsupportedValidationProfile
                    | PortableReason::UnsupportedSegmentationProfile
                    | PortableReason::UnsupportedRequiredFeature
                    | PortableReason::UnsupportedFormatField
            ) | Reason::Core(
                PublicReason::UnsupportedSchema
                    | PublicReason::UnsupportedValidationProfile
                    | PublicReason::UnknownBlockType
                    | PublicReason::UnknownMark
            )
        )
    }
    pub const fn class(self) -> PublicClass {
        match self.0 {
            Reason::Portable(value) => value.class(),
            Reason::Core(value) => value.class(),
            Reason::Limit(_) => PublicClass::QuotaRejected,
        }
    }
    pub const fn reason(self) -> &'static str {
        match self.0 {
            Reason::Portable(value) => value.id(),
            Reason::Core(value) => value.id(),
            Reason::Limit(_) => "limit-exceeded",
        }
    }
    pub const fn profile(self) -> &'static str {
        match self.0 {
            Reason::Core(_) | Reason::Limit(DecodeLimit::Core(_)) => CORE_VALIDATION_PROFILE,
            _ => PORTABLE_PROFILE,
        }
    }
    pub const fn limit(self) -> Option<DecodeLimit> {
        match self.0 {
            Reason::Limit(limit) => Some(limit),
            Reason::Core(reason) => match reason.limit() {
                Some(limit) => Some(DecodeLimit::Core(limit)),
                None => None,
            },
            _ => None,
        }
    }
}
impl fmt::Display for DecodeDiagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} / {} ({})",
            self.class().id(),
            self.reason(),
            self.profile()
        )?;
        if let Some(limit) = self.limit() {
            write!(f, ": {} maximum {}", limit.id(), limit.maximum())?;
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecodeFault {
    Unavailable,
    InconsistentAdmission,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecodeError {
    Rejected(DecodeDiagnostic),
    Internal(DecodeFault),
}
impl DecodeError {
    pub(crate) const fn portable(reason: PortableReason) -> Self {
        Self::Rejected(DecodeDiagnostic(Reason::Portable(reason)))
    }
    pub(crate) const fn core(reason: PublicReason) -> Self {
        Self::Rejected(DecodeDiagnostic(Reason::Core(reason)))
    }
    pub(crate) const fn field() -> Self {
        Self::portable(PortableReason::InvalidFieldShape)
    }
    pub(crate) const fn scalar() -> Self {
        Self::portable(PortableReason::InvalidScalarEncoding)
    }
    pub(crate) const fn number() -> Self {
        Self::portable(PortableReason::InvalidNumberEncoding)
    }
    pub(crate) const fn duplicate() -> Self {
        Self::portable(PortableReason::DuplicatePropertyKey)
    }
    pub(crate) const fn quota(limit: DecodeLimit) -> Self {
        Self::Rejected(DecodeDiagnostic(Reason::Limit(limit)))
    }
    pub(crate) const fn portable_limit(limit: PortableLimit) -> Self {
        Self::quota(DecodeLimit::Portable(limit))
    }
    pub(crate) const fn core_limit(limit: PublicLimit) -> Self {
        Self::quota(DecodeLimit::Core(limit))
    }
}
impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rejected(diagnostic) => diagnostic.fmt(f),
            Self::Internal(_) => f.write_str("internal-fault / decode-unavailable"),
        }
    }
}
impl std::error::Error for DecodeError {}
