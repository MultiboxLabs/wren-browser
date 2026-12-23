// Says how a page with a video being watched in it is, for the app to play the
// video in Picture in Picture while the page is out of sight
// (src/main/tabs/auto_pip.rs). A page may enter Picture in Picture only as the
// person clicks or types in it, so the app does that part.
//
// A port to the service worker (worker.js) opens as a video in view starts to
// be watched. On it the page says how it is as it is hidden or shown, and twice
// a second, as only the app can look whether other windows cover it. The port
// is closed once nothing plays, and goes with its page, however the page goes.
//
// It runs in every frame, as many videos are in one of another site's, and does
// nothing before one plays.

(() => {
  // What tells a video being watched from an advert, a preview or a
  // decoration: its size as drawn, in CSS pixels, and its length, in seconds.
  // A live one's length is Infinity.
  const MIN_WIDTH = 200;
  const MIN_HEIGHT = 110;
  const MIN_LENGTH = 15;

  // The pages whose videos go in Picture in Picture though their site turns it
  // off: a site's player, and not the previews it plays elsewhere. Any other
  // site that turns it off has its way.
  const ALLOWED = [{ site: "netflix.com", path: /^\/watch\// }];

  // In milliseconds.
  const EVERY = 500;

  let port;
  let timer;
  // The page is going for another, which hides it too.
  let going = false;

  const videos = () => [...document.querySelectorAll("video")];

  // Asked each time, as a site can go from page to page without a load.
  const isAllowed = () =>
    ALLOWED.some(
      ({ site, path }) =>
        (location.hostname === site || location.hostname.endsWith(`.${site}`)) && path.test(location.pathname)
    );

  const isWatched = (video) => {
    if (video.paused || video.ended || video.muted || video.volume === 0) return false;
    if (video.loop || !(video.duration >= MIN_LENGTH)) return false;
    if (video.disablePictureInPicture && !isAllowed()) return false;
    const { width, height } = video.getBoundingClientRect();
    return width >= MIN_WIDTH && height >= MIN_HEIGHT && video.checkVisibility({ visibilityProperty: true });
  };

  const close = () => {
    port?.disconnect();
    port = undefined;
  };

  const open = () => {
    const opened = chrome.runtime.connect({ name: "auto-pip" });
    opened.onDisconnect.addListener(() => {
      if (port === opened) port = undefined;
    });
    return opened;
  };

  // `leaving` as the page is hidden. A video that starts in a page already
  // hidden is one nobody was watching.
  const look = (leaving = false) => {
    if (going) return close();
    const watching = videos().filter(isWatched);
    // Chromium refuses the app too while it is off, and a site can turn it off
    // again, so this is done at every look.
    for (const video of watching) if (video.disablePictureInPicture) video.disablePictureInPicture = false;
    const watched = watching.length > 0;
    if (watched && (leaving || !document.hidden)) port ??= open();
    port?.postMessage({ hidden: document.hidden, watched });
    // One paused in Picture in Picture has still to come back.
    if (document.hidden || document.pictureInPictureElement || videos().some((video) => !video.paused)) return;
    close();
    clearInterval(timer);
    timer = undefined;
  };

  // A media event doesn't bubble, but is heard on its way down.
  document.addEventListener("playing", () => (timer ??= setInterval(() => look(), EVERY)), true);
  document.addEventListener("visibilitychange", () => {
    if (timer !== undefined) look(document.hidden);
  });

  window.addEventListener("pagehide", () => {
    going = true;
    close();
  });
  window.addEventListener("pageshow", () => {
    going = false;
  });
})();
