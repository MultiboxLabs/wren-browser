// The state of a page that brings things over (pages/migrate, and
// onboarding's import steps): where the page is, the sources, what the user
// chose of the one they picked, what its profiles have, and the run. The run
// is the app's: a page that opens during one shows it.

import { useCallback, useEffect, useState } from "react";
import {
  type Landing,
  type migrate,
  type MigrateContext,
  type MigrateRun,
  type MigrateSource,
  type Survey,
  type Thing
} from "@/ipc";
import { accessOf, phaseOf, storeExtensionsOf, summariesOf } from "./summary";

/** A source's profile as the user has it: whether it comes, and where to. */
export type ProfileChoice = { on: boolean; landing: Landing };

/** A survey's key: its source's and profile's IDs. */
const surveyKey = (source: string, profile: string) => `${source}/${profile}`;

/** The state, with the page's `calls`, which must not change: `migrate` (WebView), or `relay.migrate` in a tab. */
export function useMigrate(calls: typeof migrate) {
  const [context, setContext] = useState<MigrateContext>();
  const [sources, setSources] = useState<MigrateSource[]>();
  const [error, setError] = useState<string>();
  const [run, setRun] = useState<MigrateRun | null>();
  // Landed and put away: the user is choosing again.
  const [seenRun, setSeenRun] = useState(false);

  const [sourceId, setSourceId] = useState<string>();
  const [profiles, setProfiles] = useState<Record<string, ProfileChoice>>({});
  const [surveys, setSurveys] = useState<Record<string, Survey>>({});
  const [off, setOff] = useState<Set<Thing>>(new Set());
  const [extensions, setExtensions] = useState<Set<string>>();

  const fail = useCallback((reason: Error) => setError(reason.message), []);

  const loadSources = useCallback(() => {
    calls.sources().then((given) => {
      setSources(given);
      setSourceId((id) => id ?? (given.find((source) => source.keepsSpaces) ?? given[0])?.id);
    }, fail);
  }, [calls, fail]);

  useEffect(() => {
    calls.context().then(setContext, fail);
    loadSources();
    calls.run().then(setRun, fail);
    return calls.onProgress((given) => {
      setRun(given);
      setSeenRun(false);
    });
  }, [calls, loadSources]);

  const source = sources?.find(({ id }) => id === sourceId);

  // A new source: each of its profiles as the app suggests, and what each has.
  const survey = useCallback(() => {
    if (!source) return;
    for (const profile of source.profiles) {
      calls
        .survey(source.id, profile.id)
        .then((given) => setSurveys((all) => ({ ...all, [surveyKey(source.id, profile.id)]: given })), fail);
    }
  }, [calls, source, fail]);
  useEffect(() => {
    if (!source) return;
    setProfiles(Object.fromEntries(source.profiles.map(({ id, landing }) => [id, { on: true, landing }])));
    setOff(new Set());
    setExtensions(undefined);
    survey();
  }, [source, survey]);
  const sourceHidden = !!source?.access;
  const retry = useCallback(() => {
    if (sourceHidden) loadSources();
    else survey();
  }, [survey, loadSources, sourceHidden]);
  // Back from System Settings or after closing the other browser: re-read
  // the source's profiles if hidden, or else what they have.
  useEffect(() => {
    const shown = () => {
      if (document.visibilityState !== "visible") return;
      retry();
    };
    document.addEventListener("visibilitychange", shown);
    return () => document.removeEventListener("visibilitychange", shown);
  }, [retry]);

  const chosen = (source?.profiles ?? []).filter(({ id }) => profiles[id]?.on);
  const chosenSurveys = source
    ? chosen.map(({ id }) => surveys[surveyKey(source.id, id)]).filter((each): each is Survey => !!each)
    : [];
  const surveyed = !!source && chosenSurveys.length === chosen.length;
  const access = accessOf(source, chosenSurveys);

  // Each profile gets those it has of the ones chosen.
  const storeExtensions = storeExtensionsOf(chosenSurveys);
  const chosenExtensions = extensions ?? new Set(storeExtensions.filter((each) => each.enabled).map(({ id }) => id));

  const summaries = summariesOf(source, chosenSurveys, storeExtensions);

  const things = summaries
    .map(({ thing }) => thing)
    .filter((thing) => !off.has(thing) && (thing !== "extensions" || chosenExtensions.size > 0));

  const phase = phaseOf({ context, sources, run: seenRun ? null : run });

  // The sources are in, so the sky has its source and the list its
  // browsers from the start.
  const ready = !!error || !!sources;

  return {
    phase,
    ready,
    error,
    context,
    sources,
    source,
    chooseSource: setSourceId,
    profiles,
    setProfile: (id: string, choice: Partial<ProfileChoice>) =>
      setProfiles((all) => ({ ...all, [id]: { ...all[id], ...choice } })),
    surveyed,
    access,
    retry,
    summaries,
    isOn: (thing: Thing) => !off.has(thing),
    setOn: (thing: Thing, on: boolean) =>
      setOff((all) => {
        const next = new Set(all);
        if (on) next.delete(thing);
        else next.add(thing);
        return next;
      }),
    storeExtensions,
    chosenExtensions,
    setExtensions,
    /** What comes over, of what the profiles chosen have. */
    things,
    canStart: surveyed && things.length > 0 && chosen.length > 0,
    /** Starts the run; one from before is put away as it does, with what went wrong. */
    start: () => {
      if (!source) return;
      setSeenRun(true);
      setError(undefined);
      return calls
        .start({
          source: source.id,
          profiles: chosen.map(({ id }) => ({ id, landing: profiles[id].landing })),
          things,
          extensions: [...chosenExtensions]
        })
        .then((given) => {
          setRun(given);
          setSeenRun(false);
        }, fail);
    },
    run,
    again: () => setSeenRun(true)
  };
}

export type MigrateState = ReturnType<typeof useMigrate>;
