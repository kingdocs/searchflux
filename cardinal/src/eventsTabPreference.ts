const EVENTS_TAB_ENABLED_STORAGE_KEY = 'cardinal.eventsTabEnabled';

// The Events tab is visible by default (preserving existing behaviour).
// Only an explicit 'false' hides it — absent or corrupt values stay visible.
export const getStoredEventsTabEnabled = (): boolean => {
  const stored = window.localStorage.getItem(EVENTS_TAB_ENABLED_STORAGE_KEY);
  return stored !== 'false';
};

export const persistEventsTabEnabled = (enabled: boolean): void => {
  try {
    window.localStorage.setItem(EVENTS_TAB_ENABLED_STORAGE_KEY, enabled ? 'true' : 'false');
  } catch {
    // Ignore storage failures.
  }
};
