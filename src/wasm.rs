use crate::runtime::{Data, Session};
use wasm_bindgen::prelude::*;

/// Thin JSON-string bridge. All flow semantics remain in `runtime::Session`.
#[wasm_bindgen]
pub struct WasmSession {
    inner: Session,
}

#[wasm_bindgen]
impl WasmSession {
    #[wasm_bindgen(constructor)]
    pub fn new(design_json: &str, concept: &str, action: &str, inputs_json: &str) -> Result<WasmSession, JsValue> {
        let design = serde_json::from_str(design_json).map_err(js_error)?;
        let inputs: Data = serde_json::from_str(inputs_json).map_err(js_error)?;
        let inner = Session::start(design, concept, action, inputs).map_err(js_error)?;
        Ok(Self { inner })
    }

    pub fn next_json(&mut self) -> Result<String, JsValue> {
        let signal = self.inner.next().map_err(js_error)?;
        serde_json::to_string(&signal).map_err(js_error)
    }

    pub fn decide(&mut self, approved: bool) -> Result<(), JsValue> {
        self.inner.decide(approved).map_err(js_error)
    }

    pub fn complete_json(&mut self, outputs_json: &str) -> Result<String, JsValue> {
        let outputs: Data = serde_json::from_str(outputs_json).map_err(js_error)?;
        let result = self.inner.complete(outputs).map_err(js_error)?;
        serde_json::to_string(&result).map_err(js_error)
    }

}

fn js_error(error: impl std::fmt::Display) -> JsValue { JsValue::from_str(&error.to_string()) }
