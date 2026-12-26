// The page keeps a copy of itself, so it opens with the network down and
// from a phone's home screen. Everything is served from the copy and
// fetched afresh behind it: a new build is picked up on the next load.
// BUILD is stamped by web/build-web.sh.
const CACHE = 'spacedub-BUILD';
const FILES = ['./', 'index.html', 'bridge.js', 'worklet.js', 'controller.worker.js', 'wav.js', 'recorder.js', 'outside.js',
  'spacedub.wasm', 'bundle.json', 'manifest.json', 'icon-192.png', 'icon-512.png', 'apple-touch-icon.png'];

self.addEventListener('install', e => {
  e.waitUntil(caches.open(CACHE).then(c => c.addAll(FILES)).then(() => self.skipWaiting()));
});
self.addEventListener('activate', e => {
  e.waitUntil(caches.keys().then(keys => Promise.all(keys.filter(k => k !== CACHE).map(k => caches.delete(k)))).then(() => self.clients.claim()));
});
self.addEventListener('fetch', e => {
  const url = new URL(e.request.url);
  // Only this page's own files: what comes from outside (the lean, a feed
  // of lines) is never kept.
  if (e.request.method !== 'GET' || url.origin !== location.origin) return;
  e.respondWith(caches.open(CACHE).then(async cache => {
    const hit = await cache.match(e.request, { ignoreSearch: true });
    const fresh = fetch(e.request).then(r => { if (r.ok) cache.put(e.request, r.clone()); return r; }).catch(() => hit);
    return hit || fresh;
  }));
});
