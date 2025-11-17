use js_sys::Promise;
use wasm_bindgen::prelude::*;
use web_sys::{Blob, File};

#[wasm_bindgen(module = "/src/jsmodule/package.js")]
extern "C" {
    #[wasm_bindgen(js_name = helloWorld)]
    pub fn hello_world() -> String;
}
