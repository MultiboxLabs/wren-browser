// Says how a page with a video being watched in it is, for the app to play the
// video in Picture in Picture while the page is out of sight
// (src/main/features/tabs/auto_pip.rs). A page may enter Picture in Picture only as the
// person clicks or types in it, so the app does that part.
//
// A port to the service worker (worker.js) opens as a video that could be
// watched plays. On it the page says how it is as that changes, and the app
// says whether the page's window is in use. Nothing tells either of them that
// another app's window covers this one, so while it isn't in use the page says
// how it is again and again, and the app looks each time. That is the only
// timer. The port is closed once nothing plays, and goes with its page, however
// the page goes.
//
// It runs in every frame, as many videos are in one of another site's.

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

  // How often the app looks at a window not in use, in milliseconds.
  const EVERY = 500;

  // What can start or end a video's being watched. Its size can too, with no
  // event of its own, so that is read as the page says how it is.
  const EVENTS = [
    "playing",
    "pause",
    "ended",
    "emptied",
    "durationchange",
    "volumechange",
    "enterpictureinpicture",
    "leavepictureinpicture"
  ];

  let port;
  let timer;
  // What the page last said on the port, and what the app did.
  let said;
  let windowInUse = true;
  // The page is going for another, which hides it too.
  let going = false;

  // Asked each time, as a site can go from page to page without a load.
  const isAllowed = () =>
    ALLOWED.some(
      ({ site, path }) =>
        (location.hostname === site || location.hostname.endsWith(`.${site}`)) && path.test(location.pathname)
    );

  const couldBeWatched = (video) =>
    !video.paused &&
    !video.ended &&
    !video.muted &&
    video.volume > 0 &&
    !video.loop &&
    video.duration >= MIN_LENGTH &&
    (!video.disablePictureInPicture || isAllowed());

  const isInView = (video) => {
    const { width, height } = video.getBoundingClientRect();
    return width >= MIN_WIDTH && height >= MIN_HEIGHT && video.checkVisibility({ visibilityProperty: true });
  };

  const open = () => {
    const opened = chrome.runtime.connect({ name: "auto-pip" });
    opened.onMessage.addListener((message) => {
      windowInUse = message.windowInUse;
      update({ again: true });
    });
    opened.onDisconnect.addListener(() => {
      if (port === opened) forget();
    });
    return opened;
  };

  const forget = () => {
    port = undefined;
    said = undefined;
    windowInUse = true;
    repeat(false);
  };

  const close = () => {
    port?.disconnect();
    forget();
  };

  const repeat = (on) => {
    if (on) timer ??= setInterval(() => update({ again: true }), EVERY);
    else {
      clearInterval(timer);
      timer = undefined;
    }
  };

  // Says how the page is, if that changed or `again` asks. `leaving` as the
  // page is hidden: a video that starts in a page already hidden is one nobody
  // was watching.
  function update({ again = false, leaving = false } = {}) {
    if (going) return;
    const playing = [...document.querySelectorAll("video")].filter(couldBeWatched);
    // Chromium refuses the app too while it is off, and a site can turn it off
    // again, so this is done each time.
    for (const video of playing) if (video.disablePictureInPicture) video.disablePictureInPicture = false;
    if (playing.length > 0 && (leaving || !document.hidden)) port ??= open();
    if (!port) return;

    const { hidden } = document;
    const watched = playing.some(isInView);
    if (again || hidden !== said?.hidden || watched !== said?.watched) {
      said = { hidden, watched };
      port.postMessage(said);
    }
    // One paused in Picture in Picture has still to come back.
    const isBusy = playing.length > 0 || document.pictureInPictureElement !== null;
    // In a window not in use, a video that follows this one is no new one to
    // put in Picture in Picture, so the port stays for it.
    if (!isBusy && (hidden || windowInUse)) close();
    else repeat(isBusy && !hidden && !windowInUse);
  }

  // A media event doesn't bubble, but is heard on its way down.
  for (const event of EVENTS) document.addEventListener(event, () => update(), true);
  document.addEventListener("visibilitychange", () => update({ leaving: document.hidden }));

  window.addEventListener("pagehide", () => {
    going = true;
    close();
  });
  window.addEventListener("pageshow", () => {
    going = false;
  });
})();
