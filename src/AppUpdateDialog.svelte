<script lang="ts">
  import { Channel, invoke } from '@tauri-apps/api/core';
  import { onDestroy } from 'svelte';
  import type { UpdatePhase } from './dialogMessages';
  import Icon from './Icon.svelte';
  import type { Locale, Messages } from './i18n';

  type UpdateInfo = { version: string; notes: string | null };
  type UpdateCheck =
    | { status: 'unavailable' | 'current' }
    | ({ status: 'available' } & UpdateInfo);
  type DownloadProgress =
    | { type: 'started'; totalBytes: number | null }
    | { type: 'progress'; downloadedBytes: number };
  let { version, nativeWindow, locale, messages }: {
    version: string;
    nativeWindow: boolean;
    locale: Locale;
    messages: Messages['update'];
  } = $props();
  let dialog: HTMLDialogElement;
  let phase = $state<UpdatePhase>('idle');
  let update = $state<UpdateInfo | null>(null);
  let error = $state('');
  let totalBytes = $state<number | null>(null);
  let downloadedBytes = $state(0);
  let progressChannel: Channel<DownloadProgress> | undefined;

  const busy = $derived(phase === 'checking' || phase === 'downloading' || phase === 'installing');
  const action = $derived.by(() => {
    switch (phase) {
      case 'check-error': return { label: messages.retryCheck, run: checkForUpdates, icon: 'refresh-cw' } as const;
      case 'available': return { label: messages.download, run: downloadUpdate, icon: 'download' } as const;
      case 'download-error': return { label: messages.retryDownload, run: downloadUpdate, icon: 'download' } as const;
      case 'ready': return { label: messages.installAndRestart, run: installUpdate, icon: 'rotate-ccw' } as const;
      case 'install-error': return { label: messages.retryInstall, run: installUpdate, icon: 'rotate-ccw' } as const;
      default: return undefined;
    }
  });
  const status = $derived(messages.status[phase]);
  const failed = $derived(phase === 'check-error' || phase === 'download-error' || phase === 'install-error');
  const statusIcon = $derived(busy ? 'loader-circle' : failed ? 'triangle-exclamation-point' :
    phase === 'current' || phase === 'ready' ? 'circle-check' : phase === 'available' ? 'download' : 'info');
  const releaseNotes = $derived(update?.notes?.trim());
  const downloadPercent = $derived(totalBytes ? Math.min(100, Math.floor(100 * downloadedBytes / totalBytes)) : null);
  const downloadSize = $derived(new Intl.NumberFormat(locale, {
    style: 'unit', unit: 'megabyte', maximumFractionDigits: 1,
  }));
  const downloadPercentage = $derived(new Intl.NumberFormat(locale, { style: 'percent' }));

  export function open() {
    dialog.showModal();
    if (!nativeWindow) {
      phase = 'unavailable';
    } else if (!busy && phase !== 'unavailable' && phase !== 'ready' && phase !== 'install-error') {
      void checkForUpdates();
    }
  }

  function detachProgress() {
    if (progressChannel) progressChannel.onmessage = () => {};
    progressChannel = undefined;
  }

  onDestroy(detachProgress);

  function showError(failedPhase: UpdatePhase, failure: unknown) {
    const detail = failure instanceof Error ? failure.message : typeof failure === 'string' ? failure : '';
    error = detail.trim();
    phase = failedPhase;
  }

  async function checkForUpdates() {
    phase = 'checking';
    error = '';
    update = null;
    try {
      const result = await invoke<UpdateCheck>('check_app_update');
      if (result.status === 'available') update = result;
      phase = result.status;
    } catch (failure) {
      showError('check-error', failure);
    }
  }

  async function downloadUpdate() {
    phase = 'downloading';
    error = '';
    totalBytes = null;
    downloadedBytes = 0;
    const onProgress = new Channel<DownloadProgress>((event) => {
      if (event.type === 'started') totalBytes = event.totalBytes;
      else downloadedBytes = event.downloadedBytes;
    });
    progressChannel = onProgress;
    try {
      await invoke<void>('download_app_update', { onProgress });
      phase = 'ready';
    } catch (failure) {
      showError('download-error', failure);
    } finally {
      detachProgress();
    }
  }

  async function installUpdate() {
    phase = 'installing';
    error = '';
    try {
      await invoke<void>('install_app_update');
    } catch (failure) {
      showError('install-error', failure);
    }
  }
</script>

<dialog
  class="app-dialog app-update-dialog"
  aria-labelledby="app-update-title"
  bind:this={dialog}
  oncancel={(event) => { if (phase === 'installing') event.preventDefault(); }}
>
  <header class="dialog-header update-header">
    <div class="update-icon"><Icon name="download" size={20} /></div>
    <h2 id="app-update-title">{messages.title}</h2>
  </header>

  <div class="dialog-body">
    <dl class="update-versions">
      <div>
        <dt>{messages.installedVersion}</dt>
        <dd>{version}</dd>
      </div>
      {#if update}
        <div class="available-version">
          <dt>{messages.availableVersion}</dt>
          <dd>{update.version}</dd>
        </div>
      {/if}
    </dl>

    <div class={['update-status', { failed, current: phase === 'current' || phase === 'ready' }]} role="status" aria-atomic="true">
      <span class={['status-icon', { spinning: busy }]}>
        <Icon name={statusIcon} />
      </span>
      <div>
        <h3>{status.title}</h3>
        {#if status.description}<p>{status.description}</p>{/if}
      </div>
    </div>

    {#if phase === 'downloading'}
      <div class="download-progress">
        <progress aria-label={messages.downloadProgress} max="100" value={downloadPercent ?? undefined}></progress>
        <span>{downloadPercent === null ? downloadSize.format(downloadedBytes / 1_000_000) : downloadPercentage.format(downloadPercent / 100)}</span>
      </div>
    {/if}

    {#if error}
      <details class="update-error">
        <summary>{messages.technicalDetails}</summary>
        <p>{error}</p>
      </details>
    {/if}

    {#if releaseNotes}
      <section class="release-notes" aria-labelledby="release-notes-title">
        <h3 id="release-notes-title">{messages.releaseNotes}</h3>
        <p>{releaseNotes}</p>
      </section>
    {/if}
  </div>

  <footer class="dialog-footer update-actions">
    <button type="button" disabled={phase === 'installing'} onclick={() => dialog.close()}>
      {phase === 'available' || phase === 'ready' ? messages.later : messages.close}
    </button>
    {#if action}
      <button class="update-primary" type="button" onclick={action.run}>
        <Icon name={action.icon} />
        {action.label}
      </button>
    {/if}
  </footer>
</dialog>

<style>
  .app-update-dialog { --dialog-width: 460px; }
  .update-header { display: flex; align-items: center; gap: 12px; }
  .update-header h2 { font-size: 19px; font-weight: 650; }

  .update-icon {
    display: grid;
    flex: 0 0 36px;
    height: 36px;
    place-items: center;
    border-radius: var(--radius-control);
    background: color-mix(in srgb, var(--accent-primary) 13%, var(--surface-panel));
    color: var(--accent-primary);
  }

  .update-versions {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 132px), 1fr));
    border: 1px solid var(--border-divider);
    border-radius: var(--radius-control);
    background: var(--surface-app);
  }

  .update-versions > div { min-width: 0; padding: 9px 12px; }
  .update-versions dt { color: var(--text-muted); font-size: 12px; }
  .update-versions dd { font: 600 14px/1.45 var(--font-measured); overflow-wrap: anywhere; }
  .available-version dd { color: var(--accent-primary); }

  .update-status {
    display: flex;
    align-items: flex-start;
    gap: 9px;
    margin-top: 14px;
  }

  .status-icon { flex: 0 0 16px; margin-top: 3px; color: var(--accent-primary); }
  .current .status-icon { color: var(--status-connected); }
  .failed .status-icon { color: var(--status-fault); }

  .update-status h3, .release-notes h3 { margin: 0; font-size: 14px; font-weight: 600; }
  .update-status p, .update-error p, .release-notes p {
    margin-top: 4px;
    color: var(--text-muted);
    font-size: 13px;
    overflow-wrap: anywhere;
  }

  .update-error { margin: 8px 0 0 25px; color: var(--text-muted); font-size: 13px; }
  .update-error summary { width: fit-content; cursor: pointer; }

  .download-progress {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-top: 10px;
    color: var(--text-muted);
    font-size: 13px;
    font-variant-numeric: tabular-nums;
  }

  .download-progress progress {
    flex: 1;
    width: 0;
    height: 8px;
    accent-color: var(--accent-primary);
  }

  .release-notes {
    margin-top: 16px;
    padding-top: 12px;
    border-top: 1px solid var(--border-divider);
  }

  .release-notes p {
    white-space: pre-wrap;
  }

  .update-actions {
    justify-content: flex-end;
  }

  .update-actions button {
    max-width: 100%;
    overflow-wrap: anywhere;
    font-size: 13px;
    font-weight: 600;
  }

  button.update-primary {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border-color: var(--accent-primary);
    background: var(--accent-primary);
    color: var(--text-on-accent);
  }

  .update-actions .update-primary:hover:not(:disabled) {
    background: color-mix(in srgb, var(--accent-primary) 90%, var(--surface-app));
  }
  .update-actions .update-primary:active:not(:disabled) {
    background: color-mix(in srgb, var(--accent-primary) 82%, var(--surface-app));
  }

  .update-actions button:disabled { cursor: default; opacity: 0.6; }

  @media (height <= 380px) {
    .update-status { margin-top: 10px; }
    .release-notes { margin-top: 10px; padding-top: 8px; }
  }

  @media (prefers-reduced-motion: no-preference) {
    .spinning { animation: spin 1s linear infinite; }
    @keyframes spin { to { transform: rotate(360deg); } }
  }
</style>
