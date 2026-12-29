//! Generated glue is private to the intentional JavaScript wrapper, never
//! an independently stable ABI or raw pointer/handle API.
use crate::build_and_load::{BootstrapDocument, BootstrapError, BootstrapMarkRun};
use wasm_bindgen::prelude::*;

pub(crate) const PAIR: &str = match option_env!("SOLACE_BOOTSTRAP_BUILD_PAIR") {
    Some(value) => value,
    None => "unconfigured",
};
pub(crate) const SOURCE: &str = match option_env!("SOLACE_BOOTSTRAP_SOURCE_REVISION") {
    Some(value) => value,
    None => "unconfigured",
};

pub(crate) const SCOPE: &str = match option_env!("SOLACE_BOOTSTRAP_SCOPE") {
    Some(value) => value,
    None => "unconfigured",
};

pub(crate) fn configured_identity() -> bool {
    PAIR.len() == 64
        && SOURCE.len() == 40
        && PAIR
            .bytes()
            .chain(SOURCE.bytes())
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[wasm_bindgen]
pub fn solace_bootstrap_build_metadata() -> String {
    format!(
        "wasm003-bootstrap-v1|1|wasm003-known-portable-read-v1|1|{PAIR}|{SOURCE}|open-known-portable-v1,read-known-state-v1,cleanup-bootstrap-v1"
    )
}

pub(crate) fn js_error(error: BootstrapError) -> JsValue {
    if let BootstrapError::PortableRejected(diagnostic) = error {
        // The private adapter encoding contains only actual finite codec
        // discriminators and, when present, the reviewed limit ID/maximum.
        // No source bytes, keys, caller offsets, or arbitrary error display.
        let mut value = format!(
            "portable-rejected|{}|{}|{}",
            diagnostic.class().id(),
            diagnostic.reason(),
            diagnostic.profile()
        );
        if let Some(limit) = diagnostic.limit() {
            value.push_str(&format!("|{}|{}", limit.id(), limit.maximum()));
        }
        if value.len() > 1024 {
            return JsValue::from_str("internal-bootstrap");
        }
        return JsValue::from_str(&value);
    }
    JsValue::from_str(error.code())
}

#[wasm_bindgen]
pub struct BootstrapDocumentHandle {
    document: BootstrapDocument,
}

#[wasm_bindgen]
pub fn solace_bootstrap_open(source: &[u8]) -> Result<BootstrapDocumentHandle, JsValue> {
    if !configured_identity() || SCOPE != "wasm003-bootstrap-v1" {
        return Err(JsValue::from_str("bootstrap-not-configured"));
    }
    Ok(BootstrapDocumentHandle {
        document: BootstrapDocument::open_known_portable(source).map_err(js_error)?,
    })
}

#[wasm_bindgen]
impl BootstrapDocumentHandle {
    pub fn document_id(&self) -> String {
        self.document.document_id()
    }
    pub fn is_initial_revision(&self) -> bool {
        self.document.is_initial_revision()
    }
    pub fn root_count(&self) -> u32 {
        self.document.root_count()
    }
    pub fn root_id(&self, index: u32) -> Result<String, JsValue> {
        self.document.root_id(index).map_err(js_error)
    }
    pub fn block_type(&self, id: &str) -> Result<String, JsValue> {
        self.document
            .block_type(id)
            .map(str::to_owned)
            .map_err(js_error)
    }
    pub fn child_count(&self, id: &str) -> Result<u32, JsValue> {
        self.document.child_count(id).map_err(js_error)
    }
    pub fn child_id(&self, id: &str, index: u32) -> Result<String, JsValue> {
        self.document.child_id(id, index).map_err(js_error)
    }
    pub fn text(&self, id: &str) -> Result<String, JsValue> {
        self.document.text(id).map_err(js_error)
    }
    pub fn heading_level(&self, id: &str) -> Result<u8, JsValue> {
        self.document.heading_level(id).map_err(js_error)
    }
    pub fn mark_run_count(&self, id: &str) -> Result<u32, JsValue> {
        self.document.mark_run_count(id).map_err(js_error)
    }
    pub fn mark_run(&self, id: &str, index: u32) -> Result<BootstrapMarkObservation, JsValue> {
        Ok(BootstrapMarkObservation {
            run: self.document.mark_run(id, index).map_err(js_error)?,
        })
    }
}

#[wasm_bindgen]
pub struct BootstrapMarkObservation {
    pub(crate) run: BootstrapMarkRun,
}
#[wasm_bindgen]
impl BootstrapMarkObservation {
    #[wasm_bindgen(getter)]
    pub fn start_byte(&self) -> u32 {
        self.run.start_byte
    }
    #[wasm_bindgen(getter)]
    pub fn end_byte(&self) -> u32 {
        self.run.end_byte
    }
    #[wasm_bindgen(getter)]
    pub fn bold(&self) -> bool {
        self.run.bold
    }
    #[wasm_bindgen(getter)]
    pub fn emphasis(&self) -> bool {
        self.run.emphasis
    }
}
