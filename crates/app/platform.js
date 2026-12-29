// What differs between the three deployments, and the browser's storage. The
// Android app offers `PrismAlarms` and `PrismShare`; the extension has `chrome`.

const android = () => window.PrismAlarms;
const extension = () => !!globalThis.chrome?.runtime?.id;

export function kind() {
  if (android()) return "android";
  return extension() ? "extension" : "web";
}

function open() {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open("prism", 1);
    request.onupgradeneeded = () => request.result.createObjectStore("kv");
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

async function run(mode, work) {
  const db = await open();
  return new Promise((resolve, reject) => {
    const transaction = db.transaction("kv", mode);
    const result = work(transaction.objectStore("kv"));
    transaction.oncomplete = () => { db.close(); resolve(result()); };
    transaction.onerror = transaction.onabort = () => { db.close(); reject(transaction.error); };
  });
}

export function load(key) {
  return run("readonly", (store) => {
    const request = store.get(key);
    return () => request.result ?? "";
  });
}

export function save(key, value) {
  return run("readwrite", (store) => {
    store.put(value, key);
    return () => value;
  });
}

// Reads and writes in one transaction, so that two tabs cannot lose each
// other's changes. `change` gets the old text and gives the new one.
export function change(key, change) {
  return run("readwrite", (store) => {
    let value = "";
    const request = store.get(key);
    request.onsuccess = () => {
      value = change(request.result ?? "");
      store.put(value, key);
    };
    return () => value;
  });
}

export async function persist() {
  if (navigator.storage?.persist) await navigator.storage.persist();
}

// What arrived while the app was not looking: captures from other apps and
// pages, and what was pressed on notifications. Each is JSON.
export async function take() {
  if (android()) {
    const found = [];
    for (const bridge of [window.PrismAlarms, window.PrismShare]) {
      for (let next = bridge?.take(); next; next = bridge.take()) found.push(next);
    }
    return found;
  }
  if (extension()) {
    // The background worker adds to the queue, so it empties it too.
    return (await chrome.runtime.sendMessage("take")) || [];
  }
  return [];
}

export function schedule(json) {
  if (android()) android().set(json);
  else if (extension()) chrome.storage.local.set({ schedule: json });
}

export function ask_to_notify() {
  if (android()) android().ask();
}

const channel = new BroadcastChannel("prism");

export function changed() {
  channel.postMessage("changed");
}

// Calls back when something may have changed: another tab saved, the app came
// into view, the network returned, or something is waiting to be taken.
export function watch(wake) {
  channel.onmessage = () => wake();
  document.addEventListener("visibilitychange", () => wake());
  addEventListener("online", () => wake());
  addEventListener("prismwake", () => wake());
  globalThis.chrome?.storage?.onChanged.addListener((changes) => {
    if (changes.queue?.newValue?.length) wake();
  });
  if (kind() === "web" && "serviceWorker" in navigator) navigator.serviceWorker.register("sw.js");
}

export function random(length) {
  return crypto.getRandomValues(new Uint8Array(length));
}

export function download(name, text) {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob([text], { type: "application/json" }));
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 10000);
}

export function can_download() {
  return !android();
}

// Resolves with "newer <version>", "current", "busy" or "unknown". Only the
// Android app can update itself.
export function check_updates() {
  return new Promise((resolve) => {
    window.prismChecked = resolve;
    window.PrismUpdates.checkNow();
  });
}
