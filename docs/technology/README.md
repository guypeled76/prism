# 15. Technology validation

[← Design index](../design.md)

This section checks whether the technology choices can deliver the design. The stack follows Playmate, a shipping app by the same author, so several choices rest on working code. The rest is desk research (Dec 2026); nothing of Prism is built yet.

## Choices

| # | Choice | Document | Verdict | Biggest risk |
| --- | --- | --- | --- | --- |
| T1 | Rust core and Leptos UI | [rust.md](rust.md) | **Go** | Native bridges still needed on Android |
| T2 | Website, extension and Android app | [deployments.md](deployments.md) | **Go** | Reminders are new; no iOS |
| T3 | On-device model (Gemma 4) | [local-llm.md](local-llm.md) | **Go after a spike** | Web runtime is an early preview |
| T4 | Google Drive as the data store | [google-sync.md](google-sync.md) | **Go** | Key handling for encryption |
| T5 | Text to speech | [local-tts.md](local-tts.md) | **Go with system voices** | Better voices add downloads |
| T6 | Local image generation | [local-image-generation.md](local-image-generation.md) | **Dropped** | |
| T7 | Claude with the user's own key | [cloud-llm.md](cloud-llm.md) | **Go, opt-in** | Few users have a key |
| T8 | Nostr between people | [nostr.md](nostr.md) | **Not in the MVP** | |

## Taken from Playmate, and what is new

| From Playmate | New in Prism |
| --- | --- |
| Workspace of `core` and `app`; Leptos and trunk | A language model behind a trait |
| Plain web view app, no Tauri or NDK | Exact alarms and notification actions |
| Extension from the same build, reading a page on request | Extension with a background worker, side panel and nudges |
| Site on GitHub Pages; one version for all | Offline service worker |
| Drive app folder, one writer per file | Client-side encryption; IndexedDB for everything |
| Encrypted Nostr messages between friends | Deferred to phase 3 |

## Order of spikes

1. T2: Android alarms and notification actions, the largest unknown.
2. T3: Gemma 4 through LiteRT-LM on a phone.
3. T4: merge and sync across the three, with encryption.
4. T7: course maps with Claude.

Each is time-boxed, with pass criteria written beforehand, and its results are added to the document.
