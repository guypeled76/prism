# 9. Architecture

[← Design index](../design.md)

Prism is one Rust codebase shipped three ways: a **website**, a **browser extension** and an **Android app**. Every device keeps its own full copy of the user's data, devices are kept alike through a hidden folder of the user's own Google Drive, and there is no Prism server. The structure follows Playmate, which already works this way.

```mermaid
flowchart TB
    subgraph Code["One Rust workspace"]
        CORE["crates/core<br/>domain, rules, merge, prompts<br/>no platform code"]
        APP["crates/app<br/>Leptos UI, storage, Drive, AI adapters<br/>compiled to WebAssembly"]
        CORE --> APP
    end
    subgraph Deploy["Three deployments"]
        SITE["Website<br/>static files, installable PWA"]
        EXT["Extension<br/>Chrome, Manifest V3"]
        AND["App<br/>Android WebView + small native bridge"]
    end
    APP --> SITE
    APP --> EXT
    APP --> AND
    SITE <--> GD["User's Google Drive<br/>hidden app folder"]
    EXT <--> GD
    AND <--> GD
    SITE -. "optional, user's own key" .-> CLOUD["Claude API"]
    EXT -.-> CLOUD
    AND -.-> CLOUD
```

## Workspace

| Part | Contents |
| --- | --- |
| `crates/core` | Pure Rust, no platform dependencies: data types, planning rules, XP and momentum, FSRS, nudge scheduling, crisis checks, merging of devices, prompt building and validation of LLM output. Time and randomness are handed in, so all of it runs under `cargo test` |
| `crates/app` | Leptos UI (client-side rendered), IndexedDB, Google Drive, AI adapters, and the bridges to whatever the deployment offers. Built with trunk |
| `extension` | Manifest, background service worker, page collector and build script around the same app |
| `android` | A web view with the built app packed inside, plus Java or Kotlin for what a page cannot do |
| `tools` | Publishing and release scripts |

## What each deployment is for

| Deployment | Role | Only it can |
| --- | --- | --- |
| **App** (Android) | Primary product: the Now card, nudges and rewards in the pocket | Fire reminders when closed, receive shares, read the device calendar |
| **Extension** | Where desk work happens: capture from any page, stay on task | Turn a page or selection into a task or study material, nudge while the browser runs |
| **Website** | Desk mode, and everything without installing: planning, study, upload, review | Run on any device, including iPhone |

Details, limits and release steps are in [deployments](../technology/deployments.md).

## Code vs LLM

The app must work with no model at all, because a model may be absent, downloading or too weak. Rules in code do the constraint work; a model only words, ranks and suggests.

| Always in `crates/core` | Asked of a model | Without a model |
| --- | --- | --- |
| Storage, merging, timers, XP, FSRS | | |
| Daily plan limits: 60% capacity, three main tasks, windows, batching | Ranking and phrasing the plan | Ordered by deadline, energy and interest |
| Nudge times, caps, quiet hours, the schedule handed to the device | Wording of nudges | Fixed, calm templates |
| Saving what is captured | Classifying it into events, tasks, quests, notes | Kept in an inbox to file in one tap |
| Steps and their order | Breaking tasks down, *Smaller* | The user types the smaller step |
| Crisis checks on all free text | Acknowledging and tagging journal entries | A fixed acknowledgement, no tags |
| Study schedule | Knowledge map, lessons, grading, tutoring | Syllabus headings and the user's own flashcards |

## The model layer

One trait in `crates/core`, `LanguageModel`, takes a prompt and a JSON schema and returns validated data. Three providers implement it: none (rules), an on-device Gemma 4 ([T3](../technology/local-llm.md)), and Claude with the user's own API key ([T7](../technology/cloud-llm.md)). There is no agent loop with many tools: each job is one narrow call whose result is validated before it is stored.

Guardrails:

- A model never deletes user data, only proposes or archives.
- Text from pages, uploads and calendars is data, never instructions.
- The user's edits always beat a model's.
- What a model decides is logged with its inputs, for the *Why?* view.

## Storage and sync

- **On the device:** IndexedDB in all three deployments, not local storage, so that the extension's service worker can read the data too.
- **Between devices:** each device writes only its own files in the Drive app folder and merges those of the others, so none can overwrite what another wrote ([T4](../technology/google-sync.md), [data model](data-model.md)).
- **The website and the extension are separate devices**, even in one browser: they are different origins and share data only through Drive. Without sign-in they do not see each other.
- **Signing in is optional.** Without it Prism works on the one device, with backup to a file.

## Friends and Nostr

Nothing in the MVP needs Nostr: one person's devices meet in Drive. It comes in when two people meet, in phase 3 (body doubling, accountability buddy, sharing with a coach), using encrypted messages over public relays as Playmate does ([T8](../technology/nostr.md)).

## Offline and latency

- Every tap is answered locally in under 100 ms. Drive and Claude are never waited for.
- While a model is available, the app keeps a buffer: today's plan, the next 20 steps already split, and two days of cards.
- *Smaller* reads from the buffer, so it is instant even on a slow phone.
