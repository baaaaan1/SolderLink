<script lang="ts">
  import type { Messages } from './i18n';
  import { formatShortcut, shortcuts, type Shortcut } from './shortcuts';

  let { messages, windowSizeCommands }: {
    messages: Messages;
    windowSizeCommands: readonly { label: string; shortcut: Shortcut }[];
  } = $props();
  let dialog: HTMLDialogElement;

  const labels = $derived(messages.titleBar);
  const groups = $derived([
    {
      label: labels.menus.view,
      entries: [
        { label: messages.views.monitor, keys: shortcuts.monitor },
        { label: messages.views.firmware, keys: shortcuts.firmware },
        { label: messages.shortcuts.togglePause, keys: shortcuts.pause },
        { label: messages.shortcuts.toggleDiagnostics, keys: shortcuts.diagnostics },
      ],
    },
    {
      label: labels.menus['window-size'],
      entries: windowSizeCommands.map(({ label, shortcut }) => ({ label, keys: shortcut })),
    },
    {
      label: labels.menus.connection,
      entries: [
        { label: `${labels.refresh} ${labels.menus.ports}`, keys: shortcuts.refresh },
        { label: labels.connect, keys: shortcuts.connect },
        { label: labels.disconnect, keys: shortcuts.disconnect },
      ],
    },
    {
      label: labels.menus.help,
      entries: [
        { label: messages.shortcuts.focusMenu, keys: shortcuts.focusMenu },
        { label: labels.keyboardShortcuts, keys: shortcuts.help },
        { label: labels.checkForUpdates, keys: shortcuts.checkForUpdates },
      ],
    },
  ]);

  export function open() {
    dialog.showModal();
  }
</script>

<dialog class="app-dialog shortcuts-dialog" aria-labelledby="shortcuts-title" bind:this={dialog}>
  <header class="dialog-header">
    <h2 id="shortcuts-title">{labels.keyboardShortcuts}</h2>
  </header>
  <div class="dialog-body shortcut-groups">
    {#each groups as group (group.label)}
      <section>
        <h3>{group.label}</h3>
        <dl>
          {#each group.entries as entry (entry.keys)}
            <div class="shortcut-row">
              <dt>{entry.label}</dt>
              <dd><kbd>{formatShortcut(entry.keys)}</kbd></dd>
            </div>
          {/each}
        </dl>
      </section>
    {/each}
  </div>
  <form class="dialog-footer" method="dialog">
    <button type="submit">{messages.about.close}</button>
  </form>
</dialog>

<style>
  .shortcuts-dialog { --dialog-width: 420px; }
  h2 { font-size: 18px; }
  h3 { margin-block-end: 4px; color: var(--text-muted); font-size: 13px; }
  .shortcut-groups { display: grid; align-content: start; gap: 12px; }
  .shortcut-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: baseline;
    gap: 12px;
    padding-block: 5px;
    border-block-end: 1px solid var(--border-divider);
    font-size: 13px;
  }
  dt { overflow-wrap: anywhere; }
  kbd { font: 12px/1.3 var(--font-measured); white-space: nowrap; }
  .dialog-footer { justify-content: flex-end; }
</style>
