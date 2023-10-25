use wasm_bindgen::JsValue;
use web_sys::console;



pub fn log(msg: &str) {
    console::log_1(&JsValue::from_str(msg));
}