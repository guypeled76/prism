# Prism

An executive-function companion for AuDHD and ADHD adults: one next step, as
small as needed, without shame. See [docs/design.md](docs/design.md).

One Rust codebase, shipped as a website, a Chrome extension and an Android app.
Data stays on your devices, and goes encrypted to your own Google Drive if you
turn sync on. There is no Prism server.

## What works now

- Capture: type anything; days and times are picked out
- The Now card: Start, Smaller, Not now, Done, with XP and momentum
- Energy check-in, and the list of everything
- Reminders in the extension and the Android app
- Sync between devices, and backup files

Not built yet: study mode, the journal, calendar import, voice, and any language
model. Until then you write the smaller steps yourself.

## Run

Needs Rust with the `wasm32-unknown-unknown` target, and [trunk](https://trunkrs.dev).

```sh
cd crates/app && trunk serve --open   # http://localhost:8770
cargo test                            # from the repo root
```

## Extension

```sh
sh extension/build.sh
```

Open `chrome://extensions`, turn on Developer mode, choose "Load unpacked" and
pick `target/extension`. The toolbar button opens the side panel. Right-click a
page, link or selection for "Add to Prism", or press Alt+Shift+P.

## Android

Needs the Android SDK (platform 36) and Java 17 or later.

```sh
sh android/build.sh install   # onto a phone with USB debugging on
```

### Releases

The installed app looks at the latest release of
[prism-releases](https://github.com/guypeled76/prism-releases) when opened, and
offers to install it if it is newer. Settings, Updates checks on request. To
publish one, raise the version in `Cargo.toml`, give the unreleased changes in
[CHANGELOG.md](CHANGELOG.md) that number, and run `sh android/release.sh`.
The repository has to exist and be public.

Android only installs an update signed with the same key, which is this
computer's debug key: keep a copy of `~/.android/debug.keystore`.

## Website

`sh tools/publish_web.sh` publishes it to GitHub Pages of a releases repository.

## Sync

Needs Google OAuth client IDs: [docs/SYNC-SETUP.md](docs/SYNC-SETUP.md).

## Layout

| Part | Contents |
|---|---|
| `crates/core` | Everything Prism decides, with no platform code |
| `crates/app` | Leptos UI, storage and Drive, compiled to WebAssembly |
| `extension` | Manifest and background worker |
| `android` | Web view with the app inside, reminders, sharing, sign-in |
