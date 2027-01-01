//! The core's `Files`, done by a JavaScript object.
//!
//! `js/index.mjs` wraps the host's object so that errors arrive here as plain strings and a
//! listing as JSON.

use learning_studio_core::{Error, Files, Result};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    pub type JsFiles;

    #[wasm_bindgen(method, catch)]
    fn read(this: &JsFiles, path: &str) -> std::result::Result<Option<String>, JsValue>;
    #[wasm_bindgen(method, catch)]
    fn write(this: &JsFiles, path: &str, text: &str) -> std::result::Result<(), JsValue>;
    #[wasm_bindgen(method, catch)]
    fn append(this: &JsFiles, path: &str, lines: &str) -> std::result::Result<(), JsValue>;
    #[wasm_bindgen(method, catch)]
    fn remove(this: &JsFiles, path: &str) -> std::result::Result<(), JsValue>;
    #[wasm_bindgen(method, catch)]
    fn list(this: &JsFiles, folder: &str) -> std::result::Result<String, JsValue>;
}

fn failed(e: JsValue) -> Error {
    Error::Files(
        e.as_string()
            .unwrap_or_else(|| "a file operation failed".into()),
    )
}

impl Files for JsFiles {
    fn read(&self, path: &str) -> Result<Option<String>> {
        JsFiles::read(self, path).map_err(failed)
    }

    fn write(&mut self, path: &str, text: &str) -> Result<()> {
        JsFiles::write(self, path, text).map_err(failed)
    }

    fn append(&mut self, path: &str, lines: &str) -> Result<()> {
        JsFiles::append(self, path, lines).map_err(failed)
    }

    fn remove(&mut self, path: &str) -> Result<()> {
        JsFiles::remove(self, path).map_err(failed)
    }

    fn list(&self, folder: &str) -> Result<Vec<String>> {
        let listing = JsFiles::list(self, folder).map_err(failed)?;
        serde_json::from_str(&listing).map_err(|e| Error::Files(format!("bad file list: {e}")))
    }
}
