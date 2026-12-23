// Says when a page goes out of sight with a video being watched in it, for
// the app to play the video in Picture in Picture until the page is seen
// again (src/main/tabs/auto_pip.rs). A page may enter Picture in Picture only
// as the person clicks or types in it, so the app does that part.
//
// Chromium hides a page as its tab or space is left, and as its window is
// covered, minimised or on another desktop. A port to the service worker
// (worker.js) opens then, and is closed once the page is seen: an open port is
// the whole message. One goes with its page too, however the page goes.
//
// It runs in every frame, as many videos are in one of another site's, and
// looks at a page's videos only as the page is hidden.

(() => {
  // What tells a video being watched from an advert, a preview or a
  // decoration: its size as drawn, in CSS pixels, and its length, in seconds.
  // A live one's length is Infinity.
  const MIN_WIDTH = 200;
  const MIN_HEIGHT = 110;
  const MIN_LENGTH = 15;

  let left;
  // The page is going for another, which hides it too.
  let going = false;

  const isWatched = (video) => {
    if (video.paused || video.ended || video.muted || video.volume === 0) return false;
    if (video.loop || video.disablePictureInPicture || !(video.duration >= MIN_LENGTH)) return false;
    const { width, height } = video.getBoundingClientRect();
    return width >= MIN_WIDTH && height >= MIN_HEIGHT && video.checkVisibility({ visibilityProperty: true });
  };

  const seen = () => {
    left?.disconnect();
    left = undefined;
  };

  document.addEventListener("visibilitychange", () => {
    if (!document.hidden) return seen();
    if (going || left || ![...document.querySelectorAll("video")].some(isWatched)) return;
    const port = chrome.runtime.connect({ name: "auto-pip" });
    left = port;
    port.onDisconnect.addListener(() => {
      if (left === port) left = undefined;
    });
  });

  window.addEventListener("pagehide", () => {
    going = true;
    seen();
  });
  window.addEventListener("pageshow", () => {
    going = false;
  });
})();
