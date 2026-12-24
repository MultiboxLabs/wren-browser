# Scripts

What `bun run` starts, and the pieces those commands are made of. Run them from the root of the repository.

The top level holds only commands a person runs by name. A module that a command imports goes in a folder, so the list here stays the list of what can be run.

- `check/` holds the static checks of `bun run check` that are Wren's own. Each fails with what is wrong and where.
- `generate/` writes files the app is built from: the generated modules, and the data and assets kept in git.
- `bundle/` is what goes into or packs the app: its notices and licences, its provisioning profile, and the updaters' tools.
- `publish/` is each platform's half of a release.
- `run/` starts the app for a page that drives it, and reads what it used, for the end-to-end tests, the performance run and the screenshots.
- `shots/` captures the website's screenshots.
- `shared/` is for what several of these need. Code with one user goes beside that user instead.
- `wren-components/` tests the extension of that name, whose own folder ships whole inside the app and so can't hold tests.

What differs between macOS and Windows is asked of `shared/platform.ts`, so a command reads the same on both.
