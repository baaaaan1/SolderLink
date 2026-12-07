<script lang="ts">
  import { tick } from 'svelte';
  import HelpTooltip from './HelpTooltip.svelte';
  import Icon from './Icon.svelte';
  import type { Locale, Messages } from './i18n';
  import { isFirmwareUid, type FirmwareProgress, type FirmwareResult } from './stationFirmware';
  import { formatUsbPort, type UsbPort } from './telemetry';

  type Props = {
    messages: Messages['firmware'];
    locale: Locale;
    nativeWindow: boolean;
    ports: UsbPort[];
    selectedPort: string;
    selectedPortLabel: string;
    portListError?: string;
    refreshing: boolean;
    canSelectPort: boolean;
    canRefreshPorts: boolean;
    monitorConnected: boolean;
    busy: boolean;
    usbBusy: boolean;
    packageName?: string;
    packageInvalid: boolean;
    progress?: FirmwareProgress;
    result?: FirmwareResult;
    error?: string;
    recoveryUid: string;
    recovery: boolean;
    onSelectPackage: (file?: File) => void;
    onSelectPort: (portName: string) => void;
    onRefreshPorts: () => void;
    onStart: () => void;
  };

  let {
    messages, locale, nativeWindow, ports, selectedPort, selectedPortLabel, portListError,
    refreshing, canSelectPort, canRefreshPorts, monitorConnected, busy, usbBusy,
    packageName, packageInvalid, progress, result, error, recoveryUid = $bindable(),
    recovery = $bindable(), onSelectPackage, onSelectPort, onRefreshPorts, onStart,
  }: Props = $props();

  let packageInput = $state<HTMLInputElement>();
  let chooseButton = $state<HTMLButtonElement>();
  let uidInput = $state<HTMLInputElement>();
  const validUid = $derived(isFirmwareUid(recoveryUid));
  const blocker = $derived(usbBusy ? messages.usbBusy :
    !packageName ? messages.chooseBeforeInstall :
    recovery ? (validUid ? undefined : messages.uidHelp) :
    selectedPort ? undefined : messages.choosePort);
  const canStart = $derived(nativeWindow && !busy && !blocker);
  const phase = $derived(progress ? messages.phases[progress.phase] : messages.preparing);
  const status = $derived(busy ? 'running' : result ? 'verified' : error ? 'failed' : 'idle');
  const transfer = $derived(busy && progress && progress.total > 0 &&
    (progress.phase === 'writing' || progress.phase === 'verifying' || progress.phase === 'reconnecting')
    ? progress : undefined);
  const number = $derived(new Intl.NumberFormat(locale));
  const percent = $derived(new Intl.NumberFormat(locale, { style: 'percent', maximumFractionDigits: 0 }));

  function removePackage() {
    onSelectPackage();
    chooseButton?.focus();
  }

  async function useRecovery(uid: string) {
    recoveryUid = uid;
    recovery = true;
    await tick();
    uidInput?.focus();
  }
</script>

<section class="instrument firmware-panel" aria-labelledby="firmware-heading">
  <header class="panel-header">
    <span class="header-icon"><Icon name="microchip" size={22} /></span>
    <div>
      <h1 id="firmware-heading">{messages.heading}</h1>
      <p>{messages.description}</p>
    </div>
  </header>

  {#if !nativeWindow}
    <p class="desktop-notice"><Icon name="info" />{messages.desktopOnly}</p>
  {:else}
    <div class="panel-body">
      <div class="setup">
        <section class="setup-group" aria-labelledby="firmware-package-heading">
          <div class="group-heading">
            <h2 id="firmware-package-heading">{messages.package}</h2>
            <HelpTooltip label={messages.packageHelpLabel} text={messages.packageHelp} />
          </div>

          <div class="package-control" data-invalid={packageInvalid}>
            <span class="package-name" data-selected={!!packageName}>
              <Icon name="clipboard-list" size={18} />
              <span class="filename" title={packageName}>{packageName ?? messages.noPackage}</span>
            </span>
            <div class="package-actions">
              <button
                class="control"
                type="button"
                disabled={busy}
                bind:this={chooseButton}
                aria-describedby={packageInvalid ? 'firmware-package-error' : undefined}
                onclick={() => packageInput?.click()}
              >{packageName ? messages.changePackage : messages.choosePackage}</button>
              {#if packageName}
                <button class="control icon-only" type="button" disabled={busy} aria-label={messages.removePackage}
                  title={messages.removePackage} onclick={removePackage}>
                  <Icon name="x" />
                </button>
              {/if}
            </div>
            <input
              type="file"
              accept=".t210"
              hidden
              disabled={busy}
              bind:this={packageInput}
              onchange={(event) => {
                const file = event.currentTarget.files?.[0];
                if (file) onSelectPackage(file);
                event.currentTarget.value = '';
              }}
            />
          </div>
          {#if packageInvalid}
            <p id="firmware-package-error" class="field-error" role="alert">{messages.invalidPackage}</p>
          {/if}
        </section>

        <section class="setup-group" aria-labelledby="firmware-target-heading">
          <div class="group-heading">
            <h2 id="firmware-target-heading">{messages.targetHeading}</h2>
            <HelpTooltip label={messages.targetHelpLabel} text={messages.targetHelp} />
          </div>

          <fieldset class="mode-control" disabled={busy}>
            <legend class="visually-hidden">{messages.updateMode}</legend>
            <label>
              <input class="visually-hidden" type="radio" name="firmware-mode" value={false} bind:group={recovery} />
              <span><Icon name="plug" />{messages.standard}</span>
            </label>
            <label>
              <input class="visually-hidden" type="radio" name="firmware-mode" value={true} bind:group={recovery} />
              <span><Icon name="usb" />{messages.recovery}</span>
            </label>
          </fieldset>

          {#if recovery}
            <div class="target-fields reveal">
              <label for="firmware-uid">{messages.uid}</label>
              <input
                class="field uid"
                id="firmware-uid"
                type="text"
                bind:this={uidInput}
                bind:value={recoveryUid}
                maxlength="12"
                autocomplete="off"
                spellcheck="false"
                aria-describedby="firmware-uid-help"
                aria-invalid={recoveryUid.length === 12 && !validUid}
                disabled={busy}
              />
              <p id="firmware-uid-help" class="hint">{messages.uidHelp}</p>
            </div>
          {:else}
            <div class="target-fields reveal">
              <label for="firmware-port">{messages.port}</label>
              <div class="port-control">
                <select class="field" id="firmware-port" value={selectedPort} disabled={!canSelectPort || !ports.length}
                  aria-describedby={monitorConnected || portListError ? 'firmware-port-help' : undefined}
                  onchange={(event) => onSelectPort(event.currentTarget.value)}>
                  <option value="" disabled>{ports.length ? messages.choosePort : messages.noPorts}</option>
                  {#if selectedPort && !ports.some((port) => port.portName === selectedPort)}
                    <option value={selectedPort}>{selectedPortLabel}</option>
                  {/if}
                  {#each ports as port (port.portName)}
                    <option value={port.portName}>{formatUsbPort(port)}</option>
                  {/each}
                </select>
                <button class="control" type="button" disabled={!canRefreshPorts} onclick={onRefreshPorts}>
                  <span class={{ refreshing }}><Icon name="refresh-cw" size={15} /></span>
                  {refreshing ? messages.refreshing : messages.refresh}
                </button>
              </div>
              {#if portListError}
                <p id="firmware-port-help" class="field-error" role="alert">{messages.portListFailed} {portListError}</p>
              {:else if monitorConnected}
                <p id="firmware-port-help" class="hint">{messages.monitorConnected}</p>
              {/if}
            </div>
          {/if}
        </section>
      </div>

      <section class="update-status" data-status={status} aria-labelledby="firmware-status-heading">
        <div class="group-heading status-heading">
          <h2 id="firmware-status-heading">{messages.statusHeading}</h2>
          <HelpTooltip label={messages.statusHelpLabel} text={messages.statusHelp} />
        </div>

        <div class="status-body">
          <span class="status-icon">
            <Icon name={status === 'verified' ? 'check' : status === 'failed' ? 'x' : 'activity'} size={20} />
          </span>
          <div class="status-detail">
            <div role="status">
              {#if busy}
                <p class="status-title">{phase}</p>
              {:else if result}
                <p class="status-title">{messages.verified}</p>
                <p class="hint">{messages.success(result.version, result.portName)}</p>
              {:else if !error}
                <p class="status-title">{messages.idle}</p>
                <p class="hint">{messages.idleHelp}</p>
              {/if}
            </div>

            {#if !busy && error}
              <div role="alert" class="reveal">
                <p class="status-title">{messages.failed}</p>
                {#if progress}<p class="hint">{messages.failedAt(phase)}</p>{/if}
                <p class="error-detail">{error}</p>
              </div>
              {#if progress?.uid}
                {@const uid = progress.uid}
                <p class="hint">{messages.retryHint(uid)}</p>
                {#if !recovery || uid !== recoveryUid.trim().toUpperCase()}
                  <button class="control" type="button" onclick={() => useRecovery(uid)}>
                    <Icon name="usb" />{messages.configureRecovery}
                  </button>
                {/if}
              {/if}
            {/if}

            {#if busy}<p class="hint">{messages.keepConnected}</p>{/if}
            {#if transfer}
              <div class="transfer">
                <progress value={transfer.written} max={transfer.total} aria-label={messages.transferLabel}></progress>
                <div class="transfer-stats" aria-hidden="true">
                  <span>{number.format(transfer.written)} / {number.format(transfer.total)} B</span>
                  <span>{percent.format(Math.floor(100 * transfer.written / transfer.total) / 100)}</span>
                </div>
              </div>
            {/if}
          </div>
        </div>
      </section>
    </div>

    <footer class="actions">
      {#if !busy && blocker}<p class="hint" id="firmware-action-help">{blocker}</p>{/if}
      <button class="control primary" type="button" disabled={!canStart}
        aria-describedby={!busy && blocker ? 'firmware-action-help' : undefined} onclick={onStart}>
        <Icon name="microchip" />
        {busy ? messages.installing : recovery ? messages.retry : messages.install}
      </button>
    </footer>
  {/if}
</section>

<style>
  .firmware-panel { --panel-inset: clamp(14px, 2.2vw, 24px); flex: none; }

  .panel-header {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 14px var(--panel-inset);
    border-bottom: 1px solid var(--border-divider);
  }

  .header-icon, .status-icon {
    display: grid;
    flex: none;
    place-items: center;
    width: 40px;
    height: 40px;
    border: 1px solid var(--border-divider);
    border-radius: var(--radius-control);
    background: var(--surface-app);
    color: var(--accent-primary);
  }

  h1 { font-size: 19px; line-height: 1.25; }
  h2 { font-size: 14px; font-weight: 600; }
  .panel-header p { margin-top: 3px; }
  .panel-header p, .hint { color: var(--text-muted); font-size: 13px; }
  .desktop-notice { display: flex; align-items: center; gap: 8px; padding: 16px var(--panel-inset); }

  .panel-body {
    display: grid;
    grid-template-columns: minmax(0, 3fr) minmax(0, 2fr);
    gap: var(--panel-inset);
    align-items: start;
    padding: 16px var(--panel-inset) 20px;
  }

  .setup, .setup-group, .target-fields { display: grid; min-width: 0; }
  .setup { gap: 16px; }
  .setup-group, .target-fields { gap: 6px; }
  .target-fields { margin-top: 6px; }
  .target-fields label { font-size: 13px; font-weight: 600; }
  .group-heading, .package-control, .port-control, .actions { display: flex; align-items: center; gap: 8px; }
  .group-heading { justify-content: space-between; }

  .package-control {
    flex-wrap: wrap;
    justify-content: space-between;
    min-height: 52px;
    padding: 8px 10px;
    border: 1px solid var(--border-default);
    border-radius: var(--radius-control);
    background: var(--surface-app);
  }

  .package-control[data-invalid='true'], .field[aria-invalid='true'] { border-color: var(--status-fault); }

  .package-name {
    display: flex;
    flex: 1 1 180px;
    align-items: center;
    gap: 8px;
    min-width: 0;
    color: var(--text-muted);
    font-size: 13px;
  }

  .package-name[data-selected='true'] { color: var(--text-primary); font-family: var(--font-measured); }
  .package-name :global(svg) { color: var(--accent-primary); }
  .filename {
    display: -webkit-box;
    overflow: hidden;
    overflow-wrap: anywhere;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }
  .package-actions { display: flex; flex: none; gap: 6px; margin-inline-start: auto; }

  .control, .field {
    min-height: 34px;
    padding: 5px 10px;
    border: 1px solid var(--border-default);
    border-radius: var(--radius-control);
    background: var(--surface-app);
    color: var(--text-primary);
    font: inherit;
    font-size: 13px;
  }

  .control { display: inline-flex; align-items: center; justify-content: center; gap: 6px; font-weight: 600; }
  .icon-only { width: 34px; padding: 0; }
  .control:hover:not(:disabled) { background: var(--surface-hover); }
  .control:disabled, .mode-control:disabled, .field:disabled { opacity: 0.58; cursor: default; }
  .port-control .control { flex: none; }
  .port-control .field { flex: 1; width: 0; min-width: 0; text-overflow: ellipsis; }
  .uid { width: min(100%, 240px); font-family: var(--font-measured); text-transform: uppercase; }
  .field-error, .error-detail { color: var(--status-fault); font-size: 13px; overflow-wrap: anywhere; }

  .mode-control {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 4px;
    min-width: 0;
    margin: 0;
    padding: 3px;
    border: 1px solid var(--border-default);
    border-radius: var(--radius-control);
    background: var(--surface-app);
  }

  .mode-control label span {
    display: flex;
    justify-content: center;
    align-items: center;
    gap: 6px;
    height: 100%;
    min-height: 30px;
    padding: 4px;
    border-radius: var(--radius-control);
    color: var(--text-muted);
    font-size: 13px;
    font-weight: 600;
    text-align: center;
    cursor: pointer;
  }

  .mode-control label:hover input:not(:disabled, :checked) + span { background: var(--surface-hover); }
  .mode-control input:disabled + span { cursor: default; }
  .mode-control input:checked + span {
    background: var(--surface-selected);
    color: var(--accent-primary);
    box-shadow: inset 0 0 0 1px var(--accent-primary);
  }
  .mode-control input:focus-visible + span { outline: 2px solid var(--focus-ring); outline-offset: 2px; }

  .update-status {
    min-width: 0;
    border: 1px solid var(--border-default);
    border-radius: var(--radius-control);
    background: var(--surface-app);
  }

  .status-heading { padding: 4px 10px 4px 14px; border-bottom: 1px solid var(--border-divider); }
  .status-body { display: flex; align-items: flex-start; gap: 10px; padding: 14px; }
  .status-icon { width: 34px; height: 34px; background: var(--surface-panel); }
  .update-status[data-status='idle'] .status-icon { color: var(--text-muted); }
  .update-status[data-status='verified'] .status-icon { color: var(--status-connected); }
  .update-status[data-status='failed'] .status-icon { color: var(--status-fault); }
  .status-detail { display: grid; flex: 1; gap: 8px; min-width: 0; overflow-wrap: anywhere; }
  .status-detail .control { justify-self: start; }
  .status-title { font-size: 14px; font-weight: 600; }
  .status-title + p, .error-detail { margin-top: 4px; }
  .transfer { display: grid; gap: 4px; }
  .transfer progress {
    appearance: none;
    width: 100%;
    height: 6px;
    overflow: hidden;
    border: 0;
    border-radius: var(--radius-control);
    background: var(--surface-hover);
  }
  .transfer progress::-webkit-progress-bar { background: var(--surface-hover); }
  .transfer progress::-webkit-progress-value { background: var(--accent-primary); }
  .transfer progress::-moz-progress-bar { background: var(--accent-primary); }
  .transfer-stats { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 2px 8px; color: var(--text-muted); font: 12px var(--font-measured); }

  .actions { flex-wrap: wrap; padding: 12px var(--panel-inset); border-top: 1px solid var(--border-divider); }
  .actions .hint { flex: 1 1 170px; }
  .primary { margin-inline-start: auto; border-color: var(--accent-primary); background: var(--accent-primary); color: var(--text-on-accent); }
  .primary:hover:not(:disabled) { background: color-mix(in oklch, var(--accent-primary), var(--surface-panel) 13%); }

  @media (width < 720px) {
    .panel-body { grid-template-columns: minmax(0, 1fr); }
  }

  @media (prefers-reduced-motion: no-preference) {
    .control, .mode-control label span { transition: background-color var(--motion-fast), color var(--motion-fast); }
    .reveal { animation: reveal var(--motion-fast) ease-out; }
    .refreshing { animation: rotate 1s linear infinite; }
    @keyframes reveal { from { opacity: 0.5; transform: translateY(3px); } }
    @keyframes rotate { to { transform: rotate(1turn); } }
  }
</style>
