// wren://migrate: bringing the user's things over from the browser they used
// before, in a tab. A sky with the wren migrating from the old browser to
// Wren, and under it the app's own UI: the browsers to choose from, their
// profiles, what comes over, and the button. It calls the app through Wren
// Components (`relay.migrate`, ipc/relay.ts); its state is
// features/migrate/use-migrate.ts.

import { motion, MotionConfig } from "motion/react";
import { type ReactNode, useEffect, useLayoutEffect, useState } from "react";
import { Button } from "@/components/ui/button/button";
import { TooltipProvider } from "@/components/ui/tooltip/tooltip";
import { type AccessNeeded, iconUrl } from "@/ipc";
import { relay } from "@/ipc/relay";
import { type MigrateState, useMigrate } from "@/features/migrate/use-migrate";
import { useSystemScheme } from "@/hooks/use-system-scheme";
import { ExtensionsDialog } from "@/features/migrate/extensions-dialog";
import { strings } from "@/strings";
import { Destination, Profiles } from "./profiles";
import { type Flight, Sky } from "./sky";
import { Sources } from "./sources";
import { ChooseThings, FlyingThings } from "./things";

export function Migrate() {
  const scheme = useSystemScheme();
  useLayoutEffect(() => {
    document.documentElement.dataset.scheme = scheme;
  }, [scheme]);

  const state = useMigrate(relay.migrate);
  // The column is scrolled: its edge under the sky blurs.
  const [scrolled, setScrolled] = useState(false);
  const { phase, run, source, sources } = state;
  const flightSource = run && phase !== "choose" ? sources?.find(({ id }) => id === run.source) : source;
  const shown = useShown(state.ready, flightSource?.icon);

  // Nothing until it is all in; then it fades in at once.
  if (!shown) return null;
  return (
    <MotionConfig reducedMotion="user">
      <TooltipProvider>
        {/* The sky stays; the column under it scrolls. */}
        <motion.main
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          transition={{ duration: 0.35, ease: "easeOut" }}
          className="flex h-screen flex-col overflow-hidden"
        >
          <Sky source={flightSource} flight={flight(state)} />
          <div className="relative min-h-0 flex-1">
            <div
              className="migrate-scroll h-full overflow-y-auto"
              onScroll={(event) => setScrolled(event.currentTarget.scrollTop > 0)}
            >
              {/* Each phase rises into place as it comes; the last one goes at once.
                  Choosing shows its heading at once, and the rest as it is read. */}
              <motion.div
                key={phase === "loading" ? "choose" : phase}
                initial={{ opacity: 0, y: 8 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.25, ease: "easeOut" }}
                className="mx-auto flex w-full max-w-[552px] flex-col items-center px-4 pb-16"
              >
                <Content state={state} />
              </motion.div>
            </div>
            {/* Clear of the scrollbar. */}
            <div
              aria-hidden
              data-shown={scrolled}
              className="migrate-scroll-edge pointer-events-none absolute top-0 right-3.5 left-0 h-12"
            />
          </div>
        </motion.main>
      </TooltipProvider>
    </MotionConfig>
  );
}

/** Longest the page stays blank, should what it waits for not come. */
const SHOW_BY = 1500;

// Whether the page shows: once it is `ready`, with its fonts and the
// source's icon drawn too, so none of them swaps in after; or, whatever is
// missing, after `SHOW_BY`. Once shown, it stays.
function useShown(ready: boolean, icon: string | undefined) {
  const [shown, setShown] = useState(false);
  useEffect(() => {
    const timer = setTimeout(() => setShown(true), SHOW_BY);
    return () => clearTimeout(timer);
  }, []);
  useEffect(() => {
    if (!ready || shown) return;
    let current = true;
    const drawn = icon ? decoded(iconUrl(icon)) : Promise.resolve();
    void Promise.all([document.fonts.ready, drawn]).then(() => current && setShown(true));
    return () => {
      current = false;
    };
  }, [ready, shown, icon]);
  return shown;
}

// Once the image at `url` is ready to draw, or could not be.
const decoded = (url: string) => {
  const image = new Image();
  image.src = url;
  return image.decode().catch(() => {});
};

// How far the wren has come: the share of the run's things that has landed.
function flight({ phase, run }: MigrateState): Flight {
  if (phase === "landed") return "landed";
  if (phase !== "flying" || !run) return "waiting";
  const shares = run.things.map(({ state, done, total }) =>
    state === "landed" || state === "failed" ? 1 : total ? done / total : 0
  );
  return shares.reduce((sum, share) => sum + share, 0) / Math.max(1, shares.length);
}

function Content({ state }: { state: MigrateState }) {
  const { phase, error } = state;
  switch (phase) {
    case "loading":
      return error ? (
        <Heading title={strings.import.page.astrayTitle} flourish={strings.import.page.astrayFlourish} body={error} />
      ) : (
        <Choose state={state} />
      );
    case "incognito":
      return (
        <Heading
          title={strings.import.page.incognitoTitle}
          flourish={strings.import.page.incognitoFlourish}
          body={strings.import.errors.incognito}
        />
      );
    case "none":
      return (
        <Heading
          title={strings.import.page.noneTitle}
          flourish={strings.import.page.noneFlourish}
          body={strings.import.page.noneBody}
        />
      );
    case "flying":
      return (
        <>
          <Heading
            title={strings.import.page.flyingTitle}
            flourish={strings.import.page.flyingFlourish}
            body={strings.import.page.flyingBody}
          />
          <div className="mt-8 w-full">
            <FlyingThings things={state.run!.things} />
          </div>
        </>
      );
    case "landed":
      return <Landed state={state} />;
    case "choose":
      return <Choose state={state} />;
  }
}

function Heading({ title, flourish, body }: { title: string; flourish: string; body: ReactNode }) {
  return (
    <header className="mt-10 flex flex-col items-center gap-3 text-center">
      <h1 className="text-[44px] leading-[1.06] tracking-[-0.03em] text-balance">
        {title} <em className="migrate-serif">{flourish}</em>
      </h1>
      <p className="max-w-[520px] text-[16px] leading-[1.45] text-(--fg-quiet)">{body}</p>
    </header>
  );
}

function Choose({ state }: { state: MigrateState }) {
  const [choosing, setChoosing] = useState(false);
  const { source, sources, context } = state;
  const heading = (
    <Heading
      title={strings.import.page.chooseTitle}
      flourish={strings.import.page.chooseFlourish}
      body={strings.import.page.chooseBody}
    />
  );
  if (!sources || !context) return heading;
  return (
    <>
      {heading}
      <div className="mt-6.5">
        <Sources sources={sources} chosen={source?.id} onChoose={state.chooseSource} />
      </div>
      <div className="mt-5.5 flex w-full flex-col gap-4">
        {source && source.profiles.length > 1 && (
          <Profiles profiles={source.profiles} choices={state.profiles} context={context} onChange={state.setProfile} />
        )}
        {state.access && <AccessNotice access={state.access} browser={source?.name ?? ""} onRetry={state.retry} />}
        {state.summaries.length > 0 && (
          <ChooseThings
            summaries={state.summaries}
            isOn={state.isOn}
            setOn={state.setOn}
            extensions={{
              chosen: state.chosenExtensions.size,
              of: state.storeExtensions.length,
              choose: () => setChoosing(true)
            }}
          />
        )}
        {source?.profiles.length === 1 && state.summaries.length > 0 && (
          <Destination
            profiles={source.profiles}
            choices={state.profiles}
            context={context}
            onChange={state.setProfile}
          />
        )}
        {state.surveyed && !state.access && state.summaries.length === 0 && (
          <p className="py-3 text-center text-[13px] text-(--fg-faint)">
            {strings.import.page.nothing({ browser: source?.name ?? "" })}
          </p>
        )}
        {source && (
          <Button
            variant="solid"
            shape="none"
            className="-mt-0.5 h-11 w-full justify-center rounded-[12px] text-[15px]"
            disabled={!state.canStart}
            onClick={() => void state.start()}
          >
            {strings.import.page.migrateFrom({ browser: source.name })}
          </Button>
        )}
      </div>
      <ExtensionsDialog
        open={choosing}
        onOpenChange={setChoosing}
        extensions={state.storeExtensions}
        chosen={state.chosenExtensions}
        onChoose={state.setExtensions}
      />
    </>
  );
}

// macOS Full Disk Access prompt, or a Windows prompt to close a running source browser.
function AccessNotice({ access, browser, onRetry }: { access: AccessNeeded; browser: string; onRetry: () => void }) {
  if (access === "browserOpen") {
    return (
      <div className="flex items-center gap-3 rounded-[12px] bg-(--group) px-3.5 py-3 text-[13px]">
        <span className="flex-1 text-(--fg-quiet)">{strings.import.page.browserOpen({ browser })}</span>
        <Button variant="filled" onClick={onRetry}>
          {strings.import.things.tryAgain}
        </Button>
      </div>
    );
  }
  return (
    <div className="flex items-center gap-3 rounded-[12px] bg-(--group) px-3.5 py-3 text-[13px]">
      <span className="flex-1 text-(--fg-quiet)">{strings.import.page.needsAccess}</span>
      <Button variant="filled" onClick={() => void relay.migrate.openAccessSettings()}>
        {strings.import.things.openSettings}
      </Button>
    </div>
  );
}

function Landed({ state }: { state: MigrateState }) {
  const things = state.run!.things;
  const failed = things.some(({ state }) => state === "failed");
  const name = state.sources?.find(({ id }) => id === state.run!.source)?.name ?? strings.import.page.oldBrowser;
  return (
    <>
      <Heading
        title={failed ? strings.import.page.mostLandedTitle : strings.import.page.allLandedTitle}
        flourish={strings.import.page.landedFlourish}
        body={strings.import.page.landedBody({ browser: name })}
      />
      <div className="mt-8 flex w-full flex-col gap-4">
        <FlyingThings things={things} />
        <Button variant="plain" className="self-center text-(--fg-quiet)" onClick={state.again}>
          {strings.import.page.again}
        </Button>
      </div>
    </>
  );
}
