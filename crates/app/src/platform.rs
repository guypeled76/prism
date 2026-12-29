//! The browser and the deployment, see platform.js.

use prism_core::time::Now;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[wasm_bindgen(module = "/platform.js")]
extern "C" {
    pub fn kind() -> String;
    #[wasm_bindgen(js_name = load)]
    fn load_js(key: &str) -> js_sys::Promise;
    #[wasm_bindgen(js_name = save)]
    fn save_js(key: &str, value: &str) -> js_sys::Promise;
    #[wasm_bindgen(js_name = change)]
    fn change_js(key: &str, change: &Closure<dyn FnMut(String) -> String>) -> js_sys::Promise;
    #[wasm_bindgen(js_name = persist)]
    fn persist_js() -> js_sys::Promise;
    #[wasm_bindgen(js_name = take)]
    fn take_js() -> js_sys::Promise;
    pub fn schedule(json: &str);
    pub fn ask_to_notify();
    pub fn changed();
    pub fn watch(wake: &Closure<dyn Fn()>);
    pub fn random(length: u32) -> Vec<u8>;
    pub fn download(name: &str, text: &str);
    pub fn can_download() -> bool;
    #[wasm_bindgen(js_name = check_updates)]
    fn check_updates_js() -> js_sys::Promise;
}

async fn text(promise: js_sys::Promise) -> Option<String> {
    JsFuture::from(promise).await.ok()?.as_string()
}

/// Empty if nothing is stored, `None` if storage cannot be read.
pub async fn load(key: &str) -> Option<String> {
    text(load_js(key)).await
}

pub async fn save(key: &str, value: &str) -> bool {
    JsFuture::from(save_js(key, value)).await.is_ok()
}

/// Changes a stored text in one transaction and gives the result.
pub async fn change(key: &str, with: impl FnMut(String) -> String + 'static) -> Option<String> {
    // Called later by the database, so it is kept until the answer is in.
    let with = Closure::<dyn FnMut(String) -> String>::new(with);
    let result = text(change_js(key, &with)).await;
    drop(with);
    result
}

pub async fn persist() {
    let _ = JsFuture::from(persist_js()).await;
}

pub async fn take() -> Vec<String> {
    let Ok(found) = JsFuture::from(take_js()).await else { return Vec::new() };
    js_sys::Array::from(&found).iter().filter_map(|item| item.as_string()).collect()
}

pub fn now() -> Now {
    let date = js_sys::Date::new_0();
    Now { ms: date.get_time() as u64, offset: -date.get_timezone_offset() as i32 }
}

/// What the Android app found when asked for a newer version
pub async fn check_updates() -> String {
    text(check_updates_js()).await.unwrap_or_default()
}
