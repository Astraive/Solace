//! Private generated bindings for the distinct WASM-004 profile.
//! Intentional JavaScript wrapper alone exposes an opaque host token;
//! key classes and raw generated exports are not a public API.
use crate::{
    bootstrap_exports::{
        BootstrapMarkObservation, PAIR, SCOPE, SOURCE, configured_identity, js_error,
    },
    dispatch::{BRIDGE_PROFILE, DispatchError},
    handles::{DispatchHandleError, HandleError, HandleKey, HandleRegistry},
};
use solace_core::{projection_budget::ProjectionAdmissionError, public_errors::PublicError};
use std::cell::Cell;
use wasm_bindgen::prelude::*;

thread_local! {
    // One registry for the lifetime of this actual instantiated module.
    // Disposing requires a fresh verified module instance to reopen.
    static ISSUED: Cell<bool> = const { Cell::new(false) };
}

fn handle_error(error: HandleError) -> JsValue {
    match error {
        HandleError::Open(error) => js_error(error),
        HandleError::InvalidHandle => JsValue::from_str("invalid-handle"),
        HandleError::LiveLimit => JsValue::from_str("live-handle-limit"),
        HandleError::GenerationExhausted => JsValue::from_str("handle-generation-exhausted"),
    }
}

fn rejected(
    phase: &str,
    class: &str,
    reason: &str,
    profile: &str,
    index: Option<usize>,
    limit: Option<(&str, u64)>,
) -> JsValue {
    let index = index.map(|v| v.to_string()).unwrap_or_default();
    let (limit_id, maximum) = limit
        .map(|(id, max)| (id, max.to_string()))
        .unwrap_or(("", String::new()));
    let value = format!(
        "dispatch-rejected|{phase}|{class}|{reason}|{profile}|{index}|{limit_id}|{maximum}"
    );
    if value.len() > 1024 {
        return JsValue::from_str("dispatch-not-committed|");
    }
    JsValue::from_str(&value)
}
fn dispatch_error(error: DispatchHandleError) -> JsValue {
    match error {
        DispatchHandleError::Handle(error) => handle_error(error),
        DispatchHandleError::NotCommitted => JsValue::from_str("dispatch-not-committed|"),
        DispatchHandleError::OutcomeUncertain => JsValue::from_str("dispatch-outcome-uncertain"),
        DispatchHandleError::Dispatch(DispatchError::Wire(d)) => rejected(
            "wire",
            d.class(),
            d.reason(),
            d.profile(),
            d.operation_index(),
            d.limit(),
        ),
        DispatchHandleError::Dispatch(DispatchError::Core(PublicError::Rejected(d))) => rejected(
            "core",
            d.class(),
            d.reason(),
            d.profile(),
            d.operation_index(),
            d.limit().map(|l| (l.id(), u64::from(l.maximum()))),
        ),
        DispatchHandleError::Dispatch(DispatchError::Core(PublicError::Fault(f))) => {
            JsValue::from_str(&format!(
                "dispatch-not-committed|{}",
                f.operation_index()
                    .map(|i| i.to_string())
                    .unwrap_or_default()
            ))
        }
        DispatchHandleError::Dispatch(DispatchError::Projection(
            ProjectionAdmissionError::LimitExceeded { maximum },
        )) => rejected(
            "projection",
            "quota-rejected",
            "limit-exceeded",
            BRIDGE_PROFILE,
            None,
            Some(("bridge-bulk-bytes", maximum)),
        ),
        DispatchHandleError::Dispatch(DispatchError::Projection(
            ProjectionAdmissionError::UnsupportedProjection,
        )) => rejected(
            "projection",
            "schema-mismatch",
            "unsupported-bridge-projection",
            BRIDGE_PROFILE,
            None,
            None,
        ),
    }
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
    })
}

#[wasm_bindgen]
impl WasmHandleRegistry {
    pub fn live_count(&self) -> u32 {
        self.registry.live_count() as u32
    }
    pub fn check_open(&self) -> Result<(), JsValue> {
        if self.dispatch_profile {
            self.registry.check_dispatch_open().map_err(dispatch_error)
        } else {
            self.registry.check_open().map_err(handle_error)
        }
    }
    pub fn open(&mut self, source: &[u8]) -> Result<WasmHandleKey, JsValue> {
        let key = if self.dispatch_profile {
            self.registry
                .open_dispatch_known_portable(source)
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
        self.registry
            .context_control(&key.key)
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
        self.registry
            .dispatch(&key.key, &lineage.key, source)
            .and_then(|receipt| receipt.into_compact_bytes())
            .map_err(dispatch_error)
    }
    pub fn check_handle(&self, key: &WasmHandleKey) -> Result<(), JsValue> {
        self.registry.check_handle(&key.key).map_err(handle_error)
    }
    pub fn close(&mut self, key: &WasmHandleKey) -> Result<(), JsValue> {
        self.registry.close(&key.key).map_err(handle_error)
    }
    pub fn teardown(&mut self) -> Result<(), JsValue> {
        self.registry.teardown().map_err(handle_error)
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
