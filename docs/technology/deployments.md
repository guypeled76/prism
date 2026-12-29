# T2. Three deployments from one codebase

[← Technology validation](README.md)

**Verdict: Go.** Playmate ships a website, a Chrome extension and an Android app from one Leptos UI compiled to WebAssembly. Prism reuses that shape. What is new, and not proven by Playmate, is reminders: Playmate has none, and Prism depends on them.

## What each can do

| Capability | Android app | Extension | Website (PWA) |
| --- | --- | --- | --- |
| Now card, planning, study, journal | Yes | Side panel and window | Yes |
| Offline | Yes | Yes | Yes, with a service worker |
| Reminders when Prism is closed | Yes, exact | While the browser runs | **No** |
| Act from the notification | Start, Snooze, Skip | Two buttons: Start, Snooze | No |
| Capture from elsewhere | Share menu, widget later | Any page or selection, keyboard shortcut | Paste |
| Calendar | Device calendar | Google Calendar API | Google Calendar API |
| Sync in the background | No (only while open) | Not yet (only while open) | Only while open |
| On-device model | LiteRT-LM, native | WebGPU | WebGPU |
| Voice | Android speech services | Web Speech API | Web Speech API |

There is no iOS or desktop build. iPhone users get the installed website without reminders, and on a computer the extension is the desktop app.

## Website

Static files built with `trunk build --release` and published to GitHub Pages of a releases repository (`tools/publish_web.sh`), installable as a PWA. A banner says that reminders need the app or the extension. The browser is asked for persistent storage, and the user is warned if it refuses.

## Extension

Manifest V3, built by `extension/build.sh` from the same app.

- **Capture.** A context menu item or a shortcut adds a page, link or selection as a task. The page itself is not read; that comes with study material.
- **Now card** in the browser's side panel, beside the work.
- **Nudges** by `chrome.alarms` and `chrome.notifications`. As on Android, the app writes the schedule and the worker only follows it, so no WebAssembly runs in the background.
- **Sync** while a Prism view is open, with `chrome.identity`, which renews the sign-in quietly.
- **Rules of the store:** all code is in the package (`wasm-unsafe-eval` for WebAssembly, nothing loaded from elsewhere). Model weights are downloaded as data.

## App

A plain Android web view with the built app inside, not Tauri, so no NDK is needed. Built with Gradle. Each thing a page cannot do is a small class exposed to it:

| Class | Does |
| --- | --- |
| `Auth` | Google sign-in, which Google refuses inside a web view (as in Playmate) |
| `Alarms` | Exact alarms and actionable notifications (new) |
| `Calendar` | Reads the device calendar (not built yet) |
| `Model` | Runs Gemma 4 through LiteRT-LM (not built yet) |
| `Shares` | Takes in text, links and files sent from other apps |
| `Updates` | Installs a newer release (as in Playmate) |

### Reminders without native code in the loop

The web view is not running when a reminder is due, so the Rust core cannot be asked then. Instead:

1. Whenever the plan changes, `crates/core` computes the nudges of the next few days, with their wording and actions.
2. The app hands that list to `Alarms`, which replaces what it held and sets the alarms, and sets them again after a restart of the phone.
3. *Start*, *Snooze* and *Skip* are handled natively and written to a queue.
4. At the next open, the core reads the queue into the event log.

The cost: a change made on another device is unknown to the phone until Prism is opened, so it may nudge for a task already finished. See the open question in the [roadmap](../design/roadmap.md).

## Releases

One version number in the workspace `Cargo.toml` for all three, a `CHANGELOG.md`, and `android/release.sh` publishing the APK to the `prism-releases` repository, where installed apps look for updates. As in Playmate, the APK is signed with the development computer's debug key. Android installs an update only if signed with the same key, so that file is backed up. Handing the app to others, or to a store, calls for a release key first, and changing keys means reinstalling.

## Spike

A Now card in all three, built from one crate. An Android alarm set from Rust fires with the app killed and after a reboot, and *Snooze* reaches the event log. The extension notifies with no Prism tab open.

Pass: one UI source tree for the three; on a mid-range phone the reminder is within 1 minute of its time with battery saver on; tap to render under 100 ms; website first load under 3 MB compressed.
