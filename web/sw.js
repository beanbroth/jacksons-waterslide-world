// The network always comes first, so a new deploy is never hidden. The copy kept is only for playing offline
const CACHE = 'waterslide';

self.addEventListener('install', () => self.skipWaiting());
self.addEventListener('activate', event => event.waitUntil(clients.claim()));
self.addEventListener('fetch', event => {
  const { request } = event;
  if (request.method !== 'GET' || new URL(request.url).origin !== location.origin || request.headers.has('range')) return;
  event.respondWith((async () => {
    const cache = await caches.open(CACHE);
    try {
      const response = await fetch(request, { cache: 'no-cache' });
      if (response.status === 200) event.waitUntil(cache.put(request, response.clone()));
      return response;
    } catch {
      return await cache.match(request) ?? Response.error();
    }
  })());
});
