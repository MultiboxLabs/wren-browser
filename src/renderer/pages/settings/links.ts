import { hasApp, settings, type SettingsLink } from "@/ipc";
import { strings } from "@/strings";

export const aboutLinks: { id: SettingsLink; name: string }[] = [
  { id: "releaseNotes", name: strings.settings.about.releaseNotes },
  { id: "reportProblem", name: strings.settings.about.reportProblem },
  { id: "repository", name: strings.settings.about.repository }
];

export function openSettingsLink(link: SettingsLink) {
  if (hasApp) settings.openLink(link).catch(() => {});
}
