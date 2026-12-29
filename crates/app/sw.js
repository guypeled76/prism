// Lets the website open offline: the network first, else the last copy.
self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET" || new URL(request.url).origin !== location.origin) return;
  event.respondWith(
    caches.open("prism").then(async (cache) => {
      try {
        const answer = await fetch(request);
        if (answer.ok) cache.put(request, answer.clone());
        return answer;
      } catch (offline) {
        const kept = await cache.match(request);
        if (kept) return kept;
        throw offline;
      }
    }),
  );
});

// The files of the first visit were loaded before this worker was in charge.
self.addEventListener("install", (event) => {
  event.waitUntil(
    caches.open("prism").then(async (cache) => {
      const page = await fetch("./");
      const html = await page.clone().text();
      await cache.put("./", page);
      const files = [...html.matchAll(/["'](\.?\/?[\w./-]+\.(?:js|wasm|css|png|webmanifest))["']/g)];
      await cache.addAll([...new Set(files.map((match) => match[1]))]);
    }),
  );
});
