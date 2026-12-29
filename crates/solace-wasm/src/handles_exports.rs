//! Private generated bindings for the distinct WASM-004 profile.
//! Intentional JavaScript wrapper alone exposes an opaque host token;
//! key classes and raw generated exports are not a public API.
use crate::{
    bootstrap_exports::{
        BootstrapMarkObservation, PAIR, SCOPE, SOURCE, configured_identity, js_error,
    },
    handles::{HandleError, HandleKey, HandleRegistry},
};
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
    })
}

#[wasm_bindgen]
impl WasmHandleRegistry {
    pub fn live_count(&self) -> u32 {
        self.registry.live_count() as u32
    }
    pub fn check_open(&self) -> Result<(), JsValue> {
        self.registry.check_open().map_err(handle_error)
    }
    pub fn open(&mut self, source: &[u8]) -> Result<WasmHandleKey, JsValue> {
        Ok(WasmHandleKey {
            key: self
                .registry
                .open_known_portable(source)
                .map_err(handle_error)?,
        })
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
