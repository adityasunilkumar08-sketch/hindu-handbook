const CACHE_NAME = 'hindu-handbook-shell-v23';

const APP_SHELL = [
  './',
  './index.html',
  './manifest.webmanifest',
  './assets/data/cities.json',
  './assets/data/prayers.json',
  './assets/data/bhajans.json',
  './assets/data/panchang/index.json',
  './assets/data/panchang/moments_2026.json',
  './assets/data/panchang/moments_2027.json',
  './assets/data/panchang/moments_2028.json',
  './assets/data/panchang/moments_2029.json',
  './assets/data/gita/chapters.json',
  './assets/data/gita/ch_01.json',
  './assets/data/gita/ch_02.json',
  './assets/data/gita/ch_03.json',
  './assets/data/gita/ch_04.json',
  './assets/data/gita/ch_05.json',
  './assets/data/gita/ch_06.json',
  './assets/data/gita/ch_07.json',
  './assets/data/gita/ch_08.json',
  './assets/data/gita/ch_09.json',
  './assets/data/gita/ch_10.json',
  './assets/data/gita/ch_11.json',
  './assets/data/gita/ch_12.json',
  './assets/data/gita/ch_13.json',
  './assets/data/gita/ch_14.json',
  './assets/data/gita/ch_15.json',
  './assets/data/gita/ch_16.json',
  './assets/data/gita/ch_17.json',
  './assets/data/gita/ch_18.json',
  './assets/fonts/Pacifico-Regular.ttf',
  './assets/fonts/MuktaMalar-Regular.ttf',
  './assets/fonts/MuktaMalar-Medium.ttf',
  './assets/fonts/MuktaMalar-Bold.ttf',
  './assets/fonts/GentiumBookPlus-Regular.ttf',
  './assets/fonts/GentiumBookPlus-Italic.ttf',
  './assets/fonts/GentiumBookPlus-Bold.ttf',
  './assets/img/trishul.png',
  './assets/img/chakra.png',
  './assets/img/vel.png',
  './assets/img/ganesha.png',
  './assets/img/icon-192.png',
  './assets/img/icon-512.png',
  './assets/img/apple-touch-icon.png'
];

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches.open(CACHE_NAME).then((cache) => cache.addAll(APP_SHELL).catch(() => {}))
  );
  self.skipWaiting();
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys().then((keys) =>
      Promise.all(keys.filter((k) => k !== CACHE_NAME).map((k) => caches.delete(k)))
    )
  );
  self.clients.claim();
});

self.addEventListener('fetch', (event) => {
  const url = new URL(event.request.url);
  if (event.request.method !== 'GET') return;
  if (url.origin !== self.location.origin) {
    // External video embeds / links require live network
    return;
  }

  event.respondWith(
    caches.match(event.request).then((cached) => {
      if (cached) return cached;
      return fetch(event.request)
        .then((response) => {
          if (response && response.status === 200) {
            const copy = response.clone();
            caches.open(CACHE_NAME).then((cache) => cache.put(event.request, copy));
          }
          return response;
        })
        .catch(() => caches.match('./index.html'));
    })
  );
});
