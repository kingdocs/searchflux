import { beforeEach, describe, expect, it } from 'vitest';
import { getStoredEventsTabEnabled, persistEventsTabEnabled } from '../eventsTabPreference';

const KEY = 'cardinal.eventsTabEnabled';

describe('eventsTabPreference', () => {
  beforeEach(() => {
    window.localStorage.clear();
  });

  it('defaults to visible when nothing is stored', () => {
    expect(getStoredEventsTabEnabled()).toBe(true);
  });

  it('stays visible for unexpected stored values', () => {
    window.localStorage.setItem(KEY, 'garbage');
    expect(getStoredEventsTabEnabled()).toBe(true);
  });

  it('hides the tab only when explicitly turned off', () => {
    persistEventsTabEnabled(false);
    expect(window.localStorage.getItem(KEY)).toBe('false');
    expect(getStoredEventsTabEnabled()).toBe(false);
  });

  it('can be turned back on', () => {
    persistEventsTabEnabled(false);
    persistEventsTabEnabled(true);
    expect(getStoredEventsTabEnabled()).toBe(true);
  });
});
