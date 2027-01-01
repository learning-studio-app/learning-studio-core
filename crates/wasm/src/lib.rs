//! The core for the plugin, as WebAssembly in Node. One object, one method: an operation's
//! name and its input as JSON, answered with JSON.

mod files;
mod json;
mod ops;

use learning_studio_core::Error;
use learning_studio_core::search::Index;
use wasm_bindgen::prelude::*;

use files::JsFiles;

#[wasm_bindgen]
pub struct Core {
    files: JsFiles,
    /// Built in memory on the first search.
    search: Option<Index>,
}

#[wasm_bindgen]
impl Core {
    #[wasm_bindgen(constructor)]
    pub fn new(files: JsFiles) -> Core {
        Core {
            files,
            search: None,
        }
    }

    /// Throws `{"code", "message"}` as a JSON string, which `js/index.mjs` turns into an
    /// `Error`.
    pub fn call(&mut self, op: &str, input: &str) -> Result<String, JsValue> {
        serde_json::from_str(input)
            .map_err(|e| Error::Refused(format!("bad input: {e}")))
            .and_then(|input| ops::call(&mut self.files, &mut self.search, op, input))
            .map(|output| output.to_string())
            .map_err(|error| {
                let code = match error {
                    Error::Refused(_) => "refused",
                    Error::Files(_) => "files",
                    Error::Remote(_) => "remote",
                };
                let thrown = serde_json::json!({ "code": code, "message": error.to_string() });
                JsValue::from_str(&thrown.to_string())
            })
    }
}
