//! Keeps devices alike through the hidden application folder of the user's own
//! Google Drive. Each device writes only its own files, encrypted, and merges
//! those of the others.

use std::collections::hash_map::DefaultHasher;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

use prism_core::data::Data;
use prism_core::seal;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

use crate::platform;

/// The OAuth client of the website, see docs/SYNC-SETUP.md. The extension has
/// its own in its manifest, and Android is known by its signing key.
const WEB_CLIENT_ID: &str = match option_env!("PRISM_GOOGLE_CLIENT") {
    Some(id) => id,
    None => "",
};

#[wasm_bindgen(module = "/drive.js")]
extern "C" {
    fn available(web_client: &str) -> bool;
    fn prepare(web_client: &str);
    fn token(web_client: &str, ask: bool) -> js_sys::Promise;
    fn forget(token: &str);
    fn list(token: &str) -> js_sys::Promise;
    fn read(token: &str, id: &str) -> js_sys::Promise;
    fn create(token: &str, name: &str, data: &[u8]) -> js_sys::Promise;
    fn update(token: &str, id: &str, data: &[u8]) -> js_sys::Promise;
    fn remove(token: &str, id: &str) -> js_sys::Promise;
}

/// Whether this build can sign in here
pub fn can_sign_in() -> bool {
    available(WEB_CLIENT_ID)
}

pub fn get_ready() {
    prepare(WEB_CLIENT_ID);
}

fn describe(error: JsValue) -> String {
    let message = js_sys::Reflect::get(&error, &"message".into()).ok().and_then(|m| m.as_string());
    message.unwrap_or_else(|| "something went wrong".into())
}

/// Asks Google at once, so call it straight from a press when `ask` is true.
pub fn sign_in(ask: bool) -> impl std::future::Future<Output = Result<String, String>> {
    let promise = token(WEB_CLIENT_ID, ask);
    async move {
        let value = JsFuture::from(promise).await.map_err(describe)?;
        let value = value.as_string().filter(|v| !v.is_empty());
        value.ok_or_else(|| "press Sync now to sign in again".into())
    }
}

/// Name, then id and checksum
async fn files(token: &str) -> Result<BTreeMap<String, (String, String)>, String> {
    let listed = JsFuture::from(list(token)).await.map_err(describe)?;
    let words: Vec<String> = js_sys::Array::from(&listed).iter().filter_map(|w| w.as_string()).collect();
    Ok(words.chunks_exact(3).map(|f| (f[0].clone(), (f[1].clone(), f[2].clone()))).collect())
}

fn mark(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

/// What sync says when the code cannot open a file
pub const WRONG_CODE: &str = "the recovery code does not match";

/// What the other devices have written since `seen`. Nothing is written if one
/// of their files cannot be opened, so a wrong code does no harm.
pub async fn download(
    token: &str,
    key: &[u8; 32],
    device: &str,
    seen: &mut BTreeMap<String, String>,
) -> Result<Data, String> {
    let own = format!("-{device}.json");
    let mut incoming = Data::default();
    let mut read_now = Vec::new();
    for (name, (id, checksum)) in files(token).await? {
        let theirs = (name.starts_with("state-") || name.starts_with("log-")) && !name.ends_with(&own);
        if !theirs || (!checksum.is_empty() && seen.get(&name) == Some(&checksum)) {
            continue;
        }
        let data = JsFuture::from(read(token, &id)).await.map_err(describe)?;
        let data = js_sys::Uint8Array::new(&data).to_vec();
        let text = seal::open(key, &name, &data).ok_or(WRONG_CODE)?;
        if !incoming.take_in(&text) {
            return Err("another device runs a newer version of Prism".into());
        }
        read_now.push((name, checksum));
    }
    seen.extend(read_now);
    Ok(incoming)
}

/// Writes this device's files that changed.
pub async fn upload(token: &str, key: &[u8; 32], device: &str, data: &Data) -> Result<(), String> {
    const NOTED: &str = "written";
    let there = files(token).await?;
    let noted = platform::load(NOTED).await.unwrap_or_default();
    let mut written: BTreeMap<String, (u64, String)> = serde_json::from_str(&noted).unwrap_or_default();
    for (name, text) in data.files(device) {
        let mark = mark(&text);
        let found = there.get(&name);
        if found.is_some_and(|(_, checksum)| written.get(&name).is_some_and(|(m, c)| *m == mark && c == checksum)) {
            continue;
        }
        let nonce = platform::random(seal::NONCE as u32);
        let nonce = nonce.try_into().map_err(|_| "no random numbers")?;
        let sealed = seal::seal(key, nonce, &name, &text).ok_or("could not encrypt")?;
        let done = match found {
            Some((id, _)) => update(token, id, &sealed),
            None => create(token, &name, &sealed),
        };
        let checksum = JsFuture::from(done).await.map_err(describe)?.as_string().unwrap_or_default();
        written.insert(name, (mark, checksum));
        platform::save(NOTED, &serde_json::to_string(&written).unwrap_or_default()).await;
    }
    Ok(())
}

/// Removes every file Prism has in the Drive.
pub async fn erase(token: &str) -> Result<(), String> {
    for (_, (id, _)) in files(token).await? {
        JsFuture::from(remove(token, &id)).await.map_err(describe)?;
    }
    Ok(())
}

pub fn sign_out(token: &str) {
    forget(token);
}
