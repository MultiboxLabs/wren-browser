# Scripts

What `bun run` starts, and the pieces those commands are made of. Run them from the root of the repository.

The top level holds only commands a person runs by name. A module that a command imports goes in a folder, so the list here stays the list of what can be run.

- `check/` holds the static checks of `bun run check` that are Wren's own. Each fails with what is wrong and where.
- `generate/` writes files the app is built from: the generated modules, which `codegen.ts` writes from the list in `generate/index.ts`, and the data and assets kept in git, each by a script of its own.
- `bundle/` is what makes and packs the app: what `wren bundle` is given, its notices and licences, its provisioning profile, and the updaters' tools.
- `publish/` is each platform's half of a release.
- `run/` starts the app, from the dev server or for a page that drives it, and reads what it used.
- `shots/` captures the website's screenshots.
- `shared/` is for what several of these need. Code with one user goes beside that user instead. It imports from no other folder here, so anything can import it.
- `wren-components/` tests the extension of that name, whose own folder ships whole inside the app and so can't hold tests.

Which platform this is, and where it keeps things, is asked of `shared/platform.ts`. How the app is bundled on each is in `bundle/wren-bundle.ts`, and how it is started in `run/launch.ts`.
