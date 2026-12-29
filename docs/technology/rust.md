# T1. Rust as the main language

[← Technology validation](README.md)

**Verdict: Go.** Proven in Playmate: a pure core crate and a Leptos app compiled to WebAssembly serve a website, an extension and an Android app.

## Needs

| Need | Choice | Note |
| --- | --- | --- |
| Shared rules | `crates/core`, no platform dependencies | Runs under `cargo test` on the development machine |
| UI | Leptos, client-side rendered, built with trunk | The same in all three |
| Storage | IndexedDB through a small binding | No SQLite; queries are done in memory in the core |
| Spaced repetition | `fsrs` crate | Confirm it builds for `wasm32` in the spike |
| LLM output validation | `serde` and `schemars` | Schemas from the same types as the data |
| Encryption | RustCrypto crates | Shared with Nostr later |
| Network | `fetch` from WebAssembly | Drive and Claude |

## Where it is not Rust

Android alarms, calendar, sign-in and the model runtime are Java or Kotlin, and hold no rules. The extension's page collector and some browser bindings are small pieces of JavaScript.

## Spike

`crates/core` with tasks, steps, events, merging and FSRS. Pass: tests green natively and in a `wasm32` headless browser; 10,000 events load and plan in under 100 ms on a mid-range phone.
