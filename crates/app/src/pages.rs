use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use prism_core::data::{Due, Kind, Reg, Settings};
use prism_core::plan::{self, Card};
use prism_core::reward;
use prism_core::time::{weekday, Now, MINUTE};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

use crate::store::Store;
use crate::{platform, sync};

/// How long a started step shows as running
const SESSION: u64 = 10 * MINUTE;

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Now,
    List,
    Settings,
}

pub fn app(store: Store) -> impl IntoView {
    let page = RwSignal::new(Page::Now);
    let tab = move |to: Page, name: &'static str| {
        view! {
            <button class:on=move || page.get() == to on:click=move |_| page.set(to)>{name}</button>
        }
    };
    view! {
        <nav>{tab(Page::Now, "Now")} {tab(Page::List, "Everything")} {tab(Page::Settings, "Settings")}</nav>
        <main>
            <Show when=move || store.help.get()>{move || help(store)}</Show>
            {move || match page.get() {
                Page::Now => now_page(store).into_any(),
                Page::List => list_page(store).into_any(),
                Page::Settings => settings_page(store).into_any(),
            }}
        </main>
    }
}

fn help(store: Store) -> impl IntoView {
    view! {
        <section class="card help">
            <h2>"You matter more than any task"</h2>
            <p>"If you are in danger now, call your local emergency number."</p>
            <p>
                "To talk with someone, find a free helpline near you at "
                <a href="https://findahelpline.com" target="_blank" rel="noopener">"findahelpline.com"</a>
                "."
            </p>
            <button on:click=move |_| store.help.set(false)>"Close"</button>
        </section>
    }
}

fn due_text(due: Due, today: i64) -> String {
    const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
    // Nothing is ever "overdue": what has passed is simply for today.
    let day = match due.day - today {
        ..=0 => "today".to_string(),
        1 => "tomorrow".to_string(),
        2..=6 => DAYS[usize::from(weekday(due.day))].to_string(),
        n => format!("in {n} days"),
    };
    match due.minute {
        Some(minute) => format!("{day} at {:02}:{:02}", minute / 60, minute % 60),
        None => day,
    }
}

/// When the step of `task` was started, if it is still running
fn running(store: Store, task: &str, now: Now) -> Option<u64> {
    store.data.with(|data| {
        let of = |kind: Kind| {
            data.events.values().filter(|e| e.task == task && e.kind == kind).map(|e| e.at).max()
        };
        let started = of(Kind::Started)?;
        let later = |at: Option<u64>| at.is_some_and(|at| at >= started);
        let over = later(of(Kind::Done)) || later(of(Kind::Skipped)) || later(of(Kind::Snoozed));
        (!over && now.ms.saturating_sub(started) < 3 * SESSION).then_some(started)
    })
}

fn now_page(store: Store) -> impl IntoView {
    let show_set_aside = RwSignal::new(false);
    let gained = RwSignal::new(0);
    let card = Memo::new(move |_| {
        let now = store.time();
        store.data.with(|data| plan::card(data, now, show_set_aside.get()))
    });
    let started = Memo::new(move |_| {
        let card = card.get()?;
        running(store, &card.task, store.time())
    });
    let any_open = Memo::new(move |_| store.data.with(|d| d.tasks.values().any(|t| t.open())));
    let ask_energy = Memo::new(move |_| {
        let now = store.time();
        any_open.get() && store.data.with(|d| plan::energy(d, now).is_none())
    });
    let momentum = move || {
        let now = store.time();
        store.data.with(|d| (reward::momentum(d, now), reward::total(d)))
    };
    view! {
        <Show when=move || ask_energy.get()>
            <div class="energy">
                <span>"How is your energy?"</span>
                {[(1, "Low"), (2, "Okay"), (3, "Good")]
                    .map(|(level, name)| {
                        view! {
                            <button on:click=move |_| {
                                store.edit(|d, now, device| d.log(now, device, Kind::Energy(level), "", 0))
                            }>{name}</button>
                        }
                    })}
            </div>
        </Show>
        {move || (gained.get() > 0).then(|| view! { <div class="burst">"+" {gained.get()} " XP"</div> })}
        {move || match card.get() {
            Some(card) => step_card(store, card, started.get(), gained).into_any(),
            None if store.data.with(|d| plan::card(d, store.clock(), true).is_some()) => {
                view! {
                    <section class="card">
                        <p class="step">"That is all set aside for now."</p>
                        <button on:click=move |_| show_set_aside.set(true)>"Show one anyway"</button>
                    </section>
                }
                    .into_any()
            }
            None => {
                view! {
                    <section class="card">
                        <p class="step">"Nothing waiting. What is on your mind?"</p>
                    </section>
                }
                    .into_any()
            }
        }}
        {capture_box(store)}
        <div class="momentum" title="Momentum drains slowly and never resets">
            <div class="bar"><div style:width=move || format!("{}%", momentum().0)></div></div>
            <span>"Momentum · " {move || momentum().1} " XP"</span>
        </div>
        <Show when=|| platform::kind() == "web">
            <p class="note">"Reminders need the Android app or the browser extension."</p>
        </Show>
    }
}

fn step_card(store: Store, card: Card, started: Option<u64>, gained: RwSignal<u32>) -> impl IntoView {
    let splitting = RwSignal::new(false);
    let smaller = RwSignal::new(String::new());
    // `autofocus` does nothing for a box added to a page already shown.
    let box_ref = NodeRef::<leptos::html::Input>::new();
    Effect::new(move |_| {
        if let Some(input) = box_ref.get() {
            let _ = input.focus();
        }
    });
    let stored = StoredValue::new(card.clone());
    let about = (card.text != card.title).then(|| card.title.clone());
    let link = (card.link.starts_with("https://") || card.link.starts_with("http://")).then(|| card.link.clone());
    let log = move |kind: Kind, xp: u32| {
        let task = stored.with_value(|c| c.task.clone());
        store.edit(move |d, now, device| d.log(now, device, kind, &task, xp));
    };
    let split = move |event: SubmitEvent| {
        event.prevent_default();
        let text = smaller.get_untracked().trim().to_string();
        if !text.is_empty() {
            store.edit(|d, now, device| plan::smaller(d, now, device, &stored.get_value(), &text));
        }
    };
    let finish = move |_| {
        let mut xp = 0;
        store.edit(|d, now, device| xp = plan::finish(d, now, device, &stored.get_value()));
        gained.set(xp);
        set_timeout(move || gained.set(0), std::time::Duration::from_millis(1500));
    };
    // The bar shrinks by itself, from where the time already stands.
    let timer = started.map(|at| {
        let passed = store.clock().ms.saturating_sub(at) / 1000;
        let style = format!("animation-duration:{}s;animation-delay:-{passed}s", SESSION / 1000);
        view! { <div class="timer"><div style=style></div></div> }
    });
    view! {
        <section class="card">
            {about.map(|title| view! { <p class="about">{title}</p> })}
            <p class="step">{card.text}</p>
            {link.map(|link| view! { <a href=link target="_blank" rel="noopener">"Open the page"</a> })}
            {timer}
            <div class="actions">
                {if started.is_some() {
                    view! { <button class="primary" on:click=finish>"Done"</button> }.into_any()
                } else {
                    view! {
                        <button class="primary" on:click=move |_| log(Kind::Started, reward::START_XP)>"Start"</button>
                        <button on:click=finish>"Already done"</button>
                    }
                        .into_any()
                }}
                <button on:click=move |_| splitting.update(|s| *s = !*s)>"Smaller"</button>
                <button on:click=move |_| log(Kind::Skipped, 0)>"Not now"</button>
            </div>
            <Show when=move || splitting.get()>
                <form on:submit=split>
                    <input
                        node_ref=box_ref
                        placeholder="What is the very first bit of it?"
                        prop:value=move || smaller.get()
                        on:input=move |e| smaller.set(event_target_value(&e))
                    />
                    <button>"Use this"</button>
                </form>
            </Show>
        </section>
    }
}

fn capture_box(store: Store) -> impl IntoView {
    let text = RwSignal::new(String::new());
    let filed = RwSignal::new(Vec::<String>::new());
    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let typed = text.get_untracked();
        filed.set(store.capture(&typed));
        text.set(String::new());
    };
    let chips = move || {
        let today = store.time().day();
        store.data.with(|d| {
            filed
                .get()
                .into_iter()
                .filter_map(|id| {
                    let task = d.tasks.get(&id).filter(|t| !t.deleted)?;
                    let due = task.due.v.map(|due| due_text(due, today));
                    Some(view! {
                        <span class="chip">
                            {task.title.v.clone()} {due.map(|due| format!(" · {due}"))}
                            <button title="Remove" on:click=move |_| store.edit(|d, _, _| d.delete(&id))>"×"</button>
                        </span>
                    })
                })
                .collect_view()
        })
    };
    view! {
        <form class="capture" on:submit=submit>
            <input
                placeholder="Dump anything: dentist thursday 3pm"
                prop:value=move || text.get()
                on:input=move |e| text.set(event_target_value(&e))
            />
            <button>"Add"</button>
        </form>
        <div class="chips">{chips}</div>
    }
}

fn list_page(store: Store) -> impl IntoView {
    let tasks = Memo::new(move |_| {
        let now = store.time();
        store.data.with(|d| {
            let open = plan::ranked(d, now).into_iter().map(|(id, t)| (id.clone(), t.clone()));
            open.collect::<Vec<_>>()
        })
    });
    let done = move || store.data.with(|d| d.tasks.values().filter(|t| !t.deleted && !t.open()).count());
    view! {
        {capture_box(store)}
        {move || {
            let today = store.time().day();
            tasks
                .get()
                .into_iter()
                .map(|(id, task)| {
                    let id = StoredValue::new(id);
                    let steps = task
                        .steps()
                        .into_iter()
                        .map(|(_, step)| {
                            view! { <li class:done=step.done.v.is_some()>{step.text.v.clone()}</li> }
                        })
                        .collect_view();
                    let energy = task.energy.v;
                    let draft = RwSignal::new(String::new());
                    let add = move |event: SubmitEvent| {
                        event.prevent_default();
                        let text = draft.get_untracked().trim().to_string();
                        if !text.is_empty() {
                            store.edit(|d, now, device| {
                                d.add_step(now, device, &id.get_value(), &text, None)
                            });
                        }
                    };
                    let next_energy = move |_| {
                        store.edit(|d, now, device| {
                            let at = d.stamp(now, device);
                            if let Some(task) = d.tasks.get_mut(&id.get_value()) {
                                task.energy = Reg { v: energy % 3 + 1, at };
                            }
                        })
                    };
                    let finish = move |_| {
                        store.edit(|d, now, device| {
                            let at = d.stamp(now, device);
                            let low = plan::energy(d, now);
                            let task_id = id.get_value();
                            if let Some(task) = d.tasks.get_mut(&task_id) {
                                task.done = Reg { v: Some(now.ms), at };
                                let xp = reward::done_xp(task.energy.v, low);
                                d.log(now, device, Kind::Done, &task_id, xp);
                            }
                        })
                    };
                    view! {
                        <section class="task">
                            <h3>{task.title.v.clone()}</h3>
                            <p class="about">
                                {task.due.v.map(|due| due_text(due, today))}
                                <button class="dots" title="Energy it takes" on:click=next_energy>
                                    {"●".repeat(usize::from(energy))}
                                </button>
                            </p>
                            <ul>{steps}</ul>
                            <form on:submit=add>
                                <input
                                    placeholder="Add a step"
                                    prop:value=move || draft.get()
                                    on:input=move |e| draft.set(event_target_value(&e))
                                />
                            </form>
                            <div class="actions">
                                <button on:click=finish>"Done"</button>
                                <button on:click=move |_| store.edit(|d, _, _| d.delete(&id.get_value()))>
                                    "Remove"
                                </button>
                            </div>
                        </section>
                    }
                })
                .collect_view()
        }}
        <p class="note">{done} " finished so far."</p>
    }
}

fn settings_page(store: Store) -> impl IntoView {
    let settings = Memo::new(move |_| store.data.with(|d| d.settings.v));
    let change = move |with: fn(&mut Settings, u16), value: u16| {
        store.edit(|d, now, device| {
            let mut new = d.settings.v;
            with(&mut new, value);
            d.settings = Reg { v: new, at: d.stamp(now, device) };
        });
    };
    let number = move |label: &'static str,
                       max: u16,
                       get: fn(Settings) -> u16,
                       set: fn(&mut Settings, u16)| {
        view! {
            <label>
                {label}
                <input
                    type="number"
                    min="0"
                    max=max
                    prop:value=move || get(settings.get()).to_string()
                    on:change=move |e| {
                        if let Ok(value) = event_target_value(&e).parse::<u16>() {
                            change(set, value.min(max));
                        }
                    }
                />
            </label>
        }
    };
    let reminders = (platform::kind() != "web").then(|| {
        view! {
            <section class="task">
                <h3>"Reminders"</h3>
                <label>
                    "Send reminders"
                    <input
                        type="checkbox"
                        prop:checked=move || settings.get().nudges
                        on:change=move |e| {
                            let on = event_target_checked(&e);
                            if on {
                                platform::ask_to_notify();
                            }
                            change(|s, v| s.nudges = v == 1, u16::from(on));
                        }
                    />
                </label>
                {number("Most in a day", 20, |s| u16::from(s.cap), |s, v| s.cap = v as u8)}
                {number("Quiet from (hour)", 23, |s| s.quiet_from / 60, |s, v| s.quiet_from = v * 60)}
                {number("Quiet until (hour)", 23, |s| s.quiet_to / 60, |s, v| s.quiet_to = v * 60)}
                {(platform::kind() == "android")
                    .then(|| view! { <button on:click=|_| platform::ask_to_notify()>"Allow notifications"</button> })}
            </section>
        }
    });
    view! {
        {reminders}
        {sync_settings(store)}
        {data_settings(store)}
        {(platform::kind() == "android").then(updates)}
        <p class="note">{move || store.message.get()}</p>
        <p class="note">"Prism " {env!("CARGO_PKG_VERSION")} ". A support tool, not a medical device."</p>
    }
}

/// The app looks on its own when opened; this looks now.
fn updates() -> impl IntoView {
    let status = RwSignal::new(String::new());
    let ask = move |_| {
        status.set("Checking…".into());
        spawn_local(async move {
            let found = platform::check_updates().await;
            status.set(match found.strip_prefix("newer ") {
                Some(version) => format!("Prism {version} is available."),
                None => match found.as_str() {
                    "current" => "Prism is up to date.".into(),
                    "busy" => "Already busy with an update.".into(),
                    _ => "Couldn't check. Try again when you are online.".into(),
                },
            });
        });
    };
    view! {
        <section class="task">
            <h3>"Updates"</h3>
            <button on:click=ask>"Check for updates"</button>
            <p class="about" role="status">{move || status.get()}</p>
        </section>
    }
}

fn sync_settings(store: Store) -> impl IntoView {
    let typed = RwSignal::new(String::new());
    let shown = RwSignal::new(false);
    let inside = move || {
        if !sync::can_sign_in() {
            return view! {
                <p>"Signing in is not set up in this build. See docs/SYNC-SETUP.md."</p>
            }
                .into_any();
        }
        let code = store.code.get();
        if code.is_empty() {
            view! {
                <p>"Your data is encrypted and kept in your own Google Drive."</p>
                <button on:click=move |_| {
                    shown.set(true);
                    store.connect(store.new_code());
                }>"This is my first device"</button>
                <form on:submit=move |e: SubmitEvent| {
                    e.prevent_default();
                    store.connect(typed.get_untracked().trim().to_string());
                }>
                    <input
                        placeholder="Recovery code from my other device"
                        prop:value=move || typed.get()
                        on:input=move |e| typed.set(event_target_value(&e))
                    />
                    <button>"Connect"</button>
                </form>
            }
                .into_any()
        } else {
            view! {
                <p>"Sync is on. Another device needs your recovery code. Keep it somewhere safe."</p>
                <button on:click=move |_| shown.update(|s| *s = !*s)>"Show or hide the code"</button>
                {move || shown.get().then(|| view! { <p class="code">{code.clone()}</p> })}
                <div class="actions">
                    <button on:click=move |_| store.sync(true)>"Sync now"</button>
                    <button on:click=move |_| store.disconnect()>"Turn sync off"</button>
                </div>
            }
                .into_any()
        }
    };
    view! { <section class="task"><h3>"Sync"</h3>{inside}</section> }
}

fn data_settings(store: Store) -> impl IntoView {
    let sure = RwSignal::new(false);
    let import = move |event: leptos::ev::Event| {
        let input = event_target::<web_sys::HtmlInputElement>(&event);
        let Some(file) = input.files().and_then(|files| files.get(0)) else { return };
        input.set_value("");
        let blob: &web_sys::Blob = file.unchecked_ref();
        let text = blob.text();
        spawn_local(async move {
            if let Some(text) = JsFuture::from(text).await.ok().and_then(|t| t.as_string()) {
                store.import(&text);
            }
        });
    };
    view! {
        <section class="task">
            <h3>"Your data"</h3>
            {platform::can_download()
                .then(|| view! { <button on:click=move |_| store.export()>"Export a backup"</button> })}
            <label>"Add a backup" <input type="file" accept=".json" on:change=import /></label>
            <p class="about">"A backup file is not encrypted."</p>
            <button on:click=move |_| sure.set(true)>"Delete everything"</button>
            <Show when=move || sure.get()>
                <p>"This cannot be undone. It deletes the data on this device, and in your Drive if sync is on."</p>
                <div class="actions">
                    <button
                        class="primary"
                        on:click=move |_| {
                            sure.set(false);
                            store.erase();
                        }
                    >"Yes, delete"</button>
                    <button on:click=move |_| sure.set(false)>"Keep it"</button>
                </div>
            </Show>
        </section>
    }
}
