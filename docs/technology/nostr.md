# T8. Nostr, for when people connect

[← Technology validation](README.md)

**Verdict: Not in the MVP.** One person's devices already meet in [Drive](google-sync.md). Nostr is for messages between different people, which begins in phase 3.

## Where it would be used

| Feature | Phase | What travels |
| --- | --- | --- |
| Body doubling | 3 | "I am working", start and end of a session |
| Accountability buddy | 3 | What the user chooses to tell, such as a finished milestone |
| Coach or therapist view | 4 | Entries and insights picked one by one |

## Where it would not

- **Sync:** Drive holds history; relays may drop messages.
- **Waking the phone:** nothing listens while the app is closed, so relays cannot push reminders.
- **Live video or audio:** not what it is for.

## How

As in Playmate, whose `nostr.rs` can be reused: a key made in the app, an invite link holding the public key and a one-time token after the `#`, messages encrypted (NIP-44) and wrapped (NIP-59) over a few public relays, and the key synced through Drive but never put in a backup file. A relay sees who receives an event, when and from which address, not the sender or content.

Before health-related content goes over public relays, the protocol use needs a security review: a leaked key exposes every past message kept by a relay.
