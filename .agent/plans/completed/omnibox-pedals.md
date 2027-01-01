# Omnibox pedals

A record of a completed plan. The omnibox suggests things to do as well as pages to open: sixteen pedals of Wren's own, such as Open Library and Copy URL, and four of Chromium's, for browsing data, history, passwords and site settings. `8601df6b` made one event open the Library, `b8f5c20e` stopped Duplicate Tab copying a placeholder, `f879b4a5` brought Wren's pedals, and the commit that adds this record brought Chromium's.

- **Settled.**
  1. A pedal is Chromium's or Wren's, never a mix. One that needs an action of Wren's is Wren's own, and Chromium's for the same thing stays off.
  2. Whole phrases only, as Chromium matches them, against what was typed and the searches it suggests. Matching commands as they are typed was left for another day.
  3. A pedal is listed only where it would do something. Wren Runtime has one list for the whole app, so Wren leaves out the rest as it reads each window's suggestions, and the list is then one row shorter.
  4. Manage Passwords goes by Wren's password manager setting. Chromium doesn't report a change made on its own pages.
  5. Completions are Chromium's. One can show and go as the search engine's answer replaces the first, and Wren leaves it so.
  6. Analytics counts that a pedal was chosen, not which.
- **Verified.** Checks and unit tests passed on the Mac. The user saw Wren's pedals listed, and approved Chromium's.
- **Deferred.** Nothing was built on Windows, and no end-to-end test was run or added. Translate is out, as Wren Runtime ships without the Google API key it needs.
