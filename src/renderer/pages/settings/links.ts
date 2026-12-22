import { hasApp, settings, type SettingsLink } from "@/ipc";
import { strings } from "@/strings";
import { logFailure } from "@/utils/log";

export const aboutLinks: { id: SettingsLink; name: string }[] = [
  { id: "releaseNotes", name: strings.settings.about.releaseNotes },
  { id: "reportProblem", name: strings.settings.about.reportProblem },
  { id: "repository", name: strings.settings.about.repository }
];

type AcknowledgementLink = {
  id: SettingsLink;
  name: string;
  about: string;
  /** The platforms that credit it; every platform without this. */
  platform?: ("macos" | "windows")[];
};

/** About's Acknowledgements page: whose work inspired Wren, then what Wren ships from others. */
export const acknowledgementGroups: { title: string; links: AcknowledgementLink[] }[] = [
  {
    title: strings.settings.acknowledgements.inspiration,
    links: [
      {
        id: "henrikRuscon",
        name: strings.settings.acknowledgements.henrikRuscon,
        about: strings.settings.acknowledgements.henrikRusconAbout,
        platform: ["macos"]
      },
      {
        id: "radianBrowser",
        name: strings.settings.acknowledgements.radianBrowser,
        about: strings.settings.acknowledgements.radianBrowserAbout,
        platform: ["macos"]
      }
    ]
  },
  {
    title: strings.settings.acknowledgements.openSource,
    links: [
      {
        id: "uBlockOrigin",
        name: strings.settings.acknowledgements.uBlockOrigin,
        about: strings.settings.acknowledgements.uBlockOriginAbout
      },
      {
        id: "kagiBangs",
        name: strings.settings.acknowledgements.kagiBangs,
        about: strings.settings.acknowledgements.kagiBangsAbout
      },
      {
        id: "sparkle",
        name: strings.settings.acknowledgements.sparkle,
        about: strings.settings.acknowledgements.sparkleAbout,
        platform: ["macos"]
      },
      {
        id: "velopack",
        name: strings.settings.acknowledgements.velopack,
        about: strings.settings.acknowledgements.velopackAbout,
        platform: ["windows"]
      }
    ]
  }
];

export function openSettingsLink(link: SettingsLink) {
  if (hasApp) settings.openLink(link).catch(logFailure);
}
