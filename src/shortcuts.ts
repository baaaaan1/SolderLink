export const shortcuts = {
  monitor: 'Control+1',
  firmware: 'Control+2',
  refresh: 'Control+Shift+L',
  connect: 'Control+Shift+K',
  disconnect: 'Control+Shift+X',
  pause: 'Control+Shift+P',
  diagnostics: 'Control+Shift+D',
  focusMenu: 'F10',
  help: 'F1',
  checkForUpdates: 'Control+Shift+U',
} as const;

export const windowSizeShortcuts = {
  mini: 'Control+Shift+1',
  compact: 'Control+Shift+2',
  default: 'Control+Shift+3',
  large: 'Control+Shift+4',
} as const;

export type Shortcut =
  | typeof shortcuts[keyof typeof shortcuts]
  | typeof windowSizeShortcuts[keyof typeof windowSizeShortcuts];

export function formatShortcut(shortcut: Shortcut): string {
  return shortcut.replace('Control+', 'Ctrl+');
}

export function shortcutForEvent(event: KeyboardEvent): string | undefined {
  if (event.defaultPrevented || event.isComposing || event.altKey || event.metaKey || event.getModifierState('AltGraph')) return;

  if (event.ctrlKey && event.composedPath().some((target) =>
    target instanceof HTMLElement && (target.isContentEditable || target.matches('input, textarea, select')))) return;

  let key = event.key;
  // Shift can replace the number row's key value with a symbol.
  if (event.shiftKey && /^Digit[0-9]$/.test(event.code)) key = event.code.slice(-1);
  else if (key.length === 1) key = key.toUpperCase();

  return `${event.ctrlKey ? 'Control+' : ''}${event.shiftKey ? 'Shift+' : ''}${key}`;
}
