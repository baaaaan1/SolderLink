<script lang="ts">
  import { onMount, tick } from 'svelte';
  import Icon from './Icon.svelte';
  import type { IconName } from './icons';
  import { languages, type Locale, type Messages } from './i18n';
  import { formatUsbPort, type TelemetrySource, type UsbPort } from './telemetry';

  type Theme = 'system' | 'light' | 'dark';
  type View = 'monitor' | 'firmware';
  type RootMenu = 'connection' | 'view' | 'help' | 'overflow';
  type Menu = RootMenu | 'ports' | 'window-size' | 'language';
  type MenuItem = {
    id: string;
    label: string;
    lang?: Locale;
    icon?: IconName;
    detail?: string;
    disabled?: boolean;
    checked?: boolean;
    checkbox?: boolean;
    submenu?: Menu;
    action?: () => void;
  };

  interface Props {
    locale: Locale;
    messages: Messages;
    ports: UsbPort[];
    selectedPort: string;
    selectedPortLabel: string;
    source: TelemetrySource;
    refreshing: boolean;
    usbConnected: boolean;
    usbStale: boolean;
    usbBusy: boolean;
    usbAutoReconnect: boolean;
    view: View;
    theme: Theme;
    version: string;
    nativeWindow: boolean;
    maximized: boolean;
    windowSizes: readonly { id: keyof Messages['titleBar']['windowSizes']; width: number; height: number }[];
    onSelectPort: (port: string) => void;
    onRefresh: () => void;
    onConnect: () => void;
    onDisconnect: () => void;
    onToggleAutoReconnect: (enabled: boolean) => void;
    onSource: (source: TelemetrySource) => void;
    onViewChange: (view: View) => void;
    onTheme: (theme: Theme) => void;
    onLanguage: (locale: Locale) => void;
    onCheckForUpdates: () => void;
    onAbout: () => void;
    onResizeWindow: (width: number, height: number) => void;
    onMinimize: () => void;
    onToggleMaximize: () => void;
    onClose: () => void;
  }

  let {
    locale, messages,
    ports, selectedPort, selectedPortLabel, source, refreshing, usbConnected, usbStale, usbBusy, usbAutoReconnect,
    view, theme, version, nativeWindow, maximized, windowSizes, onSelectPort, onRefresh, onConnect, onDisconnect,
    onToggleAutoReconnect, onSource,
    onViewChange, onTheme, onLanguage, onCheckForUpdates, onAbout, onResizeWindow, onMinimize, onToggleMaximize, onClose,
  }: Props = $props();

  const mainMenus = ['connection', 'view', 'help'] as const;
  const compactMenus = ['overflow'] as const;
  const labels = $derived(messages.titleBar);
  const menuNames = $derived(labels.menus);

  let compact = $state(false);
  let menuPath = $state<Menu[]>([]);
  let activeTrigger = $state<RootMenu>('connection');
  let menuArea: HTMLElement;
  let menuPanel = $state<HTMLDivElement>();

  const rootMenus: readonly RootMenu[] = $derived(compact ? compactMenus : mainMenus);
  const currentMenu = $derived(menuPath.at(-1));
  const parentMenu = $derived(menuPath.at(-2));
  const portControlsDisabled = $derived(usbConnected || usbBusy || refreshing);
  const maximizeLabel = $derived(maximized ? labels.restore : labels.maximize);

  const groups = $derived.by((): MenuItem[][] => {
    switch (currentMenu) {
      case 'overflow':
        return [mainMenus.map((menu) => ({ id: menu, label: menuNames[menu], submenu: menu }))];
      case 'connection':
        return [
          [
            { id: 'ports', label: menuNames.ports, detail: selectedPortLabel, submenu: 'ports', disabled: portControlsDisabled },
            {
              id: 'refresh',
              label: refreshing ? labels.loadingPorts : labels.refresh,
              icon: 'refresh-cw',
              disabled: usbBusy || refreshing || (usbConnected && (usbAutoReconnect || !usbStale)),
              action: onRefresh,
            },
            {
              id: 'connect',
              label: labels.connect,
              icon: 'plug',
              disabled: source !== 'usb' || !selectedPort || portControlsDisabled,
              action: onConnect,
            },
            {
              id: 'disconnect',
              label: labels.disconnect,
              icon: 'unplug',
              disabled: !usbConnected || usbBusy,
              action: onDisconnect,
            },
            {
              id: 'auto-reconnect',
              label: labels.autoReconnect,
              checked: usbAutoReconnect,
              checkbox: true,
              disabled: usbBusy,
              action: () => onToggleAutoReconnect(!usbAutoReconnect),
            },
          ],
          [
            { id: 'usb', label: messages.sources.usb, checked: source === 'usb', disabled: usbBusy, action: () => onSource('usb') },
            { id: 'mock', label: messages.sources.mock, checked: source === 'mock', disabled: usbBusy, action: () => onSource('mock') },
          ],
        ];
      case 'ports':
        return [ports.length > 0
          ? ports.map((port) => ({
            id: port.portName,
            label: formatUsbPort(port),
            checked: selectedPort === port.portName,
            disabled: portControlsDisabled,
            action: () => onSelectPort(port.portName),
          }))
          : [{ id: 'no-ports', label: labels.noPorts, disabled: true }]];
      case 'view':
        return [
          (Object.keys(labels.themes) as Theme[]).map((choice) => ({
            id: choice, label: labels.themes[choice], checked: theme === choice, action: () => onTheme(choice),
          })),
          [
            { id: 'window-size', label: menuNames['window-size'], submenu: 'window-size', disabled: !nativeWindow },
            { id: 'language', label: menuNames.language, submenu: 'language' },
          ],
        ];
      case 'language':
        return [(Object.keys(languages) as Locale[]).map((choice) => ({
          id: choice,
          label: languages[choice],
          lang: choice,
          checked: locale === choice,
          action: () => onLanguage(choice),
        }))];
      case 'window-size':
        return [windowSizes.map(({ id, width, height }) => ({
          id,
          label: labels.windowSizes[id],
          detail: `${width} × ${height}`,
          action: () => onResizeWindow(width, height),
        }))];
      case 'help':
        return [[
          {
            id: 'check-for-updates',
            label: labels.checkForUpdates,
            icon: 'refresh-cw',
            action: () => {
              closeMenu(true);
              onCheckForUpdates();
            },
          },
          {
            id: 'about',
            label: labels.about,
            icon: 'info',
            detail: version ? `v${version}` : undefined,
            action: () => {
              closeMenu(true);
              onAbout();
            },
          },
        ]];
      default:
        return [];
    }
  });

  function focusTrigger(menu: RootMenu) {
    menuArea.querySelector<HTMLButtonElement>(`#title-menu-${menu}`)?.focus();
  }

  function focusMenuItem(position: 'first' | 'last' | string = 'first') {
    const items = Array.from(menuPanel?.querySelectorAll<HTMLButtonElement>('[data-menu-item]') ?? []);
    const item = position === 'last' ? items.at(-1) : items.find((item) => item.dataset.menuItem === position) ?? items[0];
    item?.focus();
  }

  function openRoot(menu: RootMenu, position = 'first') {
    activeTrigger = menu;
    menuPath = [menu];
    void tick().then(() => focusMenuItem(position));
  }

  function closeMenu(restoreFocus = false) {
    menuPath = [];
    if (restoreFocus) focusTrigger(activeTrigger);
  }

  function goBack() {
    if (!parentMenu) {
      closeMenu(true);
      return;
    }
    const previous = currentMenu;
    menuPath = menuPath.slice(0, -1);
    void tick().then(() => focusMenuItem(previous));
  }

  function activate(item: MenuItem) {
    if (item.disabled) return;
    if (item.submenu) {
      menuPath = [...menuPath, item.submenu];
      void tick().then(() => focusMenuItem());
    } else {
      item.action?.();
    }
  }

  function shiftRoot(menu: RootMenu, offset: number) {
    const index = rootMenus.indexOf(menu);
    return rootMenus[(index + offset + rootMenus.length) % rootMenus.length];
  }

  function onRootKeydown(event: KeyboardEvent, menu: RootMenu) {
    switch (event.key) {
      case 'ArrowDown':
      case 'ArrowUp':
        openRoot(menu, event.key === 'ArrowUp' ? 'last' : 'first');
        break;
      case 'ArrowLeft':
      case 'ArrowRight':
        activeTrigger = shiftRoot(menu, event.key === 'ArrowRight' ? 1 : -1);
        focusTrigger(activeTrigger);
        break;
      case 'Home':
      case 'End':
        activeTrigger = rootMenus[event.key === 'Home' ? 0 : rootMenus.length - 1];
        focusTrigger(activeTrigger);
        break;
      default:
        return;
    }
    event.preventDefault();
  }

  function onMenuKeydown(event: KeyboardEvent) {
    const items = Array.from(menuPanel?.querySelectorAll<HTMLButtonElement>('button') ?? []);
    const focusedIndex = items.findIndex((item) => item === document.activeElement);
    switch (event.key) {
      case 'ArrowDown':
      case 'ArrowUp': {
        const offset = event.key === 'ArrowDown' ? 1 : -1;
        items[(focusedIndex + offset + items.length) % items.length]?.focus();
        break;
      }
      case 'Home':
      case 'End':
        items[event.key === 'Home' ? 0 : items.length - 1]?.focus();
        break;
      case 'ArrowRight':
        if (items[focusedIndex]?.getAttribute('aria-haspopup') === 'menu') items[focusedIndex].click();
        else if (!parentMenu && !compact) openRoot(shiftRoot(activeTrigger, 1));
        break;
      case 'ArrowLeft':
        if (parentMenu) goBack();
        else if (!compact) openRoot(shiftRoot(activeTrigger, -1));
        break;
      case 'Escape':
        goBack();
        event.stopPropagation();
        break;
      case 'Tab':
        closeMenu(true);
        return;
      default:
        return;
    }
    event.preventDefault();
  }

  function closeOutside(event: Event) {
    if (currentMenu && event.target instanceof Node && !menuArea.contains(event.target)) closeMenu();
  }

  onMount(() => {
    const breakpoint = window.matchMedia('(max-width: 700px)');
    function updateLayout() {
      if (compact === breakpoint.matches) return;
      const restoreFocus = menuArea.contains(document.activeElement);
      compact = breakpoint.matches;
      if (menuPath.length) {
        menuPath = compact ? ['overflow', ...menuPath] : menuPath.slice(1);
      }
      activeTrigger = compact ? 'overflow' : mainMenus.find((menu) => menu === menuPath[0]) ?? 'connection';
      if (restoreFocus) {
        void tick().then(() => {
          if (menuArea.contains(document.activeElement)) return;
          if (currentMenu) focusMenuItem();
          else focusTrigger(activeTrigger);
        });
      }
    }
    updateLayout();
    breakpoint.addEventListener('change', updateLayout);
    return () => breakpoint.removeEventListener('change', updateLayout);
  });
</script>

<svelte:window onpointerdown={closeOutside} onfocusin={closeOutside} onblur={() => closeMenu()} />

<header class="title-bar">
  <span class="app-name" data-tauri-drag-region>SolderLink</span>
  <div class="menu-area" bind:this={menuArea}>
    <div class="menu-bar" role="menubar" aria-label={menuNames.overflow}>
      {#each rootMenus as menu (menu)}
        <button
          id={`title-menu-${menu}`}
          class={{ overflow: menu === 'overflow' }}
          type="button"
          role="menuitem"
          aria-label={menu === 'overflow' ? menuNames.overflow : undefined}
          aria-haspopup="menu"
          aria-expanded={menuPath[0] === menu}
          aria-controls={menuPath[0] === menu ? 'title-menu-panel' : undefined}
          tabindex={activeTrigger === menu ? 0 : -1}
          onclick={() => menuPath[0] === menu ? closeMenu(true) : openRoot(menu)}
          onkeydown={(event) => onRootKeydown(event, menu)}
        >
          {#if menu === 'overflow'}
            <Icon name="ellipsis" size={20} />
          {:else}
            {menuNames[menu]}
          {/if}
        </button>
      {/each}
    </div>

    {#if currentMenu}
      {#key currentMenu}
        <div
          class="menu-panel"
          id="title-menu-panel"
          style:left={compact ? '0' : `var(--menu-${activeTrigger})`}
          role="menu"
          aria-label={menuNames[currentMenu]}
          tabindex="-1"
          bind:this={menuPanel}
          onkeydown={onMenuKeydown}
        >
          {#if parentMenu}
            <button class="back" type="button" role="menuitem" tabindex="-1" onclick={goBack}>
              <Icon name="chevron-left" /> {labels.back}
            </button>
          {/if}
          {#each groups as group, index (index)}
            {#if index > 0}<div class="separator" role="separator"></div>{/if}
            <div role="group">
              {#each group as item (item.id)}
                <button
                  type="button"
                  role={item.checkbox ? 'menuitemcheckbox' : item.checked === undefined ? 'menuitem' : 'menuitemradio'}
                  data-menu-item={item.id}
                  aria-checked={item.checked}
                  aria-disabled={item.disabled || undefined}
                  aria-haspopup={item.submenu ? 'menu' : undefined}
                  aria-expanded={item.submenu ? false : undefined}
                  tabindex="-1"
                  onclick={() => activate(item)}
                >
                  <span class={['menu-icon', { checked: item.checked }]} aria-hidden="true">
                    {#if item.checked}
                      <Icon name="check" />
                    {:else if item.icon}
                      <Icon name={item.icon} />
                    {/if}
                  </span>
                  <span lang={item.lang}>{item.label}</span>
                  {#if item.detail}<span class="detail">{item.detail}</span>{/if}
                  {#if item.submenu}
                    <span class="chevron"><Icon name="chevron-right" size={14} /></span>
                  {/if}
                </button>
              {/each}
            </div>
          {/each}
        </div>
      {/key}
    {/if}
  </div>

  <div class="view-switch" role="group" aria-label={labels.workspaceView}>
    <button type="button" aria-pressed={view === 'monitor'} onclick={() => onViewChange('monitor')}>
      <Icon name="activity" /> {messages.views.monitor}
    </button>
    <button type="button" aria-pressed={view === 'firmware'} onclick={() => onViewChange('firmware')}>
      <Icon name="microchip" /> {messages.views.firmware}
    </button>
  </div>

  <div class="drag-area" data-tauri-drag-region></div>

  <div class="window-controls" role="group" aria-label={labels.windowControls}>
    <button type="button" aria-label={labels.minimize} title={labels.minimize} disabled={!nativeWindow} onclick={onMinimize}>
      <Icon name="minus" size={14} />
    </button>
    <button id="window-maximize" type="button" aria-label={maximizeLabel} title={maximizeLabel} disabled={!nativeWindow} onclick={onToggleMaximize}>
      <Icon name={maximized ? 'copy' : 'square'} size={14} />
    </button>
    <button class="close" type="button" aria-label={labels.close} title={labels.close} disabled={!nativeWindow} onclick={onClose}>
      <Icon name="x" size={14} />
    </button>
  </div>
</header>

<style>
  .title-bar {
    position: sticky;
    top: 0;
    z-index: 1;
    display: flex;
    align-items: stretch;
    height: 40px;
    border-bottom: 1px solid var(--border-default);
    background: var(--surface-panel);
    user-select: none;
  }

  .app-name {
    display: flex;
    align-items: center;
    flex-shrink: 0;
    padding-inline: 16px;
    font-size: 14px;
    font-weight: 650;
    white-space: nowrap;
  }

  .menu-area {
    --view-menu-width: 56px;
    --menu-connection: 0px;
    --menu-view: 96px;
    --menu-help: calc(var(--menu-view) + var(--view-menu-width));
    position: relative;
    display: flex;
    flex-shrink: 0;
  }

  :global(html[lang='id']) .menu-area { --view-menu-width: 72px; }

  .menu-bar, .view-switch, .window-controls { display: flex; }
  .window-controls { flex-shrink: 0; }
  .drag-area { flex: 1; }

  .view-switch {
    align-self: center;
    flex-shrink: 0;
    gap: 2px;
    margin-inline-start: 8px;
    padding: 2px;
    border: 1px solid var(--border-default);
    border-radius: var(--radius-control);
    background: var(--surface-app);
  }

  button {
    border: 0;
    background: transparent;
    color: var(--text-primary);
    font-size: 13px;
  }

  button:focus-visible { outline-offset: -3px; }

  .menu-bar button {
    min-width: 56px;
    padding: 0 8px;
    color: var(--text-muted);
  }

  #title-menu-connection { width: 96px; }
  #title-menu-view { width: var(--view-menu-width); }

  .menu-bar button.overflow {
    display: grid;
    place-items: center;
    min-width: 40px;
  }

  .menu-bar button:hover,
  .menu-bar button[aria-expanded='true'],
  .window-controls button:not(:disabled):hover,
  .menu-panel button:not([aria-disabled='true']):hover {
    background: var(--surface-hover);
    color: var(--text-primary);
  }

  .view-switch button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-height: 26px;
    padding: 0 10px;
    border-radius: calc(var(--radius-control) - 2px);
    color: var(--text-muted);
    font-weight: 600;
    white-space: nowrap;
  }

  .view-switch button[aria-pressed='false']:hover {
    background: var(--surface-hover);
    color: var(--text-primary);
  }

  .view-switch button:focus-visible { outline-offset: -2px; }

  .view-switch button[aria-pressed='true'] {
    background: var(--surface-selected);
    color: var(--accent-primary);
    box-shadow: inset 0 0 0 1px var(--accent-primary);
  }

  .view-switch button:active {
    background: var(--surface-hover);
    color: var(--text-primary);
    box-shadow: inset 0 0 0 1px var(--border-default);
  }

  .menu-panel {
    position: absolute;
    top: calc(100% + 4px);
    width: max-content;
    min-width: 190px;
    max-width: min(260px, calc(100vw - 120px));
    max-height: calc(100vh - 52px);
    overflow: auto;
    padding: 4px;
    border: 1px solid var(--border-default);
    border-radius: var(--radius-control);
    background: var(--surface-panel);
    box-shadow: var(--shadow-floating);
  }

  .menu-panel button {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    min-height: 32px;
    padding: 4px 8px;
    border-radius: 3px;
    text-align: left;
    overflow-wrap: anywhere;
  }

  .menu-panel .back { color: var(--text-muted); }
  .menu-panel button[aria-disabled='true'] { opacity: 0.55; cursor: default; }
  .separator { margin: 4px; border-top: 1px solid var(--border-default); }
  .menu-icon { flex: 0 0 16px; color: var(--text-muted); }
  .menu-icon.checked { color: var(--accent-primary); }
  .detail { margin-left: auto; color: var(--text-muted); }
  .chevron { margin-left: auto; color: var(--text-muted); }
  .detail + .chevron { margin-left: 0; }

  .window-controls button {
    display: grid;
    place-items: center;
    width: 46px;
  }

  .window-controls button:disabled { color: var(--text-muted); cursor: default; opacity: 0.65; }
  .window-controls .close:not(:disabled):hover {
    background: var(--status-fault);
    color: var(--text-on-fault);
    outline-color: currentColor;
  }

  @media (max-width: 500px) {
    .app-name { padding-inline: 8px; font-size: 13px; }
    .menu-bar button.overflow { min-width: 32px; padding-inline: 5px; }
    .view-switch { margin-inline-start: 3px; }
    .view-switch button { gap: 4px; padding-inline: 6px; font-size: 12px; }
    .window-controls button { width: 34px; }
  }

  @media (max-height: 540px) {
    .title-bar { height: 36px; }
  }
</style>
