//! Bounded, typed native diagnostic framing for the intentional bridge.
//! Preserve finite native owner diagnostics in the existing private frame.
//! Generated exports use these adapters without exposing arbitrary error text.
use crate::{
    bridge_exchange::ExchangeError,
    build_and_load::BootstrapError,
    dispatch::{BRIDGE_PROFILE, BULK_BYTES, DispatchError},
    handles::{DispatchHandleError, HandleError},
};
use solace_core::{
    projection_budget::ProjectionAdmissionError,
    public_errors::{PublicError, PublicLimit},
};

const DIAGNOSTIC_BYTES: usize = 1024;
const LOCAL_INTERNAL: &str = "internal-bootstrap";
const NOT_COMMITTED: &str = "dispatch-not-committed|";
const OUTCOME_UNCERTAIN: &str = "dispatch-outcome-uncertain";

#[derive(Clone, Copy)]
enum DispatchPhase {
    Wire,
    Core,
    Projection,
}

impl DispatchPhase {
    const fn id(self) -> &'static str {
        match self {
            Self::Wire => "wire",
            Self::Core => "core",
            Self::Projection => "projection",
        }
    }
}

/// These fragments are supplied only by the static native owners or an
/// explicitly formatted bounded numeric field. Never display an error
/// object or copy document/user strings into this framing.
fn bounded_frame(fields: &[&str], fallback: &'static str) -> String {
    let Some(extent) = fields.len().checked_sub(1).and_then(|separators| {
        fields
            .iter()
            .try_fold(separators, |total, field| total.checked_add(field.len()))
    }) else {
        return fallback.to_owned();
    };
    if extent > DIAGNOSTIC_BYTES
        || fields.iter().any(|field| {
            !field
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
    {
        return fallback.to_owned();
    }
    let mut output = String::new();
    if output.try_reserve_exact(extent).is_err() {
        return fallback.to_owned();
    }
    for (i, field) in fields.iter().enumerate() {
        if i != 0 {
            output.push('|');
        }
        output.push_str(field);
    }
    debug_assert_eq!(output.len(), extent);
    output
}

fn required_fields_present(class: &str, reason: &str, profile: &str) -> bool {
    !class.is_empty() && !reason.is_empty() && !profile.is_empty()
}

fn valid_limit(reason: &str, class: &str, limit: Option<(&str, u64)>) -> bool {
    match limit {
        Some((id, maximum)) => {
            reason == "limit-exceeded"
                && class == "quota-rejected"
                && !id.is_empty()
                && maximum != 0
                && maximum <= 9_007_199_254_740_991
        }
        None => reason != "limit-exceeded" && class != "quota-rejected",
    }
}

fn valid_index(index: Option<usize>) -> bool {
    index.is_none_or(|i| i < PublicLimit::BatchOperations.maximum() as usize)
}

fn not_committed(index: Option<usize>) -> String {
    if !valid_index(index) {
        return NOT_COMMITTED.to_owned();
    }
    let index = index.map(|i| i.to_string()).unwrap_or_default();
    bounded_frame(&["dispatch-not-committed", &index], NOT_COMMITTED)
}

/// Retain codec-specific class/reason/profile and its exact named limit.
/// Codec whole-document validation has no operation position.
pub(crate) fn encode_bootstrap(error: BootstrapError) -> String {
    let BootstrapError::PortableRejected(diagnostic) = error else {
        return error.code().to_owned();
    };
    let class = diagnostic.class().id();
    let reason = diagnostic.reason();
    let profile = diagnostic.profile();
    let limit = diagnostic
        .limit()
        .map(|value| (value.id(), value.maximum() as u64));
    if !required_fields_present(class, reason, profile) || !valid_limit(reason, class, limit) {
        return LOCAL_INTERNAL.to_owned();
    }
    match limit {
        Some((id, maximum)) => {
            let maximum = maximum.to_string();
            bounded_frame(
                &["portable-rejected", class, reason, profile, id, &maximum],
                LOCAL_INTERNAL,
            )
        }
        None => bounded_frame(
            &["portable-rejected", class, reason, profile],
            LOCAL_INTERNAL,
        ),
    }
}

pub(crate) fn encode_handle(error: HandleError) -> String {
    match error {
        HandleError::Open(error) => encode_bootstrap(error),
        HandleError::InvalidHandle => "invalid-handle".to_owned(),
        HandleError::LiveLimit => "live-handle-limit".to_owned(),
        HandleError::GenerationExhausted => "handle-generation-exhausted".to_owned(),
    }
}

fn rejected(
    phase: DispatchPhase,
    class: &'static str,
    reason: &'static str,
    profile: &'static str,
    index: Option<usize>,
    limit: Option<(&'static str, u64)>,
) -> String {
    // Any unrepresentable typed record here is a known precommit failure,
    // not a new invented validation class.
    if !required_fields_present(class, reason, profile)
        || !valid_index(index)
        || !valid_limit(reason, class, limit)
    {
        return NOT_COMMITTED.to_owned();
    }
    let index = index.map(|i| i.to_string()).unwrap_or_default();
    let (id, maximum) = limit
        .map(|(id, max)| (id, max.to_string()))
        .unwrap_or(("", String::new()));
    bounded_frame(
        &[
            "dispatch-rejected",
            phase.id(),
            class,
            reason,
            profile,
            &index,
            id,
            &maximum,
        ],
        NOT_COMMITTED,
    )
}

/// Known synchronous noncommit is not the same as uncertain handoff.
/// Preserve the existing finite private frame and owner-specific diagnostics.
pub(crate) fn encode_dispatch(error: DispatchHandleError) -> String {
    match error {
        DispatchHandleError::Handle(error) => encode_handle(error),
        DispatchHandleError::NotCommitted => not_committed(None),
        DispatchHandleError::TransferBusy => "dispatch-busy".to_owned(),
        DispatchHandleError::OutcomeUncertain => OUTCOME_UNCERTAIN.to_owned(),
        DispatchHandleError::Dispatch(DispatchError::Wire(d)) => rejected(
            DispatchPhase::Wire,
            d.class(),
            d.reason(),
            d.profile(),
            d.operation_index(),
            d.limit(),
        ),
        DispatchHandleError::Dispatch(DispatchError::Core(PublicError::Rejected(d))) => rejected(
            DispatchPhase::Core,
            d.class(),
            d.reason(),
            d.profile(),
            d.operation_index(),
            d.limit().map(|l| (l.id(), u64::from(l.maximum()))),
        ),
        DispatchHandleError::Dispatch(DispatchError::Core(PublicError::Fault(f))) => {
            not_committed(f.operation_index())
        }
        DispatchHandleError::Dispatch(DispatchError::Projection(
            ProjectionAdmissionError::LimitExceeded { maximum },
        )) => {
            // This is the declared bridge projection profile, not an
            // arbitrary native caller's alternative accounting budget.
            if maximum != BULK_BYTES {
                return NOT_COMMITTED.to_owned();
            }
            rejected(
                DispatchPhase::Projection,
                "quota-rejected",
                "limit-exceeded",
                BRIDGE_PROFILE,
                None,
                Some(("bridge-bulk-bytes", maximum)),
            )
        }
        DispatchHandleError::Dispatch(DispatchError::Projection(
            ProjectionAdmissionError::UnsupportedProjection,
        )) => rejected(
            DispatchPhase::Projection,
            "schema-mismatch",
            "unsupported-bridge-projection",
            BRIDGE_PROFILE,
            None,
            None,
        ),
    }
}

/// Exchange is a separate read-only/explicit-open boundary; no codec
/// failure or transfer refusal is mislabeled as a failed committed edit.
pub(crate) fn encode_exchange(error: ExchangeError) -> String {
    match error {
        ExchangeError::Handle(error) => encode_handle(error),
        ExchangeError::Dispatch(error) => encode_dispatch(error),
        ExchangeError::Busy => "exchange-busy".to_owned(),
        ExchangeError::InvalidTransfer => "invalid-transfer".to_owned(),
        ExchangeError::Sequence => "transfer-sequence".to_owned(),
        ExchangeError::Incomplete => "transfer-incomplete".to_owned(),
        ExchangeError::TransferExhausted => "transfer-generation-exhausted".to_owned(),
        ExchangeError::BulkLimit => bounded_frame(
            &[
                "exchange-bulk-limit",
                "quota-rejected",
                "limit-exceeded",
                BRIDGE_PROFILE,
                "bridge-bulk-bytes",
                "134217728",
            ],
            "exchange-output-unavailable",
        ),
        ExchangeError::ChunkLimit => bounded_frame(
            &[
                "exchange-chunk-limit",
                "quota-rejected",
                "limit-exceeded",
                BRIDGE_PROFILE,
                "bridge-chunk-bytes",
                "1048576",
            ],
            "exchange-output-unavailable",
        ),
        ExchangeError::ChunkExtent => bounded_frame(
            &[
                "exchange-chunk-extent",
                "malformed-data",
                "invalid-field-shape",
                BRIDGE_PROFILE,
            ],
            "exchange-output-unavailable",
        ),
        ExchangeError::MissingTarget => "missing-target".to_owned(),
        ExchangeError::StaleCapture => "stale-capture".to_owned(),
        ExchangeError::OutputUnavailable | ExchangeError::Snapshot(_) => {
            "exchange-output-unavailable".to_owned()
        }
        ExchangeError::Encode(error) => {
            let class = error.class();
            let reason = error.reason();
            let profile = error.profile();
            if let Some(limit) = error.limit() {
                let maximum = limit.maximum().to_string();
                bounded_frame(
                    &[
                        "portable-encode-rejected",
                        class,
                        reason,
                        profile,
                        limit.id(),
                        &maximum,
                    ],
                    "exchange-output-unavailable",
                )
            } else {
                bounded_frame(
                    &["portable-encode-rejected", class, reason, profile],
                    "exchange-output-unavailable",
                )
            }
        }
    }
}

#[cfg(test)]
mod frame_calibration {
    use super::*;

    #[test]
    fn explicit_exchange_errors_keep_finite_owner_reasons() {
        use solace_codec::encode::{EncodeError, PortableLimit};
        assert_eq!(
            encode_exchange(ExchangeError::MissingTarget),
            "missing-target"
        );
        assert_eq!(
            encode_exchange(ExchangeError::Encode(EncodeError::Limit(
                PortableLimit::MarkRuns
            ))),
            "portable-encode-rejected|quota-rejected|limit-exceeded|portable-format-v1|portable-mark-runs|262144"
        );
        assert_eq!(
            encode_exchange(ExchangeError::Encode(EncodeError::OutputUnavailable)),
            "portable-encode-rejected|internal-fault|output-unavailable|portable-format-v1"
        );
        assert_eq!(
            encode_exchange(ExchangeError::BulkLimit),
            "exchange-bulk-limit|quota-rejected|limit-exceeded|wasm-bridge-v1|bridge-bulk-bytes|134217728"
        );
        assert_eq!(
            encode_exchange(ExchangeError::ChunkLimit),
            "exchange-chunk-limit|quota-rejected|limit-exceeded|wasm-bridge-v1|bridge-chunk-bytes|1048576"
        );
        assert_eq!(
            encode_exchange(ExchangeError::ChunkExtent),
            "exchange-chunk-extent|malformed-data|invalid-field-shape|wasm-bridge-v1"
        );
        assert_eq!(
            encode_dispatch(DispatchHandleError::TransferBusy),
            "dispatch-busy"
        );
    }

    #[test]
    fn pure_local_writer_accepts_exact_extent_and_refuses_oversized_inert_value() {
        // Local counting calibration only. The production-facing encoders
        // never accept arbitrary string fields from a host or document.
        let exact = "q".repeat(DIAGNOSTIC_BYTES);
        assert_eq!(bounded_frame(&[&exact], LOCAL_INTERNAL).len(), 1024);
        let one_more = "q".repeat(DIAGNOSTIC_BYTES + 1);
        assert_eq!(bounded_frame(&[&one_more], LOCAL_INTERNAL), LOCAL_INTERNAL);
        // Framing delimiters are included in the actual encoded extent.
        let a = "q".repeat(DIAGNOSTIC_BYTES - 2);
        assert_eq!(bounded_frame(&[&a, "q"], LOCAL_INTERNAL).len(), 1024);
        assert_eq!(bounded_frame(&[&a, "qq"], LOCAL_INTERNAL), LOCAL_INTERNAL);
    }
}
