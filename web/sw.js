// Offline support. Build files carry a hash in their names, and on the first visit they load
// before this worker controls the page, so they are found by reading index.html.
const CACHE = "tapnotes";

async function refresh(page) {
  const cache = await caches.open(CACHE);
  const html = await page.clone().text();
  const found = [...html.matchAll(/["'](\.\/[^"']+\.(?:js|wasm|css|png|webmanifest))["']/g)].map((m) => m[1]);
  const assets = [...new Set(found)]; // index.html names some files twice, which addAll rejects
  await cache.addAll(assets); // all or nothing: a failed download keeps the old page
  await cache.put("./", page);
  const keep = new Set(["./", ...assets].map((a) => new URL(a, self.registration.scope).href));
  for (const req of await cache.keys()) if (!keep.has(req.url)) await cache.delete(req);
}

self.addEventListener("install", (e) => {
  self.skipWaiting();
  e.waitUntil(fetch("./", { cache: "no-cache" }).then(refresh));
});

self.addEventListener("fetch", (e) => {
  if (e.request.mode === "navigate") {
    // Network first, so a new build shows up; cached page when offline.
    const net = fetch(e.request);
    e.waitUntil(net.then((r) => r.ok && refresh(r.clone())).catch(() => {}));
    // A server error must not hide the page we already have.
    const page = async (r) => (r.status >= 500 && (await caches.match("./"))) || r.clone();
    e.respondWith(net.then(page).catch(() => caches.match("./")));
  } else {
    e.respondWith(caches.match(e.request).then((hit) => hit ?? fetch(e.request)));
  }
});
