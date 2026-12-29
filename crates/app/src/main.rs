//! The pages of Prism: the one next step, the list, and the settings.

mod pages;
mod platform;
mod store;
mod sync;

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use store::Store;
use wasm_bindgen::prelude::*;

fn main() {
    console_error_panic_hook::set_once();
    // Leptos's own tasks only run once something has been mounted.
    wasm_bindgen_futures::spawn_local(async {
        match Store::open().await {
            Some(store) => {
                leptos::mount::mount_to_body(move || pages::app(store));
                start(store);
            }
            None => leptos::mount::mount_to_body(|| {
                view! { <main><p>"Prism cannot read its storage in this browser. Nothing was changed."</p></main> }
            }),
        }
    });
}

fn start(store: Store) {
    sync::get_ready();
    let wake = Closure::<dyn Fn()>::new(move || {
        spawn_local(async move {
            store.wake().await;
        })
    });
    platform::watch(&wake);
    // Listened to for as long as the page lives
    wake.forget();
    set_interval(move || store.now.set(platform::now().ms), Duration::from_secs(30));
    set_interval(move || store.sync(false), Duration::from_secs(300));
    spawn_local(async move {
        store.wake().await;
        store.sync(false);
    });
}
