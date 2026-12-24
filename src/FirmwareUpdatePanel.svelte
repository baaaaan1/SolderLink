<script lang="ts">
  import { tick } from 'svelte';
  import HelpTooltip from './HelpTooltip.svelte';
  import Icon from './Icon.svelte';
  import type { Locale, Messages } from './i18n';
  import {
    isFirmwareUid, type FirmwareError, type FirmwarePackageSelectionError, type FirmwareProgress, type FirmwareResult,
  } from './stationFirmware';
  import { formatFirmwareIdentity, formatUsbPort, type UsbPort } from './telemetry';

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
    validating: boolean;
    usbBusy: boolean;
    packageName?: string;
    packageSelectionError?: FirmwarePackageSelectionError;
    progress?: FirmwareProgress;
    result?: FirmwareResult;
    error?: FirmwareError;
    recoveryUid: string;
    recovery: boolean;
    serialHistory: string[];
    serialHistoryError: boolean;
    unsavedSerial?: string;
    serialBackupRequired: boolean;
    onSelectPackage: (file?: File) => void;
    onSelectPort: (portName: string) => void;
    onRefreshPorts: () => void;
    onRefreshSerialHistory: () => void;
    onStart: () => void;
    onContinueWithoutSaving: () => void;
  };

  let {
    messages, locale, nativeWindow, ports, selectedPort, selectedPortLabel, portListError,
    refreshing, canSelectPort, canRefreshPorts, monitorConnected, busy, validating, usbBusy,
    packageName, packageSelectionError, progress, result, error, recoveryUid = $bindable(),
    recovery = $bindable(), serialHistory, serialHistoryError, unsavedSerial, serialBackupRequired,
    onSelectPackage, onSelectPort, onRefreshPorts, onRefreshSerialHistory, onStart, onContinueWithoutSaving,
  }: Props = $props();

  let packageInput = $state<HTMLInputElement>();
  let chooseButton = $state<HTMLButtonElement>();
  let uidInput = $state<HTMLInputElement>();
  let serialCopy = $state<{ serial: string; result: 'copied' | 'failed' }>();
  const validUid = $derived(isFirmwareUid(recoveryUid));
  const normalizedUid = $derived(recoveryUid.trim().toUpperCase());
  const selectedSavedSerial = $derived(serialHistory.includes(normalizedUid) ? normalizedUid : '');
  const copyResult = $derived(serialCopy?.serial === unsavedSerial ? serialCopy?.result : undefined);
  const blocker = $derived(usbBusy ? messages.usbBusy :
    !packageName ? messages.chooseBeforeInstall :
    recovery ? (validUid ? undefined : messages.chooseUid) :
    selectedPort ? undefined : ports.length ? messages.choosePort : messages.connectStation);
  const canStart = $derived(nativeWindow && !busy && !blocker);
  const phase = $derived(progress ? messages.phases[progress.phase] : validating ? messages.validating : messages.preparing);
  const status = $derived(busy ? 'running' : result ? 'verified' : error ? 'failed' : serialBackupRequired ? 'backup' : 'idle');
  const statusTitle = $derived({
    running: phase, verified: messages.verified, failed: messages.failed, backup: messages.backupStatus,
    idle: blocker ? messages.idle : messages.ready,
  }[status]);
  const statusIcon = $derived(({
    running: 'loader-circle', verified: 'circle-check', failed: 'triangle-exclamation-point',
    backup: 'shield-exclamation-point', idle: blocker ? 'info' : 'circle-check',
  } as const)[status]);
  const installTip = $derived(validating ? messages.validating : busy ? messages.keepConnected : blocker ??
    (serialBackupRequired ? messages.retrySavingSerialTip : messages.installTip));
  const portBusyTip = $derived(busy ? messages.keepConnected : refreshing ? messages.refreshing :
    usbBusy ? messages.usbBusy : undefined);
  const portTip = $derived(portBusyTip ?? (monitorConnected ? messages.monitorConnected :
    ports.length ? messages.portTip : messages.connectStation));
  const refreshTip = $derived(portBusyTip ?? (!canRefreshPorts && monitorConnected ?
    messages.monitorConnected : messages.refreshPortsTip));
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

  async function copySerial(serial: string) {
    try {
      await navigator.clipboard.writeText(serial);
      serialCopy = { serial, result: 'copied' };
    } catch {
      serialCopy = { serial, result: 'failed' };
    }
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
            <h2 id="firmware-package-heading"><Icon name="package-open" />{messages.package}</h2>
            <HelpTooltip label={messages.packageHelpLabel} text={messages.packageHelp} />
          </div>

          <div class="package-control" data-invalid={!!packageSelectionError}>
            <span class="filename" data-selected={!!packageName} title={packageName}>
              {packageName ?? messages.noPackage}
            </span>
            <div class="package-actions">
              <HelpTooltip text={busy ? messages.keepConnected : packageName ? messages.changePackageTip : messages.packageHelp}>
                {#snippet children(id)}
                  <button class="control" type="button" disabled={busy} bind:this={chooseButton}
                    aria-describedby={id + (packageSelectionError ? ' firmware-package-error' : '')}
                    onclick={() => packageInput?.click()}>
                    <Icon name="folder-open" size={15} />
                    {packageName ? messages.changePackage : messages.choosePackage}
                  </button>
                {/snippet}
              </HelpTooltip>
              {#if packageName}
                <HelpTooltip text={busy ? messages.keepConnected : messages.removePackageTip}>
                  {#snippet children(id)}
                    <button class="control icon-only" type="button" disabled={busy}
                      aria-label={messages.removePackage} aria-describedby={id} onclick={removePackage}>
                      <Icon name="x" />
                    </button>
                  {/snippet}
                </HelpTooltip>
              {/if}
            </div>
            <input type="file" accept=".t210" hidden disabled={busy} bind:this={packageInput}
              onchange={(event) => {
                const file = event.currentTarget.files?.[0];
                if (file) onSelectPackage(file);
                event.currentTarget.value = '';
              }}
            />
          </div>
          {#if packageSelectionError}
            <p id="firmware-package-error" class="field-error" role="alert">{messages.packageSelectionErrors[packageSelectionError]}</p>
          {/if}
        </section>

        <section class="setup-group" aria-labelledby="firmware-target-heading">
          <div class="group-heading">
            <h2 id="firmware-target-heading"><Icon name="target" />{messages.targetHeading}</h2>
            <HelpTooltip label={messages.targetHelpLabel} text={messages.targetHelp} />
          </div>

          <fieldset class="mode-control" disabled={busy}>
            <legend class="visually-hidden">{messages.updateMode}</legend>
            <HelpTooltip text={busy ? messages.keepConnected : messages.standardTip}>
              {#snippet children(id)}
                <label>
                  <input class="visually-hidden" type="radio" name="firmware-mode" value={false}
                    aria-describedby={id} bind:group={recovery} />
                  <span><Icon name="plug" />{messages.standard}</span>
                </label>
              {/snippet}
            </HelpTooltip>
            <HelpTooltip text={busy ? messages.keepConnected : messages.recoveryTip}>
              {#snippet children(id)}
                <label>
                  <input class="visually-hidden" type="radio" name="firmware-mode" value={true}
                    aria-describedby={id} bind:group={recovery} />
                  <span><Icon name="rotate-ccw" />{messages.recovery}</span>
                </label>
              {/snippet}
            </HelpTooltip>
          </fieldset>

          {#if recovery}
            <div class="target-fields recovery-fields">
              <div class="field-group">
                <label for="firmware-uid">{messages.uid}</label>
                <HelpTooltip text={busy ? messages.keepConnected : undefined}>
                  {#snippet children(id)}
                    <input class="field uid" id="firmware-uid" type="text" bind:this={uidInput}
                      bind:value={recoveryUid} maxlength="12" autocomplete="off" spellcheck="false"
                      aria-describedby={busy ? id : 'firmware-uid-help'}
                      aria-invalid={recoveryUid.length === 12 && !validUid} disabled={busy}
                    />
                  {/snippet}
                </HelpTooltip>
                <p id="firmware-uid-help" class="hint">{messages.uidHelp}</p>
              </div>

              {#if serialHistory.length}
                <div class="field-group">
                  <label for="firmware-saved-serial">{messages.savedSerials}</label>
                  <HelpTooltip text={busy ? messages.keepConnected : messages.savedSerialTip}>
                    {#snippet children(id)}
                      <select class="field serial-picker" id="firmware-saved-serial" value={selectedSavedSerial}
                        disabled={busy} aria-describedby={id} onchange={(event) => recoveryUid = event.currentTarget.value}>
                        <option value="" disabled>{messages.chooseSavedSerial}</option>
                        {#each serialHistory as serial (serial)}
                          <option value={serial}>{serial}</option>
                        {/each}
                      </select>
                    {/snippet}
                  </HelpTooltip>
                </div>
              {/if}

              {#if serialHistoryError}
                <div class="inline-notice">
                  <p class="field-error" role="alert">{messages.serialHistoryFailed}</p>
                  <HelpTooltip text={busy ? messages.keepConnected : messages.refreshHistoryTip}>
                    {#snippet children(id)}
                      <button class="control icon-only" type="button" disabled={busy}
                        aria-label={messages.refresh} aria-describedby={id} onclick={onRefreshSerialHistory}>
                        <Icon name="refresh-cw" />
                      </button>
                    {/snippet}
                  </HelpTooltip>
                </div>
              {/if}
            </div>
          {:else}
            <div class="target-fields field-group">
              <label for="firmware-port">{messages.port}</label>
              <div class="port-control">
                <HelpTooltip text={portTip}>
                  {#snippet children(id)}
                    <select class="field" id="firmware-port" value={selectedPort} disabled={!canSelectPort || !ports.length}
                      aria-describedby={id + (portListError ? ' firmware-port-error' : '')}
                      onchange={(event) => onSelectPort(event.currentTarget.value)}>
                      <option value="" disabled>{ports.length ? messages.choosePort : messages.noPorts}</option>
                      {#if selectedPort && !ports.some((port) => port.portName === selectedPort)}
                        <option value={selectedPort}>{selectedPortLabel}</option>
                      {/if}
                      {#each ports as port (port.portName)}
                        <option value={port.portName}>{formatUsbPort(port)}</option>
                      {/each}
                    </select>
                  {/snippet}
                </HelpTooltip>
                <HelpTooltip text={refreshTip}>
                  {#snippet children(id)}
                    <button class="control icon-only" type="button" disabled={!canRefreshPorts}
                      aria-label={refreshing ? messages.refreshing : messages.refresh} aria-describedby={id} onclick={onRefreshPorts}>
                      <span class:refreshing><Icon name="refresh-cw" /></span>
                    </button>
                  {/snippet}
                </HelpTooltip>
              </div>
              {#if portListError}
                <p id="firmware-port-error" class="field-error" role="alert">{messages.portListFailed} {portListError}</p>
              {:else if monitorConnected}
                <p class="hint">{messages.monitorConnected}</p>
              {/if}
            </div>
          {/if}
        </section>
      </div>

      <section class="update-status" data-status={status} data-ready={status === 'idle' && !blocker} data-backup={!!unsavedSerial}
        aria-labelledby="firmware-status-heading">
        <div class="status-content">
          <div class="group-heading status-heading">
            <h2 id="firmware-status-heading">{messages.statusHeading}</h2>
            <HelpTooltip label={messages.statusHelpLabel} text={messages.statusHelp} />
          </div>

          <div class="status-summary" role="status">
            {#key status}
              <span class="status-icon"><Icon name={statusIcon} size={18} /></span>
            {/key}
            <div>
              <p class="status-title">{statusTitle}</p>
              {#if busy && !validating}
                {#if progress?.phase === 'switching'}
                  <div class="consent-instructions">
                    <p>{messages.consent.timeLimit}</p>
                    <ol>
                      {#each messages.consent.steps as step (step.action)}
                        <li>{step.action} <kbd>{messages.consent.up}</kbd> {step.instruction}</li>
                      {/each}
                    </ol>
                    <p>{messages.consent.cancel} <kbd>{messages.consent.down}</kbd>.</p>
                  </div>
                {/if}
                <p class="hint">{messages.keepConnected}</p>
              {:else if status === 'idle'}
                <p class="hint">{blocker ?? messages.idleHelp}</p>
              {/if}
            </div>
          </div>

          {#if result && !busy}
            <dl class="result-details">
              <div><dt>{messages.version}</dt><dd>{formatFirmwareIdentity(result, result.version)}</dd></div>
              <div><dt>{messages.port}</dt><dd>{result.portName}</dd></div>
              <div><dt>{messages.uid}</dt><dd>{result.uid}</dd></div>
            </dl>
            <p class="hint">{messages.rearmHeater.action} <kbd>OK</kbd> {messages.rearmHeater.instruction}</p>
          {/if}

          {#if !busy && error}
            <div class="error-details" role="alert">
              {#if progress}<p class="hint">{messages.failedAt(phase)}</p>{/if}
              <p class="error-detail">{messages.errors[error.code]}</p>
              {#if error.detail}<p class="error-detail">{error.detail}</p>{/if}
            </div>
            {#if progress?.uid && error.code === 'device'}
              {@const uid = progress.uid}
              <p class="hint">{messages.retryHint(uid)}</p>
              {#if !recovery || uid !== normalizedUid}
                <div class="recovery-action">
                  <HelpTooltip text={messages.configureRecoveryTip}>
                    {#snippet children(id)}
                      <button class="control" type="button" aria-describedby={id} onclick={() => useRecovery(uid)}>
                        <Icon name="rotate-ccw" />{messages.configureRecovery}
                      </button>
                    {/snippet}
                  </HelpTooltip>
                </div>
              {/if}
            {/if}
          {/if}

          {#if transfer}
            {@const written = number.format(transfer.written) + ' / ' + number.format(transfer.total) + ' B'}
            {@const percentage = percent.format(Math.floor(100 * transfer.written / transfer.total) / 100)}
            <div class="transfer">
              <div class="transfer-stats">
                <span>{messages.transferLabel}</span>
                <strong aria-hidden="true">{percentage}</strong>
              </div>
              <progress class="visually-hidden" value={transfer.written} max={transfer.total} aria-label={messages.transferLabel}
                aria-valuetext={written + ' (' + percentage + ')'}></progress>
              <div class="transfer-track" aria-hidden="true">
                <span style:--written={Math.min(1, transfer.written / transfer.total)}></span>
              </div>
              <p class="transfer-bytes" aria-hidden="true">{written}</p>
            </div>
          {/if}

          {#if unsavedSerial}
            {@const serial = unsavedSerial}
            <div class="serial-backup">
              <p id="firmware-serial-warning" class="field-error" role="alert">
                {serialBackupRequired ? messages.serialSaveFailed : messages.serialNotSaved}
              </p>
              <div class="serial-actions">
                <code>{serial}</code>
                <HelpTooltip text={messages.copySerialTip}>
                  {#snippet children(id)}
                    <button class="control" type="button" aria-describedby={id} onclick={() => copySerial(serial)}>
                      <Icon name="copy" size={15} />{messages.copySerial}
                    </button>
                  {/snippet}
                </HelpTooltip>
              </div>
              <span class="hint" role="status">
                {copyResult === 'copied' ? messages.serialCopied : copyResult === 'failed' ? messages.serialCopyFailed : ''}
              </span>
            </div>
          {/if}
        </div>

        <footer class="actions">
          {#if !busy && blocker && status !== 'idle'}
            <p class="hint">{blocker}</p>
          {/if}
          <div class="action-buttons">
            {#if serialBackupRequired && !busy}
              <HelpTooltip text={blocker ?? messages.continueWithoutSavingTip}>
                {#snippet children(id)}
                  <button class="control" type="button" disabled={!canStart}
                    aria-describedby={id + ' firmware-serial-warning'} onclick={onContinueWithoutSaving}>
                    <Icon name="chevron-right" />{messages.continueWithoutSavingSerial}
                  </button>
                {/snippet}
              </HelpTooltip>
            {/if}
            <HelpTooltip text={installTip}>
              {#snippet children(id)}
                <button class="control primary" type="button" disabled={!canStart} aria-describedby={id} onclick={onStart}>
                  <Icon name="microchip" />
                  {validating ? messages.checkingPackage : busy ? messages.installing : serialBackupRequired ? messages.retrySavingSerial : recovery ? messages.retry : messages.install}
                </button>
              {/snippet}
            </HelpTooltip>
          </div>
        </footer>
      </section>
    </div>
  {/if}
</section>

<style>
  .firmware-panel {
    --panel-inset: clamp(14px, 2.4vw, 26px);
    --panel-gap: clamp(14px, 2.4vw, 28px);
    --control-size: 36px;
    --firmware-well: color-mix(in oklab, var(--surface-app) 86%, var(--surface-chart));
    container-type: inline-size;
  }

  .panel-header {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 16px var(--panel-inset);
    border-bottom: 1px solid var(--border-divider);
    border-radius: var(--radius-panel) var(--radius-panel) 0 0;
    background: color-mix(in oklab, var(--surface-panel) 96%, var(--accent-primary));
  }

  .header-icon, .status-icon {
    display: grid;
    flex: none;
    place-items: center;
    width: 42px;
    height: 42px;
    border: 1px solid var(--border-divider);
    border-radius: var(--radius-control);
    background: var(--surface-selected);
    color: var(--accent-primary);
  }

  h1 { font-size: 22px; line-height: 1.15; letter-spacing: -0.02em; text-wrap: wrap; }
  h2 { font-size: 14px; font-weight: 600; }
  .panel-header p, .hint { color: var(--text-muted); font-size: 13px; line-height: 1.4; }
  .panel-header p { margin-top: 4px; }
  .desktop-notice { display: flex; align-items: center; gap: 8px; padding: var(--panel-inset); color: var(--text-muted); }

  .panel-body {
    display: grid;
    grid-template-columns: minmax(0, 5fr) minmax(0, 4fr);
    gap: var(--panel-gap);
    padding: var(--panel-inset);
  }

  .setup, .setup-group, .field-group, .recovery-fields { display: grid; min-width: 0; }
  .setup { gap: 14px; align-content: start; }
  .setup-group, .recovery-fields { gap: 8px; align-content: start; }
  .field-group { gap: 5px; align-content: start; }
  .field-group label { font-size: 13px; font-weight: 600; }
  .setup-group + .setup-group { border-top: 1px solid var(--border-divider); padding-top: 10px; }
  .group-heading { display: flex; justify-content: space-between; align-items: center; gap: 4px; }
  .group-heading h2 { display: flex; align-items: center; gap: 7px; line-height: 1.2; text-wrap: wrap; }
  .group-heading h2 :global(svg) { color: var(--accent-primary); }

  .package-control {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    min-width: 0;
    padding: 8px;
    border: 1px solid var(--border-default);
    border-radius: var(--radius-control);
    background: var(--firmware-well);
  }

  .package-control[data-invalid='true'], .field[aria-invalid='true'] { border-color: var(--status-fault); }
  .filename {
    flex: 1 1 130px;
    min-width: 0;
    padding-inline: 4px;
    overflow-wrap: anywhere;
    color: var(--text-muted);
    font-size: 13px;
  }

  .filename[data-selected='true'] { color: var(--text-primary); font-family: var(--font-measured); }
  .package-actions, .serial-actions, .action-buttons {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }

  .control, .field {
    min-width: 0;
    min-height: var(--control-size);
    padding: 4px 10px;
    border: 1px solid var(--border-control);
    border-radius: var(--radius-control);
    background: var(--surface-app);
    color: var(--text-primary);
    font: inherit;
    font-size: 13px;
  }

  .control {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    font-weight: 600;
    line-height: 1.25;
    overflow-wrap: anywhere;
  }

  .package-actions .control:where(:not(.icon-only)) { background: var(--surface-panel); }
  .icon-only { width: var(--control-size); padding: 0; }
  .control:hover:not(:disabled) {
    border-color: var(--accent-primary);
    background: var(--surface-hover);
  }

  .control:active:not(:disabled) { background: var(--surface-selected); }
  .control:disabled, .field:disabled {
    cursor: default;
    border-color: var(--border-divider);
    background: var(--surface-app);
    color: var(--text-muted);
  }

  .mode-control:disabled { opacity: 0.7; }
  .mode-control:disabled label { pointer-events: none; }
  .field { width: 100%; text-overflow: ellipsis; }
  .field:not(:disabled):hover { border-color: var(--accent-primary); }
  .field[aria-invalid='true']:not(:disabled):hover { border-color: var(--status-fault); }
  .uid, .serial-picker { font-family: var(--font-measured); }
  .uid { caret-color: var(--accent-primary); text-transform: uppercase; }
  .field-error, .error-detail { color: var(--status-fault); font-size: 13px; overflow-wrap: anywhere; }

  .port-control, .inline-notice {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 6px;
  }

  .mode-control {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 4px;
    min-width: 0;
    margin: 0;
    padding: 3px;
    border: 1px solid var(--border-default);
    border-radius: var(--radius-control);
    background: var(--firmware-well);
  }

  .mode-control label span {
    display: flex;
    justify-content: center;
    align-items: center;
    gap: 5px;
    height: 100%;
    min-height: calc(var(--control-size) - 6px);
    padding: 3px 5px;
    border-radius: var(--radius-control);
    color: var(--text-muted);
    font-size: 13px;
    font-weight: 600;
    line-height: 1.15;
    text-align: center;
    overflow-wrap: anywhere;
    cursor: pointer;
  }

  .mode-control label :global(svg), .control :global(svg) { flex: none; }

  .mode-control label:hover input:not(:disabled, :checked) + span { background: var(--surface-hover); }
  .mode-control input:checked + span {
    background: var(--surface-selected);
    color: var(--accent-primary);
    box-shadow: inset 0 0 0 1px color-mix(in oklab, var(--accent-primary) 64%, var(--surface-selected));
  }

  .mode-control input:focus-visible + span { outline: 2px solid var(--focus-ring); outline-offset: 2px; }

  .update-status {
    --status-tone: var(--text-muted);
    --status-inset: 16px;
    display: flex;
    min-width: 0;
    flex-direction: column;
    border: 1px solid color-mix(in oklab, var(--status-tone) 18%, var(--border-default));
    border-radius: var(--radius-panel);
    background: color-mix(in oklab, var(--firmware-well) 97%, var(--status-tone));
  }

  .update-status:is([data-status='running'], [data-ready='true']) { --status-tone: var(--accent-primary); }
  .update-status[data-status='verified'] { --status-tone: var(--status-connected); }
  .update-status[data-status='failed'] { --status-tone: var(--status-fault); }
  .update-status[data-status='backup'] { --status-tone: var(--status-warning); }

  .status-content {
    position: relative;
    display: grid;
    align-content: start;
    flex: 1;
    gap: 12px;
    padding: 8px var(--status-inset) var(--status-inset);
  }

  .status-summary { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .status-summary:has(.consent-instructions) { align-items: flex-start; }
  .status-summary > div { min-width: 0; }
  .status-icon {
    width: 36px;
    height: 36px;
    border-color: color-mix(in oklab, var(--status-tone) 28%, var(--border-divider));
    background: color-mix(in oklab, var(--surface-panel) 88%, var(--status-tone));
    color: var(--status-tone);
  }

  .status-title { font-size: 16px; font-weight: 700; line-height: 1.2; overflow-wrap: anywhere; }
  .status-summary .hint { margin-top: 3px; }
  .consent-instructions { display: grid; gap: 8px; margin-block: 8px; font-size: 13px; line-height: 1.45; }
  .consent-instructions ol { display: grid; gap: 5px; margin: 0; padding-inline-start: 1.5em; }
  .consent-instructions li::marker { font-weight: 700; }
  .status-content kbd {
    padding: 1px 5px;
    border: 1px solid var(--border-default);
    border-radius: 4px;
    background: var(--surface-app);
    color: var(--text-primary);
    font: inherit;
    font-weight: 700;
    white-space: nowrap;
  }
  .status-content .hint, .result-details dd { overflow-wrap: anywhere; }
  .recovery-action { justify-self: start; }

  .error-details {
    display: grid;
    gap: 4px;
    padding: 8px 10px;
    border-radius: var(--radius-control);
    background: color-mix(in oklab, var(--firmware-well) 92%, var(--status-fault));
  }

  .result-details {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 20px;
    padding-block: 9px;
    border-block: 1px solid var(--border-divider);
  }

  .result-details dt { color: var(--text-muted); font-size: 12px; }
  .result-details dd, .serial-actions code { font: 13px var(--font-measured); }
  .transfer { position: relative; display: grid; gap: 6px; }
  .transfer-track {
    height: 8px;
    overflow: hidden;
    border-radius: var(--radius-control);
    background: var(--surface-hover);
  }

  .transfer-track span {
    display: block;
    height: 100%;
    background: var(--accent-primary);
    transform: scaleX(var(--written));
    transform-origin: left center;
  }

  .transfer-stats { display: flex; justify-content: space-between; align-items: baseline; gap: 6px; font-size: 13px; }
  .transfer-stats strong, .transfer-bytes { font: 12px var(--font-measured); }
  .transfer-stats strong { color: var(--accent-primary); font-weight: 700; }
  .transfer-bytes { color: var(--text-muted); }

  .serial-backup {
    display: grid;
    gap: 8px;
    padding-top: 10px;
    border-top: 1px solid var(--border-divider);
  }

  .serial-backup .field-error { color: var(--status-warning); }
  .serial-backup .hint:empty { display: none; }
  .actions { display: grid; gap: 8px; padding: 10px var(--status-inset); border-top: 1px solid var(--border-divider); }
  .action-buttons { justify-content: flex-end; }
  .primary {
    min-width: 150px;
    border-color: var(--accent-primary);
    background: var(--accent-primary);
    color: var(--text-on-accent);
  }

  .primary:hover:not(:disabled) { background: color-mix(in oklab, var(--accent-primary) 90%, var(--surface-panel)); }
  .primary:active:not(:disabled) { background: color-mix(in oklab, var(--accent-primary) 82%, var(--surface-panel)); }
  .primary:disabled { border-color: var(--border-default); background: var(--surface-panel); }
  .update-status[data-status='running'] .primary:disabled { color: var(--accent-primary); }

  @container (width < 760px) {
    .panel-body { grid-template-columns: minmax(0, 1fr); }
    .setup-group + .setup-group { border-top: 0; padding-top: 0; }
    .setup { grid-template-columns: minmax(0, 10fr) minmax(0, 11fr); gap: var(--panel-gap); }
  }

  @container (width >= 900px) or (620px <= width < 760px) {
    .recovery-fields { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .inline-notice { grid-column: 1 / -1; }
  }

  @container (width < 510px) {
    .setup { grid-template-columns: minmax(0, 1fr); }
    .setup-group + .setup-group { border-top: 1px solid var(--border-divider); padding-top: 10px; }
    .action-buttons > .primary { flex: 1 1 auto; }
    .primary { min-width: 0; }
  }

  @media (max-height: 520px) {
    .firmware-panel { --panel-inset: 10px; --panel-gap: 10px; --control-size: 32px; }
    .panel-header { padding-block: 6px; }
    .header-icon { width: 32px; height: 32px; }
    h1 { font-size: 18px; }
    .setup-group, .field-group { gap: 4px; }
    .package-control { gap: 4px; padding: 5px; }
    .update-status { --status-inset: 10px; }
    .status-content, .actions { padding-block: 7px; }
    .status-content { gap: 6px; }
    .status-title { font-size: 14px; }
  }

  @media (max-height: 380px) {
    .firmware-panel { --panel-inset: 10px; --panel-gap: 8px; --control-size: 30px; }
    .panel-header { padding-block: 6px; }
    .field { padding-inline: 7px; }
    .mode-control label span { gap: 4px; padding-inline: 4px; font-size: 12px; }
    .status-content, .actions { padding-block: 6px; }

    @container (510px <= width < 760px) {
      .setup { grid-template-columns: minmax(0, 4fr) minmax(0, 5fr); }
      .update-status[data-status='idle'][data-backup='false'] {
        display: grid;
        grid-template-columns: minmax(0, 1fr) auto;
        align-items: center;
      }

      .update-status[data-status='idle'][data-backup='false'] .actions { border-top: 0; padding-inline-start: 0; }
      .update-status[data-status='idle'][data-backup='false'] .status-heading { position: absolute; inset: 4px 6px auto auto; }
      .update-status[data-status='idle'][data-backup='false'] .status-heading h2 {
        position: absolute;
        width: 1px;
        height: 1px;
        overflow: hidden;
        clip-path: inset(50%);
        white-space: nowrap;
      }

      .update-status[data-status='idle'][data-backup='false'] .status-summary { padding-inline-end: 24px; }
      .status-summary { gap: 6px; align-items: flex-start; }
      .status-icon { width: 26px; height: 26px; }
      .primary { min-width: 0; }
    }
  }

  @media (pointer: coarse) {
    .firmware-panel { --control-size: 44px; }
    .mode-control label span { min-height: 44px; }
  }

  @media (width >= 1536px) and (height >= 720px) {
    .firmware-panel { --panel-inset: 28px; --panel-gap: 32px; --control-size: 40px; }
    .panel-header { gap: 14px; padding-block: 20px; }
    h1 { font-size: 25px; }
    h2 { font-size: 15px; }
    .panel-header p, .hint, .control, .field { font-size: 14px; }
    .status-title { font-size: 18px; }
  }

  @media (prefers-reduced-motion: no-preference) {
    .control, .field, .mode-control label span, .update-status, .status-icon {
      transition: background-color var(--motion-fast), border-color var(--motion-fast),
        color var(--motion-fast), box-shadow var(--motion-fast);
    }

    .target-fields { animation: reveal-fields var(--motion-fast) ease-out; }
    .update-status:not([data-status='idle']) .status-icon { animation: signal-in 200ms cubic-bezier(0.16, 1, 0.3, 1); }
    .transfer-track span { transition: transform 180ms ease-out; }
    .refreshing, .update-status[data-status='running'] .status-icon :global(svg) { animation: rotate 1s linear infinite; }

    @starting-style { .transfer-track span { transform: scaleX(0); } }
    @keyframes reveal-fields { from { opacity: 0.55; } }
    @keyframes signal-in { from { opacity: 0.5; transform: scale(0.86); } }
    @keyframes rotate { to { transform: rotate(1turn); } }
  }

  @media (forced-colors: active) {
    .mode-control input:checked + span { outline: 1px solid Highlight; outline-offset: -2px; }
    .mode-control input:focus-visible + span { outline: 2px solid Highlight; outline-offset: 1px; }
    .transfer-track { border: 1px solid CanvasText; }
    .transfer-track span { forced-color-adjust: none; background: Highlight; }
  }
</style>
