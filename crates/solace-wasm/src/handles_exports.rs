//! Private generated bindings for the distinct WASM-004 profile.
//! Intentional JavaScript wrapper alone exposes an opaque host token;
//! key classes and raw generated exports are not a public API.
use crate::{
    bootstrap_exports::{
        BootstrapMarkObservation, PAIR, SCOPE, SOURCE, configured_identity, js_error,
    },
    bridge_errors::{encode_dispatch, encode_exchange, encode_handle},
    bridge_exchange::{ExchangeError, PreviewSummary},
    build_and_load::BootstrapError,
    handles::{DispatchHandleError, HandleError, HandleKey, HandleRegistry, TransferKey},
};
use solace_codec::{
    decode_error::DecodeError,
    encode::EncodeTarget,
    import_preview::{Coverage, PreviewOutcome, PreviewReportLimit, SourceDigestStatus},
};
use std::cell::Cell;
use wasm_bindgen::prelude::*;

thread_local! {
    // One registry for the lifetime of this actual instantiated module.
    // Disposing requires a fresh verified module instance to reopen.
    static ISSUED: Cell<bool> = const { Cell::new(false) };
}

// The product profile expands the original owner expression without a
// timer. The isolated feature records only the actual nonnested call.
#[cfg(feature = "boundary-cost-verification")]
macro_rules! measured_owner {
    ($tag:ident, $owner:expr) => {
        crate::boundary_cost::measure(crate::boundary_cost::Tag::$tag, || $owner)
    };
}
#[cfg(not(feature = "boundary-cost-verification"))]
macro_rules! measured_owner {
    ($tag:ident, $owner:expr) => {
        $owner
    };
}

fn handle_error(error: HandleError) -> JsValue {
    JsValue::from_str(&encode_handle(error))
}

fn dispatch_error(error: DispatchHandleError) -> JsValue {
    JsValue::from_str(&encode_dispatch(error))
}
fn exchange_error(error: ExchangeError) -> JsValue {
    JsValue::from_str(&encode_exchange(error))
}

#[wasm_bindgen]
pub fn solace_exchange_build_metadata() -> String {
    format!(
        "wasm007-explicit-exchange-v1|5|wasm007-bounded-snapshot-exchange-v1|1|{PAIR}|{SOURCE}|open-projected-known-portable-v1,read-known-handle-state-v1,read-dispatch-context-v1,dispatch-compact-v1,read-compact-result-v1,check-patch-continuity-v1,carry-held-context-v1,close-handle-v1,teardown-handles-v1,begin-snapshot-v1,begin-portable-export-v1,read-exchange-chunk-v1,complete-exchange-transfer-v1,adopt-completed-snapshot-v1,begin-portable-import-v1,write-import-chunk-v1,preview-import-v1,accept-known-import-v1,cancel-exchange-transfer-v1"
    )
}
#[wasm_bindgen]
pub fn solace_patches_build_metadata() -> String {
    format!(
        "wasm006-compact-patches-v1|4|wasm006-bounded-compact-patch-v1|1|{PAIR}|{SOURCE}|open-projected-known-portable-v1,read-known-handle-state-v1,read-dispatch-context-v1,dispatch-compact-v1,read-compact-result-v1,check-patch-continuity-v1,carry-held-context-v1,close-handle-v1,teardown-handles-v1"
    )
}
#[wasm_bindgen]
pub fn solace_dispatch_build_metadata() -> String {
    format!(
        "wasm005-revisioned-dispatch-v1|3|wasm005-bounded-dispatch-v1|1|{PAIR}|{SOURCE}|open-projected-known-portable-v1,read-known-handle-state-v1,read-dispatch-context-v1,dispatch-control-v1,close-handle-v1,teardown-handles-v1"
    )
}
#[wasm_bindgen]
pub fn solace_handles_build_metadata() -> String {
    format!(
        "wasm004-handles-v1|2|wasm004-known-handle-read-close-v1|1|{PAIR}|{SOURCE}|open-known-portable-handles-v1,read-known-handle-state-v1,close-handle-v1,teardown-handles-v1"
    )
}

#[wasm_bindgen]
pub struct WasmHandleKey {
    key: HandleKey,
}

#[wasm_bindgen]
pub struct WasmHandleRegistry {
    registry: HandleRegistry,
    dispatch_profile: bool,
    compact_profile: bool,
    exchange_profile: bool,
}

#[wasm_bindgen]
pub fn solace_handles_registry() -> Result<WasmHandleRegistry, JsValue> {
    if !configured_identity() || SCOPE != "wasm004-handles-v1" {
        return Err(JsValue::from_str("bootstrap-not-configured"));
    }
    if ISSUED.with(|issued| issued.replace(true)) {
        return Err(JsValue::from_str("handle-registry-fault"));
    }
    Ok(WasmHandleRegistry {
        registry: HandleRegistry::new(),
        dispatch_profile: false,
        compact_profile: false,
        exchange_profile: false,
    })
}
#[wasm_bindgen]
pub fn solace_dispatch_registry() -> Result<WasmHandleRegistry, JsValue> {
    if !configured_identity() || SCOPE != "wasm005-revisioned-dispatch-v1" {
        return Err(JsValue::from_str("bootstrap-not-configured"));
    }
    if ISSUED.with(|issued| issued.replace(true)) {
        return Err(JsValue::from_str("handle-registry-fault"));
    }
    Ok(WasmHandleRegistry {
        registry: HandleRegistry::new(),
        dispatch_profile: true,
        compact_profile: false,
        exchange_profile: false,
    })
}
#[wasm_bindgen]
pub fn solace_patches_registry() -> Result<WasmHandleRegistry, JsValue> {
    if !configured_identity() || SCOPE != "wasm006-compact-patches-v1" {
        return Err(JsValue::from_str("bootstrap-not-configured"));
    }
    if ISSUED.with(|issued| issued.replace(true)) {
        return Err(JsValue::from_str("handle-registry-fault"));
    }
    Ok(WasmHandleRegistry {
        registry: HandleRegistry::new(),
        dispatch_profile: true,
        compact_profile: true,
        exchange_profile: false,
    })
}

#[wasm_bindgen]
pub fn solace_exchange_registry() -> Result<WasmHandleRegistry, JsValue> {
    if !configured_identity() || SCOPE != "wasm007-explicit-exchange-v1" {
        return Err(JsValue::from_str("bootstrap-not-configured"));
    }
    if ISSUED.with(|issued| issued.replace(true)) {
        return Err(JsValue::from_str("handle-registry-fault"));
    }
    Ok(WasmHandleRegistry {
        registry: HandleRegistry::new(),
        dispatch_profile: true,
        compact_profile: true,
        exchange_profile: true,
    })
}

// Explicit ordinary history profile. Neither legacy profile constructors
// nor the sealed verification or measurement features enable this route.
#[cfg(feature = "ordinary-history-replay")]
#[wasm_bindgen]
pub fn solace_history_build_metadata() -> String {
    format!(
        "wasm015-history-replay-v1|6|wasm015-bounded-history-control-v1|1|{PAIR}|{SOURCE}|open-projected-known-portable-v1,read-known-handle-state-v1,read-dispatch-context-v1,dispatch-compact-v1,read-compact-result-v1,check-patch-continuity-v1,carry-held-context-v1,close-handle-v1,teardown-handles-v1,begin-snapshot-v1,begin-portable-export-v1,read-exchange-chunk-v1,complete-exchange-transfer-v1,adopt-completed-snapshot-v1,begin-portable-import-v1,write-import-chunk-v1,preview-import-v1,accept-known-import-v1,cancel-exchange-transfer-v1,read-history-state-v1,replay-local-history-v1,end-typing-run-v1"
    )
}

#[cfg(feature = "ordinary-history-replay")]
#[wasm_bindgen]
pub fn solace_history_registry() -> Result<WasmHandleRegistry, JsValue> {
    if !configured_identity() || SCOPE != "wasm015-history-replay-v1" {
        return Err(JsValue::from_str("bootstrap-not-configured"));
    }
    if ISSUED.with(|issued| issued.replace(true)) {
        return Err(JsValue::from_str("handle-registry-fault"));
    }
    Ok(WasmHandleRegistry {
        registry: HandleRegistry::new(),
        dispatch_profile: true,
        compact_profile: true,
        exchange_profile: true,
    })
}

// Measurement-only metadata and registry configuration. The ordinary
// product constructor still refuses this scope; the test artifact uses
// the same existing exchange-capable registry and generated classes.
#[cfg(feature = "boundary-cost-verification")]
#[wasm_bindgen]
pub fn solace_boundary_cost_build_metadata() -> String {
    format!(
        "wasm011-boundary-cost-fixture-v1|1|wasm011-boundary-cost-observation-v1|1|{PAIR}|{SOURCE}|open-projected-known-portable-v1,read-known-handle-state-v1,read-dispatch-context-v1,dispatch-compact-v1,read-compact-result-v1,check-patch-continuity-v1,carry-held-context-v1,close-handle-v1,teardown-handles-v1,begin-snapshot-v1,begin-portable-export-v1,read-exchange-chunk-v1,complete-exchange-transfer-v1,adopt-completed-snapshot-v1,begin-portable-import-v1,write-import-chunk-v1,preview-import-v1,accept-known-import-v1,cancel-exchange-transfer-v1,measure-boundary-cost-v1"
    )
}

#[cfg(feature = "boundary-cost-verification")]
#[wasm_bindgen]
pub fn solace_boundary_cost_registry() -> Result<WasmHandleRegistry, JsValue> {
    if !configured_identity() || SCOPE != "wasm011-boundary-cost-fixture-v1" {
        return Err(JsValue::from_str("bootstrap-not-configured"));
    }
    if ISSUED.with(|issued| issued.replace(true)) {
        return Err(JsValue::from_str("handle-registry-fault"));
    }
    Ok(WasmHandleRegistry {
        registry: measured_owner!(RegistryNew, HandleRegistry::new()),
        dispatch_profile: true,
        compact_profile: true,
        exchange_profile: true,
    })
}

#[wasm_bindgen]
pub struct WasmTransferKey {
    key: TransferKey,
}
#[wasm_bindgen]
pub struct WasmPreviewSummary {
    summary: PreviewSummary,
}
#[wasm_bindgen]
impl WasmPreviewSummary {
    pub fn outcome(&self) -> String {
        match self.summary.outcome {
            PreviewOutcome::ValidatedCompatible => "validated-compatible",
            PreviewOutcome::InspectionOnlyPreserved => "inspection-only-preserved",
            PreviewOutcome::RejectedUnsupported => "rejected-unsupported",
            PreviewOutcome::RejectedInvalid => "rejected-invalid",
            PreviewOutcome::RejectedReportLimit => "rejected-report-limit",
            PreviewOutcome::Unavailable => "unavailable",
        }
        .to_owned()
    }
    pub fn coverage(&self) -> String {
        match self.summary.coverage {
            Coverage::Complete => "complete",
            Coverage::Partial => "partial",
        }
        .to_owned()
    }
    pub fn source_bytes(&self) -> u32 {
        self.summary.source_byte_length as u32
    }
    pub fn digest_status(&self) -> String {
        match self.summary.digest_status {
            SourceDigestStatus::NotComputed => "not-computed",
        }
        .to_owned()
    }
    pub fn finding_count(&self) -> u32 {
        self.summary.finding_count as u32
    }
    pub fn pending_known(&self) -> bool {
        self.summary.pending_known
    }
    pub fn report_limit(&self) -> String {
        match self.summary.report_limit {
            None => "",
            Some(PreviewReportLimit::Records) => "records",
            Some(PreviewReportLimit::Bytes) => "bytes",
        }
        .to_owned()
    }
    pub fn diagnostic(&self) -> String {
        match self.summary.diagnostic {
            None => String::new(),
            Some(DecodeError::Rejected(d)) => {
                crate::bridge_errors::encode_bootstrap(BootstrapError::PortableRejected(d))
            }
            Some(DecodeError::Internal(_)) => "preview-unavailable".to_owned(),
        }
    }
    pub fn identity(&self) -> String {
        self.summary.identity.map_or_else(String::new, |i| {
            format!(
                "{}|{}|{}|{}|{}|{}|{}|{}|{}",
                i.format,
                i.format_version,
                i.encoding,
                i.schema_id,
                i.schema_version,
                i.validation_profile,
                i.segmentation_profile,
                i.required_features,
                i.optional_features
            )
        })
    }
}

fn selected_target<'a>(
    present: bool,
    format: &'a str,
    version: u32,
    encoding: &'a str,
) -> Option<EncodeTarget<'a>> {
    present.then_some(EncodeTarget {
        format,
        format_version: version,
        encoding,
        required_features: &[],
        optional_features: &[],
    })
}
impl WasmHandleRegistry {
    fn require_exchange(&self) -> Result<(), JsValue> {
        if !self.exchange_profile {
            return Err(JsValue::from_str("bootstrap-not-configured"));
        }
        Ok(())
    }
}

#[wasm_bindgen]
impl WasmHandleRegistry {
    pub fn begin_snapshot(&mut self, key: &WasmHandleKey) -> Result<WasmTransferKey, JsValue> {
        self.require_exchange()?;
        measured_owner!(BeginSnapshot, self.registry.begin_snapshot(&key.key))
            .map(|key| WasmTransferKey { key })
            .map_err(exchange_error)
    }
    pub fn begin_export(
        &mut self,
        key: &WasmHandleKey,
        present: bool,
        format: &str,
        version: u32,
        encoding: &str,
    ) -> Result<WasmTransferKey, JsValue> {
        self.require_exchange()?;
        measured_owner!(
            BeginExport,
            self.registry.begin_export(
                &key.key,
                selected_target(present, format, version, encoding)
            )
        )
        .map(|key| WasmTransferKey { key })
        .map_err(exchange_error)
    }
    pub fn transfer_total(&self, key: &WasmTransferKey) -> Result<u32, JsValue> {
        self.require_exchange()?;
        measured_owner!(TransferTotal, self.registry.transfer_info(&key.key))
            .map(|i| i.total)
            .map_err(exchange_error)
    }
    pub fn transfer_context(&mut self, key: &WasmTransferKey) -> Result<Vec<u8>, JsValue> {
        self.require_exchange()?;
        measured_owner!(
            TransferContext,
            self.registry.transfer_context_control(&key.key)
        )
        .map_err(exchange_error)
    }
    pub fn read_chunk(&mut self, key: &WasmTransferKey, index: u32) -> Result<Vec<u8>, JsValue> {
        self.require_exchange()?;
        measured_owner!(ReadChunk, self.registry.transfer_chunk(&key.key, index))
            .map_err(exchange_error)
    }
    pub fn finish_output(&mut self, key: &WasmTransferKey) -> Result<(), JsValue> {
        self.require_exchange()?;
        measured_owner!(FinishOutput, self.registry.finish_output(&key.key)).map_err(exchange_error)
    }
    pub fn adopt_snapshot(
        &mut self,
        key: &WasmHandleKey,
        transfer: &WasmTransferKey,
    ) -> Result<Vec<u8>, JsValue> {
        self.require_exchange()?;
        measured_owner!(
            AdoptSnapshot,
            self.registry.adopt_snapshot(&key.key, &transfer.key)
        )
        .map_err(exchange_error)
    }
    pub fn begin_import(
        &mut self,
        present: bool,
        format: &str,
        version: u32,
        encoding: &str,
        total: u32,
    ) -> Result<WasmTransferKey, JsValue> {
        self.require_exchange()?;
        measured_owner!(
            BeginImport,
            self.registry
                .begin_import(selected_target(present, format, version, encoding), total)
        )
        .map(|key| WasmTransferKey { key })
        .map_err(exchange_error)
    }
    pub fn push_import_chunk(
        &mut self,
        key: &WasmTransferKey,
        index: u32,
        source: &[u8],
    ) -> Result<(), JsValue> {
        self.require_exchange()?;
        measured_owner!(
            PushImportChunk,
            self.registry.push_import_chunk(&key.key, index, source)
        )
        .map_err(exchange_error)
    }
    pub fn preview_import(&mut self, key: &WasmTransferKey) -> Result<WasmPreviewSummary, JsValue> {
        self.require_exchange()?;
        measured_owner!(PreviewImport, self.registry.preview_import(&key.key))
            .map(|summary| WasmPreviewSummary { summary })
            .map_err(exchange_error)
    }
    pub fn accept_import(&mut self, key: &WasmTransferKey) -> Result<WasmHandleKey, JsValue> {
        self.require_exchange()?;
        measured_owner!(AcceptImport, self.registry.accept_import(&key.key))
            .map(|key| WasmHandleKey { key })
            .map_err(exchange_error)
    }
    pub fn cancel_transfer(&mut self, key: &WasmTransferKey) -> Result<(), JsValue> {
        self.require_exchange()?;
        measured_owner!(CancelTransfer, self.registry.cancel_transfer(&key.key))
            .map_err(exchange_error)
    }
    pub fn live_count(&self) -> u32 {
        measured_owner!(LiveCount, self.registry.live_count()) as u32
    }
    pub fn check_open(&self) -> Result<(), JsValue> {
        if self.dispatch_profile {
            measured_owner!(CheckOpen, self.registry.check_dispatch_open()).map_err(dispatch_error)
        } else {
            self.registry.check_open().map_err(handle_error)
        }
    }
    pub fn open(&mut self, source: &[u8]) -> Result<WasmHandleKey, JsValue> {
        let key = if self.dispatch_profile {
            measured_owner!(Open, self.registry.open_dispatch_known_portable(source))
                .map_err(dispatch_error)?
        } else {
            self.registry
                .open_known_portable(source)
                .map_err(handle_error)?
        };
        Ok(WasmHandleKey { key })
    }
    pub fn dispatch_context(&self, key: &WasmHandleKey) -> Result<Vec<u8>, JsValue> {
        if !self.dispatch_profile {
            return Err(JsValue::from_str("invalid-handle"));
        }
        measured_owner!(ContextControl, self.registry.context_control(&key.key))
            .map_err(dispatch_error)
    }
    pub fn dispatch(
        &mut self,
        key: &WasmHandleKey,
        lineage: &WasmHandleKey,
        source: &[u8],
    ) -> Result<Vec<u8>, JsValue> {
        if !self.dispatch_profile || self.compact_profile {
            return Err(JsValue::from_str("invalid-handle"));
        }
        self.registry
            .dispatch(&key.key, &lineage.key, source)
            .and_then(|receipt| receipt.into_control_bytes())
            .map_err(dispatch_error)
    }
    pub fn dispatch_compact(
        &mut self,
        key: &WasmHandleKey,
        lineage: &WasmHandleKey,
        source: &[u8],
    ) -> Result<Vec<u8>, JsValue> {
        if !self.compact_profile {
            return Err(JsValue::from_str("invalid-handle"));
        }
        measured_owner!(
            DispatchCompact,
            self.registry
                .dispatch(&key.key, &lineage.key, source)
                .and_then(|receipt| receipt.into_compact_bytes())
        )
        .map_err(dispatch_error)
    }
    #[cfg(feature = "ordinary-history-replay")]
    pub fn history_control(
        &mut self,
        key: &WasmHandleKey,
        lineage: &WasmHandleKey,
        source: &[u8],
    ) -> Result<Vec<u8>, JsValue> {
        if !self.exchange_profile || SCOPE != "wasm015-history-replay-v1" {
            return Err(JsValue::from_str("invalid-handle"));
        }
        self.registry
            .history_control(&key.key, &lineage.key, source)
            .map_err(dispatch_error)
    }
    pub fn check_handle(&self, key: &WasmHandleKey) -> Result<(), JsValue> {
        measured_owner!(CheckHandle, self.registry.check_handle(&key.key)).map_err(handle_error)
    }
    pub fn close(&mut self, key: &WasmHandleKey) -> Result<(), JsValue> {
        measured_owner!(Close, self.registry.close(&key.key)).map_err(handle_error)
    }
    pub fn teardown(&mut self) -> Result<(), JsValue> {
        measured_owner!(Teardown, self.registry.teardown()).map_err(handle_error)
    }
    pub fn document_id(&self, key: &WasmHandleKey) -> Result<String, JsValue> {
        Ok(self
            .registry
            .document(&key.key)
            .map_err(handle_error)?
            .document_id())
    }
    pub fn is_initial_revision(&self, key: &WasmHandleKey) -> Result<bool, JsValue> {
        Ok(self
            .registry
            .document(&key.key)
            .map_err(handle_error)?
            .is_initial_revision())
    }
    pub fn root_count(&self, key: &WasmHandleKey) -> Result<u32, JsValue> {
        Ok(self
            .registry
            .document(&key.key)
            .map_err(handle_error)?
            .root_count())
    }
    pub fn root_id(&self, key: &WasmHandleKey, index: u32) -> Result<String, JsValue> {
        self.registry
            .document(&key.key)
            .map_err(handle_error)?
            .root_id(index)
            .map_err(js_error)
    }
    pub fn block_type(&self, key: &WasmHandleKey, id: &str) -> Result<String, JsValue> {
        self.registry
            .document(&key.key)
            .map_err(handle_error)?
            .block_type(id)
            .map(str::to_owned)
            .map_err(js_error)
    }
    pub fn child_count(&self, key: &WasmHandleKey, id: &str) -> Result<u32, JsValue> {
        self.registry
            .document(&key.key)
            .map_err(handle_error)?
            .child_count(id)
            .map_err(js_error)
    }
    pub fn child_id(&self, key: &WasmHandleKey, id: &str, index: u32) -> Result<String, JsValue> {
        self.registry
            .document(&key.key)
            .map_err(handle_error)?
            .child_id(id, index)
            .map_err(js_error)
    }
    pub fn text(&self, key: &WasmHandleKey, id: &str) -> Result<String, JsValue> {
        self.registry
            .document(&key.key)
            .map_err(handle_error)?
            .text(id)
            .map_err(js_error)
    }
    pub fn heading_level(&self, key: &WasmHandleKey, id: &str) -> Result<u8, JsValue> {
        self.registry
            .document(&key.key)
            .map_err(handle_error)?
            .heading_level(id)
            .map_err(js_error)
    }
    pub fn mark_run_count(&self, key: &WasmHandleKey, id: &str) -> Result<u32, JsValue> {
        self.registry
            .document(&key.key)
            .map_err(handle_error)?
            .mark_run_count(id)
            .map_err(js_error)
    }
    pub fn mark_run(
        &self,
        key: &WasmHandleKey,
        id: &str,
        index: u32,
    ) -> Result<BootstrapMarkObservation, JsValue> {
        Ok(BootstrapMarkObservation {
            run: self
                .registry
                .document(&key.key)
                .map_err(handle_error)?
                .mark_run(id, index)
                .map_err(js_error)?,
        })
    }
}
