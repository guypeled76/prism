//! The data in memory and on the device, and everything that changes it.

use std::collections::BTreeMap;
use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use prism_core::data::{Data, Kind};
use prism_core::time::Now;
use prism_core::{capture, crisis, nudge, reward, seal};
use serde::Deserialize;

use crate::{platform, sync};

const DATA: &str = "data";
const DEVICE: &str = "device";
const CODE: &str = "code";

#[derive(Clone, Copy)]
pub struct Store {
    pub data: RwSignal<Data>,
    /// The clock, moved on twice a minute
    pub now: RwSignal<u64>,
    device: StoredValue<String>,
    /// The recovery code, empty while sync is off
    pub code: RwSignal<String>,
    pub message: RwSignal<String>,
    /// Set when text calls for help rather than planning
    pub help: RwSignal<bool>,
    saving: StoredValue<u32>,
    syncing: StoredValue<bool>,
    waiting: StoredValue<bool>,
    seen: StoredValue<BTreeMap<String, String>>,
}

/// Something that arrived from a notification, another app or a page
#[derive(Deserialize)]
struct Arrival {
    kind: String,
    #[serde(default)]
    task: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    link: String,
    #[serde(default)]
    at: u64,
}

fn parse(text: &str) -> Data {
    serde_json::from_str(text).unwrap_or_default()
}

impl Store {
    /// `None` if the browser gives no storage, or holds what cannot be read:
    /// going on would overwrite it.
    pub async fn open() -> Option<Store> {
        let stored = platform::load(DATA).await?;
        let data = if stored.is_empty() { Data::default() } else { serde_json::from_str(&stored).ok()? };
        let mut device = platform::load(DEVICE).await?;
        if device.is_empty() {
            let id: String = platform::random(8).iter().map(|b| format!("{b:02x}")).collect();
            // Another tab may be doing the same: the first one is kept.
            device = platform::change(DEVICE, move |old| if old.is_empty() { id.clone() } else { old }).await?;
        }
        let code = platform::load(CODE).await?;
        platform::persist().await;
        Some(Store {
            data: RwSignal::new(data),
            now: RwSignal::new(platform::now().ms),
            device: StoredValue::new(device),
            code: RwSignal::new(code),
            message: RwSignal::new(String::new()),
            help: RwSignal::new(false),
            saving: StoredValue::new(0),
            syncing: StoredValue::new(false),
            waiting: StoredValue::new(false),
            seen: StoredValue::new(BTreeMap::new()),
        })
    }

    pub fn device(self) -> String {
        self.device.get_value()
    }

    /// The moment as of now, not as of the last tick
    pub fn clock(self) -> Now {
        platform::now()
    }

    /// The same for views, which are drawn again when the clock moves on
    pub fn time(self) -> Now {
        self.now.track();
        platform::now()
    }

    /// Changes the data, keeps it, and tells everything that depends on it.
    pub fn edit(self, change: impl FnOnce(&mut Data, Now, &str)) {
        let device = self.device();
        self.data.update(|data| change(data, self.clock(), &device));
        self.now.set(self.clock().ms);
        spawn_local(async move {
            self.keep().await;
            self.sync_soon();
        });
    }

    /// Merges what is in memory into what is stored, which another tab may have
    /// changed, and takes the result.
    async fn keep(self) {
        let ours = self.data.get_untracked();
        self.saving.update_value(|n| *n += 1);
        let kept = platform::change(DATA, move |old| {
            let mut data = parse(&old);
            data.merge(&ours);
            serde_json::to_string(&data).unwrap_or(old)
        })
        .await;
        self.saving.update_value(|n| *n -= 1);
        match kept {
            Some(text) => {
                if self.saving.get_value() == 0 {
                    self.show(parse(&text));
                }
                platform::changed();
                self.plan_nudges();
            }
            None => self.message.set("Could not save on this device.".into()),
        }
    }

    fn show(self, data: Data) {
        if self.data.with_untracked(|old| *old != data) {
            self.data.set(data);
        }
    }

    pub fn plan_nudges(self) {
        let schedule = self.data.with_untracked(|data| nudge::schedule(data, self.clock()));
        platform::schedule(&serde_json::to_string(&schedule).unwrap_or_default());
    }

    /// Reads what is stored again and takes in what arrived.
    pub async fn wake(self) {
        self.now.set(self.clock().ms);
        if let Some(stored) = platform::load(DATA).await {
            if self.saving.get_value() == 0 {
                self.show(parse(&stored));
            }
        }
        self.code.set(platform::load(CODE).await.unwrap_or_default());
        let arrivals: Vec<Arrival> =
            platform::take().await.iter().filter_map(|text| serde_json::from_str(text).ok()).collect();
        if arrivals.is_empty() {
            self.plan_nudges();
            return;
        }
        for arrival in arrivals {
            match arrival.kind.as_str() {
                "text" => {
                    self.capture(&arrival.text);
                }
                // A page or selection is one thing, however many lines it has.
                "page" => {
                    let title: String = arrival.text.split_whitespace().collect::<Vec<_>>().join(" ");
                    let title: String = title.chars().take(200).collect();
                    if crisis::found(&title) {
                        self.help.set(true);
                    } else if !title.is_empty() {
                        self.edit(|data, now, device| {
                            data.add_task(now, device, &title, None, &arrival.link);
                        });
                    }
                }
                kind => {
                    let (kind, xp) = match kind {
                        "start" => (Kind::Started, reward::START_XP),
                        "snooze" => (Kind::Snoozed, 0),
                        "skip" => (Kind::Skipped, 0),
                        _ => continue,
                    };
                    self.edit(|data, now, device| {
                        let then = Now { ms: if arrival.at > 0 { arrival.at } else { now.ms }, ..now };
                        data.log(then, device, kind, &arrival.task, xp);
                    });
                }
            }
        }
    }

    /// Files what was typed, and gives the ids of the new tasks.
    pub fn capture(self, text: &str) -> Vec<String> {
        if crisis::found(text) {
            self.help.set(true);
            return Vec::new();
        }
        let fragments = capture::parse(text, self.clock().day());
        // The first thing to be reminded of is the moment to ask.
        if !fragments.is_empty() && self.data.with_untracked(|d| d.settings.v.nudges) {
            platform::ask_to_notify();
        }
        let mut ids = Vec::new();
        if !fragments.is_empty() {
            self.edit(|data, now, device| {
                for fragment in fragments {
                    ids.push(data.add_task(now, device, &fragment.title, fragment.due, ""));
                }
            });
        }
        ids
    }

    /// A new recovery code, for the first device
    pub fn new_code(self) -> String {
        let random = platform::random(16);
        seal::code(random.try_into().unwrap_or_default())
    }

    /// Turns sync on with a code. Call it from the press itself.
    pub fn connect(self, code: String) {
        if seal::key(&code).is_none() {
            self.message.set("That is not a recovery code: it has 32 letters and digits.".into());
            return;
        }
        let signing_in = sync::sign_in(true);
        spawn_local(async move {
            match signing_in.await {
                Ok(token) => {
                    platform::save(CODE, &code).await;
                    self.code.set(code);
                    self.seen.set_value(BTreeMap::new());
                    self.exchange(token).await;
                }
                Err(error) => self.message.set(format!("Couldn't sign in: {error}.")),
            }
        });
    }

    /// Syncs if it is on. `ask` lets Google ask the user to sign in again, which
    /// it may only after a press.
    pub fn sync(self, ask: bool) {
        if self.code.get_untracked().is_empty() || !sync::can_sign_in() {
            return;
        }
        let signing_in = sync::sign_in(ask);
        spawn_local(async move {
            match signing_in.await {
                Ok(token) => self.exchange(token).await,
                Err(error) => self.message.set(format!("Not synced: {error}.")),
            }
        });
    }

    /// Waits a little, so that a run of changes is sent once.
    fn sync_soon(self) {
        if !self.waiting.get_value() {
            self.waiting.set_value(true);
            set_timeout(
                move || {
                    self.waiting.set_value(false);
                    self.sync(false);
                },
                Duration::from_secs(5),
            );
        }
    }

    async fn exchange(self, token: String) {
        if self.syncing.get_value() {
            return self.sync_soon();
        }
        let Some(key) = seal::key(&self.code.get_untracked()) else { return };
        self.syncing.set_value(true);
        self.message.set("Syncing…".into());
        let done = async {
            let device = self.device();
            let mut seen = self.seen.get_value();
            let incoming = sync::download(&token, &key, &device, &mut seen).await?;
            self.data.update(|data| data.merge(&incoming));
            self.keep().await;
            self.seen.set_value(seen);
            sync::upload(&token, &key, &device, &self.data.get_untracked()).await
        }
        .await;
        self.syncing.set_value(false);
        let message = match done {
            Ok(()) => {
                let minute = self.clock().minute();
                format!("Synced at {:02}:{:02}.", minute / 60, minute % 60)
            }
            Err(error) => {
                // A code that opens nothing is not kept.
                if error == sync::WRONG_CODE {
                    platform::save(CODE, "").await;
                    self.code.set(String::new());
                }
                format!("Couldn't sync: {error}.")
            }
        };
        self.message.set(message);
    }

    pub fn disconnect(self) {
        let signing_in = sync::sign_in(false);
        spawn_local(async move {
            if let Ok(token) = signing_in.await {
                sync::sign_out(&token);
            }
            platform::save(CODE, "").await;
            self.code.set(String::new());
            self.message.set("Sync is off. The data stays here and in your Drive.".into());
        });
    }

    pub fn export(self) {
        let text = serde_json::to_string(&self.data.get_untracked()).unwrap_or_default();
        platform::download("prism-backup.json", &text);
    }

    pub fn import(self, text: &str) {
        let mut merged = self.data.get_untracked();
        if merged.take_in(text) {
            self.edit(|data, _, _| *data = merged);
            self.message.set("Backup added.".into());
        } else {
            self.message.set("That is not a Prism backup.".into());
        }
    }

    /// Deletes everything here, and in Drive if sync is on.
    pub fn erase(self) {
        let on = !self.code.get_untracked().is_empty();
        let signing_in = on.then(|| sync::sign_in(true));
        spawn_local(async move {
            if let Some(signing_in) = signing_in {
                let erased = async { sync::erase(&signing_in.await?).await }.await;
                if let Err(error) = erased {
                    self.message.set(format!("Nothing was deleted: {error}."));
                    return;
                }
            }
            platform::save(DATA, "").await;
            platform::save(CODE, "").await;
            platform::save("written", "").await;
            self.code.set(String::new());
            self.data.set(Data::default());
            self.seen.set_value(BTreeMap::new());
            platform::changed();
            self.plan_nudges();
            self.message.set("Everything here is deleted. Other devices keep their copies.".into());
        });
    }
}
