// Google sign-in in each deployment, and the hidden app folder of the Drive.

const SCOPE = "https://www.googleapis.com/auth/drive.appdata";
const DRIVE = "https://www.googleapis.com/drive/v3/files";
const UPLOAD = "https://www.googleapis.com/upload/drive/v3/files";
const TOKEN_KEY = "prism-token";

const android = () => window.PrismAuth;
const extension = () => !!globalThis.chrome?.runtime?.id;
const oauth = () => globalThis.chrome?.identity && chrome.runtime.getManifest().oauth2;

export function available(webClient) {
  if (android()) return true;
  if (extension()) return !!oauth();
  return !!webClient;
}

// Loaded before the button is pressed: a popup must open on the press itself.
export function prepare(webClient) {
  if (android() || extension() || !webClient || document.getElementById("gsi")) return;
  const script = document.createElement("script");
  script.id = "gsi";
  script.src = "https://accounts.google.com/gsi/client";
  document.head.append(script);
}

// Empty if there is none without asking the user and `ask` is false
export function token(webClient, ask) {
  if (android()) {
    return new Promise((resolve, reject) => {
      window.prismToken = (value, error) => (error ? reject(new Error(error)) : resolve(value));
      android().token(ask);
    });
  }
  if (extension()) {
    return new Promise((resolve, reject) => {
      chrome.identity.getAuthToken({ interactive: ask }, (value) => {
        const error = chrome.runtime.lastError;
        if (value) resolve(value);
        else if (ask) reject(new Error(error?.message || "not signed in"));
        else resolve("");
      });
    });
  }
  const held = JSON.parse(localStorage.getItem(TOKEN_KEY) || "null");
  if (held && held.until > Date.now()) return Promise.resolve(held.value);
  if (!ask) return Promise.resolve("");
  return new Promise((resolve, reject) => {
    if (!window.google?.accounts) return reject(new Error("Google's sign-in has not loaded"));
    google.accounts.oauth2.initTokenClient({
      client_id: webClient,
      scope: SCOPE,
      callback: (answer) => {
        if (answer.error) return reject(new Error(answer.error));
        const until = Date.now() + (answer.expires_in - 60) * 1000;
        localStorage.setItem(TOKEN_KEY, JSON.stringify({ value: answer.access_token, until }));
        resolve(answer.access_token);
      },
      error_callback: (error) => reject(new Error(error.type)),
    }).requestAccessToken();
  });
}

export function forget(value) {
  localStorage.removeItem(TOKEN_KEY);
  if (android() && value) android().forget(value);
  if (extension() && value) chrome.identity?.removeCachedAuthToken({ token: value }, () => {});
}

async function call(value, url, options = {}) {
  const response = await fetch(url, {
    ...options,
    headers: { Authorization: `Bearer ${value}`, ...options.headers },
  });
  if (response.status === 401) forget(value);
  if (!response.ok) throw new Error(`Drive answered ${response.status}`);
  return response;
}

// Name, id and checksum of every file in the folder
export async function list(value) {
  const found = [];
  let page = "";
  do {
    const query = new URLSearchParams({
      spaces: "appDataFolder", pageSize: "1000",
      fields: "nextPageToken,files(id,name,md5Checksum)", ...(page && { pageToken: page }),
    });
    const answer = await (await call(value, `${DRIVE}?${query}`)).json();
    for (const file of answer.files) found.push(file.name, file.id, file.md5Checksum || "");
    page = answer.nextPageToken;
  } while (page);
  return found;
}

export async function read(value, id) {
  return new Uint8Array(await (await call(value, `${DRIVE}/${id}?alt=media`)).arrayBuffer());
}

export async function create(value, name, data) {
  const metadata = JSON.stringify({ name, parents: ["appDataFolder"] });
  const body = new Blob([
    `--prism\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n${metadata}\r\n`,
    "--prism\r\nContent-Type: application/octet-stream\r\n\r\n", data.slice(), "\r\n--prism--",
  ]);
  const response = await call(value, `${UPLOAD}?uploadType=multipart&fields=md5Checksum`, {
    method: "POST", body, headers: { "Content-Type": "multipart/related; boundary=prism" },
  });
  return (await response.json()).md5Checksum || "";
}

export async function update(value, id, data) {
  const url = `${UPLOAD}/${id}?uploadType=media&fields=md5Checksum`;
  const response = await call(value, url, { method: "PATCH", body: data.slice() });
  return (await response.json()).md5Checksum || "";
}

export async function remove(value, id) {
  await call(value, `${DRIVE}/${id}`, { method: "DELETE" });
}
