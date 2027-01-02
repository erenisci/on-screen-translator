import { describe, expect, it } from 'vitest';
import { remedyButton } from './remedy';

describe('remedyButton', () => {
  it('has one button for each remedy and none without one', () => {
    expect(remedyButton('try_again')?.label).toBe('action.tryAgain');
    expect(remedyButton('open_settings')?.label).toBe('action.openSettings');
    expect(remedyButton('open_language_settings')?.label).toBe('action.openLanguageSettings');
    expect(remedyButton('change_shortcut')?.label).toBe('notice.changeShortcut');
    expect(remedyButton(undefined)).toBeNull();
  });

  it('becomes Try again after Settings were seen, and only then', () => {
    expect(remedyButton('open_settings', true)).toEqual({
      remedy: 'try_again',
      label: 'action.tryAgain',
    });
    expect(remedyButton('change_shortcut', true)?.remedy).toBe('change_shortcut');
    expect(remedyButton(undefined, true)).toBeNull();
  });
});
