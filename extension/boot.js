// The extension allows no inline scripts, so the app is started from here.
import init from "./prism-app.js";

await init({ module_or_path: "prism-app_bg.wasm" });
