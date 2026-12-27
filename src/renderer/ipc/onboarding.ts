import { migrateCalls } from "./client";
import { hasApp } from "./link";

/**
 * Bringing things over in the onboarding window, as on wren://migrate. Each profile lands in a new
 * one of its name, and the empty profile Wren started on goes once they
 * have. With no app, every call fails, and nothing is heard.
 */
export const onboardingMigrate = migrateCalls({
  invoke: (call, args) => (hasApp ? wren.invoke(call, args) : Promise.reject(new Error("There is no app."))),
  on: (event, listener) => (hasApp ? wren.on(event, listener) : () => {})
});
