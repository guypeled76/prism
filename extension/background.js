// Captures from pages and fires reminders. It decides nothing: the app writes
// the schedule, and reads from the queue what happened here.

const SNOOZE_MINUTES = 15;

// One change of storage at a time, so that nothing is lost between two.
let turn = Promise.resolve();
const queued = (work) => (turn = turn.then(work, work));

const push = (item) =>
  queued(async () => {
    const { queue = [] } = await chrome.storage.local.get("queue");
    queue.push(JSON.stringify({ at: Date.now(), ...item }));
    await chrome.storage.local.set({ queue });
  });

const take = () =>
  queued(async () => {
    const { queue = [] } = await chrome.storage.local.get("queue");
    await chrome.storage.local.remove("queue");
    return queue;
  });

async function schedule() {
  const { schedule } = await chrome.storage.local.get("schedule");
  return schedule ? JSON.parse(schedule) : { nudges: [], open: [] };
}

async function plan() {
  for (const alarm of await chrome.alarms.getAll()) {
    if (alarm.name.startsWith("nudge:")) await chrome.alarms.clear(alarm.name);
  }
  for (const nudge of (await schedule()).nudges) {
    if (nudge.at > Date.now()) await chrome.alarms.create(`nudge:${nudge.id}`, { when: nudge.at });
  }
}

function show(nudge) {
  // What a button needs is in the id, so that nothing has to be kept.
  chrome.notifications.create(JSON.stringify(nudge), {
    type: "basic",
    iconUrl: "icon.png",
    title: nudge.title,
    message: nudge.body,
    buttons: [{ title: "Start" }, { title: "Snooze 15 min" }],
  });
}

const openApp = () =>
  chrome.windows.create({ url: chrome.runtime.getURL("index.html"), type: "popup", width: 440, height: 760 });

chrome.alarms.onAlarm.addListener(async ({ name }) => {
  const found = await schedule();
  if (name.startsWith("nudge:")) {
    const nudge = found.nudges.find((n) => `nudge:${n.id}` === name);
    if (nudge) show(nudge);
  } else if (name.startsWith("snooze:")) {
    const nudge = JSON.parse(name.slice("snooze:".length));
    // Not for what has been finished meanwhile
    if (found.open.includes(nudge.task)) show(nudge);
  }
});

chrome.notifications.onButtonClicked.addListener(async (id, button) => {
  const nudge = JSON.parse(id);
  chrome.notifications.clear(id);
  if (button === 0) {
    await push({ kind: "start", task: nudge.task });
    await openApp();
  } else {
    chrome.alarms.create(`snooze:${id}`, { delayInMinutes: SNOOZE_MINUTES });
    await push({ kind: "snooze", task: nudge.task });
  }
});

chrome.notifications.onClicked.addListener((id) => {
  chrome.notifications.clear(id);
  openApp();
});

chrome.storage.local.onChanged.addListener((changes) => {
  if (changes.schedule) queued(plan);
});

chrome.runtime.onMessage.addListener((message, sender, answer) => {
  if (message !== "take" || sender.id !== chrome.runtime.id) return;
  take().then(answer);
  return true;
});

chrome.runtime.onInstalled.addListener(() => {
  chrome.sidePanel.setPanelBehavior({ openPanelOnActionClick: true });
  chrome.contextMenus.create({ id: "add", title: "Add to Prism", contexts: ["page", "selection", "link"] });
});

async function capture(tab, text, link) {
  await push({ kind: "page", text: text || tab?.title || link, link: link || "" });
  if (tab?.id) {
    await chrome.action.setBadgeText({ tabId: tab.id, text: "✓" }).catch(() => {});
  }
}

chrome.contextMenus.onClicked.addListener((info, tab) => {
  capture(tab, info.selectionText, info.linkUrl || info.pageUrl);
});

chrome.commands.onCommand.addListener((command, tab) => {
  if (command === "add-page") capture(tab, tab?.title, tab?.url);
});
