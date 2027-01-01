// The page keeps a copy of itself, so it opens with the network down and
// from a phone's home screen. Everything is served from the copy. A new
// build has a new BUILD (stamped by web/build-web.sh), so the browser
// installs this file again, which fetches every file into a copy of its
// own: the new build is picked up on the next load, whole. (A file is
// not refreshed one at a time behind the page: on a poor connection that
// left a new page beside an old engine.)
const CACHE = 'spacedub-BUILD';
// (Not 'index.html': the site answers it with a redirect to './', and a
// redirected answer kept here cannot be given to a page being opened.)
// (The build puts the visualizer's modules where VIZ FILES is.)
const FILES = ['./', 'bridge.js', 'worklet.js', 'controller.worker.js', 'wav.js', 'recorder.js', 'outside.js', 'board.js', 'dials.js',
  'viz.js', 'vendor/three.module.min.js', 'vendor/three.core.min.js', 'VIZ_FILES',
  'spacedub.wasm', 'bundle.json', 'manifest.json', 'icon-192.png', 'icon-512.png', 'apple-touch-icon.png'];

self.addEventListener('install', e => {
  // '/board' (the page with the board up) is kept too where the site has
  // it, and its absence does not stop the install.
  e.waitUntil(caches.open(CACHE).then(c => c.addAll(FILES).then(() =>
    fetch('board').then(r => { if (r.ok && !r.redirected) return c.put('board', r); }).catch(() => {})))
    .then(() => self.skipWaiting()));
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
    if (hit) return hit;
    // Not in the copy (a voice that speech asks for later, say): fetched,
    // and kept if it came straight from here.
    const r = await fetch(e.request);
    if (r.ok && !r.redirected) cache.put(e.request, r.clone());
    return r;
  }));
});
