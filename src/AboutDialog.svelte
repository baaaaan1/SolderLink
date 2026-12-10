<script lang="ts">
  import { invoke, isTauri } from '@tauri-apps/api/core';
  import appLogo from '../src-tauri/icons/icon.ico?no-inline';
  import Icon from './Icon.svelte';
  import type { Messages } from './i18n';

  let { version, messages, onCheckForUpdates }: {
    version: string;
    messages: Messages['about'];
    onCheckForUpdates: () => void;
  } = $props();
  const repository = 'baaaaan1/SolderLink';
  const repositoryUrl = `https://github.com/${repository}`;
  let dialog: HTMLDialogElement;
  let repositoryError = $state(false);

  export function open() {
    repositoryError = false;
    dialog.showModal();
  }

  async function openRepository(event: MouseEvent) {
    if (!isTauri()) return;

    event.preventDefault();
    repositoryError = false;
    try {
      await invoke<void>('open_project_repository');
    } catch {
      repositoryError = true;
    }
  }

  function checkForUpdates() {
    dialog.close();
    onCheckForUpdates();
  }
</script>

<dialog class="app-dialog about-dialog" aria-labelledby="about-title" aria-describedby="about-description" bind:this={dialog}>
  <div class="about-content">
    <header class="about-header">
      <img class="about-logo" src={appLogo} width="52" height="52" alt="" />
      <div>
        <h2 id="about-title">SolderLink</h2>
        <p class="about-version">{messages.version} {version}</p>
      </div>
      <form method="dialog">
        <button class="about-close" type="submit" aria-label={messages.closeAbout} title={messages.close}>
          <Icon name="x" size={18} />
        </button>
      </form>
    </header>

    <p id="about-description">{messages.description}</p>

    <dl class="about-modes">
      <div>
        <dt><Icon name="usb" /> Live USB</dt>
        <dd>{messages.liveDescription}</dd>
      </div>
      <div>
        <dt><Icon name="flask-conical" /> Mock</dt>
        <dd>{messages.mockDescription}</dd>
      </div>
    </dl>

    <footer class="about-actions">
      <a class="repository-link" href={repositoryUrl} target="_blank" rel="noopener noreferrer" onclick={openRepository}>
        <Icon name="external-link" />
        <span><strong>GitHub</strong><small>{repository}</small></span>
      </a>
      <button class="about-update" type="button" onclick={checkForUpdates}>
        <Icon name="refresh-cw" />
        {messages.checkForUpdates}
      </button>
    </footer>

    {#if repositoryError}
      <p class="repository-error" role="alert">{messages.repositoryError}</p>
    {/if}
  </div>
</dialog>

<style>
  .about-dialog {
    --about-space: clamp(12px, 3vw, 20px);
    width: min(440px, calc(100% - 24px));
    max-height: calc(100dvh - 24px);
    padding: var(--about-space);
    overflow: auto;
  }

  .about-content { display: grid; gap: var(--about-space); }

  .about-header {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: 12px;
  }

  .about-logo { display: block; width: clamp(40px, 12vw, 52px); height: auto; }
  .about-header h2 { font-size: 22px; line-height: 1.1; }

  .about-version {
    margin-top: 4px;
    color: var(--text-muted);
    font: 12px/1.4 var(--font-measured);
    overflow-wrap: anywhere;
  }

  .about-header form { align-self: start; margin: 0; }
  .about-close { display: grid; width: 32px; height: 32px; padding: 0; place-items: center; }
  #about-description { margin: 0; font-size: 14px; }

  .about-modes {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 140px), 1fr));
    border: 1px solid var(--border-divider);
    border-radius: var(--radius-control);
    background: var(--surface-app);
  }

  .about-modes > div { min-width: 0; padding: 9px 10px; }

  .about-modes dt {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--accent-primary);
    font-size: 13px;
    font-weight: 600;
  }

  .about-modes dd { margin-top: 3px; color: var(--text-muted); font-size: 12px; }

  .about-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px 12px;
  }

  .repository-link,
  .about-update {
    display: inline-flex;
    min-height: 36px;
    align-items: center;
    gap: 8px;
    border-radius: var(--radius-control);
    font-size: 13px;
  }

  .repository-link { padding: 4px 8px; color: var(--accent-primary); text-decoration: none; }
  .repository-link:hover { background: var(--surface-hover); }
  .repository-link:hover strong { text-decoration: underline; text-underline-offset: 2px; }
  .repository-link small { display: block; color: var(--text-muted); font-size: 11px; overflow-wrap: anywhere; }
  .about-update { padding: 5px 10px; }
  .repository-error { margin: 0; color: var(--status-fault); font-size: 12px; }
</style>
