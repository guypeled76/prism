# T4. Google Drive as the data store

[← Technology validation](README.md)

**Verdict: Go.** Playmate keeps devices alike this way today. Drive holds the app's data in the user's own account, and Prism runs no server or database.

## Where data lives

Each device has a full copy in IndexedDB and works from that. The hidden `appDataFolder` of the user's Drive is where devices meet and where the data survives a lost device. Only Prism can read the folder, and the user can delete it under Drive settings, Manage apps.

## Rules

- **Each device writes only its own files.** No two devices write one file, so Drive never has a write conflict.
- **Reading is merging.** A device reads another's file when its checksum has changed, and merges it. Merging in `crates/core` gives the same result in any order and any number of times, and is tested so.
- **Only what changed is moved.** Past months are uploaded once.
- **Newer wins, field by field,** by hybrid logical clock; a user's edit beats a model's.
- **Deletion is remembered** (a tombstone), so an older copy does not bring a record back. Each device also drops the deleted content from its own files. A device that is gone keeps its files until the user removes it under Settings → Data.

The files are listed in the [data model](../design/data-model.md#files-in-drive).

## When it syncs

On opening, on leaving and returning, when the network is back, every five minutes while in view, after finishing a step, and on *Sync now*. The extension also syncs on an alarm. Changes appear on another device when that device next syncs; nothing is pushed.

## Sign-in

One Google Cloud project with three OAuth clients, which therefore share the app folder.

| Deployment | How | Renewal |
| --- | --- | --- |
| Website | Google Identity Services | Lasts about an hour; the next press renews it |
| Extension | `chrome.identity` | Quiet |
| App | Android authorization through `Auth`; known by package and signing key | Quiet |

Client IDs are public values. No client secret exists or is committed.

| Scope | For | Note |
| --- | --- | --- |
| `drive.appdata` | All sync | Not sensitive |
| `calendar.readonly` | Calendar import on website and extension, asked only if used | Sensitive: needs Google's verification before public release. The app reads the device calendar and does not need it |

## Privacy

The design keeps client-side encryption, which Playmate does not have, because journal and state data are health-adjacent. Files are encrypted in `crates/core` before upload. A second device needs the key: from a passphrase or a recovery code, to be decided ([roadmap](../design/roadmap.md)). Signing in also remains optional, with export to a file.

## Risks

| Risk | Mitigation |
| --- | --- |
| Lost key means lost Drive copy | The device copy remains; recovery code at setup; plain export |
| Clock differences | Hybrid logical clocks |
| Two devices plan the same day | A plan is one record per date, newest wins; only the device in use plans |
| Drive rate limits | Sync on events, not on a tight timer; back off |
| Google changes its policy | Sync behind a trait; file backup always works |

## Spike

Website, extension and phone, each with offline edits to the same task, then reconnected.

Pass: all three converge; the user's edit beats the model's; a deleted journal entry stays deleted and leaves the files; a new device loads a year of data in under 10 s; Drive content is unreadable without the key.
