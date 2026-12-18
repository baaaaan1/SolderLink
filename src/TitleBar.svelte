<script lang="ts">
  import { onMount, tick } from 'svelte';
  import Icon from './Icon.svelte';
  import type { IconName } from './icons';
  import { languages, type Locale, type Messages } from './i18n';
  import { formatShortcut, shortcutForEvent, shortcuts, windowSizeShortcuts, type Shortcut } from './shortcuts';
  import ShortcutsDialog from './ShortcutsDialog.svelte';
  import type { TelemetrySource, UsbPort } from './telemetry';

  type Theme = 'system' | 'light' | 'dark';
  type View = 'monitor' | 'firmware';
  type RootMenu = 'connection' | 'view' | 'help' | 'overflow';
  type Menu = RootMenu | 'ports' | 'theme' | 'window-size' | 'language';
  type MenuItem = {
    id: string;
    label: string;
    lang?: Locale;
    icon?: IconName;
    caption?: string;
    detail?: string;
    shortcut?: Shortcut;
    disabled?: boolean;
    checked?: boolean;
    checkbox?: boolean;
    submenu?: Menu;
    action?: () => void;
  };
  type MenuCommand = MenuItem & { shortcut: Shortcut; action: () => void };

  interface Props {
    locale: Locale;
    messages: Messages;
    ports: UsbPort[];
    selectedPort: string;
    selectedPortLabel: string;
    source: TelemetrySource;
    refreshing: boolean;
    canRefreshPorts: boolean;
    usbConnected: boolean;
    usbBusy: boolean;
    usbAutoReconnect: boolean;
    view: View;
    paused: boolean;
    canTogglePause: boolean;
    diagnosticsOpen: boolean;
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
    onTogglePause: () => void;
    onToggleDiagnostics: () => void;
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
    ports, selectedPort, selectedPortLabel, source, refreshing, canRefreshPorts, usbConnected, usbBusy, usbAutoReconnect,
    view, paused, canTogglePause, diagnosticsOpen, theme, version, nativeWindow, maximized, windowSizes,
    onSelectPort, onRefresh, onConnect, onDisconnect, onToggleAutoReconnect, onSource,
    onViewChange, onTogglePause, onToggleDiagnostics, onTheme, onLanguage,
    onCheckForUpdates, onAbout, onResizeWindow, onMinimize, onToggleMaximize, onClose,
  }: Props = $props();

  const mainMenus = ['connection', 'view', 'help'] as const;
  const compactMenus = ['connection', 'overflow'] as const;
  const overflowMenus = ['view', 'help'] as const;
  const menuIcons = { view: 'panels-top-left', help: 'circle-question-mark' } satisfies Record<typeof overflowMenus[number], IconName>;
  const labels = $derived(messages.titleBar);
  const menuNames = $derived(labels.menus);

  let compact = $state(false);
  let menuPath = $state<Menu[]>([]);
  let activeTrigger = $state<RootMenu>('connection');
  let menuAnchor = $state(0);
  let titleBar: HTMLElement;
  let menuArea: HTMLElement;
  let menuPanel = $state<HTMLDivElement>();
  let viewSwitch: HTMLDivElement;
  let shortcutsDialog: ShortcutsDialog;

  const rootMenus: readonly RootMenu[] = $derived(compact ? compactMenus : mainMenus);
  const currentMenu = $derived(menuPath.at(-1));
  const parentMenu = $derived(menuPath.at(-2));
  const portControlsDisabled = $derived(usbConnected || usbBusy || refreshing);
  const maximizeLabel = $derived(maximized ? labels.restore : labels.maximize);

  const commands = $derived<Record<keyof typeof shortcuts, MenuCommand>>({
    refresh: {
      id: 'refresh', label: refreshing ? labels.loadingPorts : labels.refresh, icon: 'refresh-cw',
      shortcut: shortcuts.refresh, disabled: !canRefreshPorts, action: onRefresh,
    },
    connect: {
      id: 'connect', label: labels.connect, icon: 'plug',
      shortcut: shortcuts.connect, disabled: source !== 'usb' || !selectedPort || portControlsDisabled, action: onConnect,
    },
    disconnect: {
      id: 'disconnect', label: labels.disconnect, icon: 'unplug',
      shortcut: shortcuts.disconnect, disabled: !usbConnected || usbBusy, action: onDisconnect,
    },
    monitor: {
      id: 'monitor', label: messages.views.monitor, icon: 'chart-line', checked: view === 'monitor',
      shortcut: shortcuts.monitor, action: () => selectWorkspace('monitor'),
    },
    firmware: {
      id: 'firmware', label: messages.views.firmware, icon: 'microchip', checked: view === 'firmware',
      shortcut: shortcuts.firmware, action: () => selectWorkspace('firmware'),
    },
    pause: {
      id: 'pause', label: paused ? labels.resumeView : labels.pauseView,
      icon: paused ? 'play' : 'pause',
      shortcut: shortcuts.pause, disabled: view !== 'monitor' || !canTogglePause, action: onTogglePause,
    },
    diagnostics: {
      id: 'diagnostics', label: diagnosticsOpen ? messages.monitor.hideDiagnostics : messages.monitor.showDiagnostics,
      icon: 'list-tree',
      shortcut: shortcuts.diagnostics, disabled: view !== 'monitor', action: onToggleDiagnostics,
    },
    focusMenu: {
      id: 'focus-menu', label: messages.shortcuts.focusMenu, shortcut: shortcuts.focusMenu,
      action: () => focusTrigger(activeTrigger),
    },
    help: {
      id: 'keyboard-shortcuts', label: labels.keyboardShortcuts, icon: 'circle-question-mark', shortcut: shortcuts.help,
      action: () => openDialog(() => shortcutsDialog.open()),
    },
    checkForUpdates: {
      id: 'check-for-updates', label: labels.checkForUpdates, icon: 'download', shortcut: shortcuts.checkForUpdates,
      action: () => openDialog(onCheckForUpdates),
    },
  });

  const windowSizeCommands = $derived<MenuCommand[]>(windowSizes.map(({ id, width, height }) => ({
    id,
    label: labels.windowSizes[id],
    caption: `${width} × ${height}`,
    shortcut: windowSizeShortcuts[id],
    disabled: !nativeWindow,
    action: () => onResizeWindow(width, height),
  })));

  const groups = $derived.by((): MenuItem[][] => {
    switch (currentMenu) {
      case 'overflow':
        return [overflowMenus.map((menu) => ({ id: menu, label: menuNames[menu], icon: menuIcons[menu], submenu: menu }))];
      case 'connection':
        return [
          [
            {
              id: 'ports', label: menuNames.ports, icon: 'usb', caption: selectedPortLabel,
              submenu: 'ports', disabled: portControlsDisabled,
            },
            commands.refresh,
            commands.connect,
            commands.disconnect,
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
            { id: 'usb', label: messages.sources.usb, icon: 'usb', checked: source === 'usb', disabled: usbBusy, action: () => onSource('usb') },
            { id: 'mock', label: messages.sources.mock, icon: 'flask-conical', checked: source === 'mock', disabled: usbBusy, action: () => onSource('mock') },
          ],
        ];
      case 'ports':
        return [ports.length > 0
          ? ports.map((port) => ({
            id: port.portName,
            label: port.portName,
            caption: port.deviceName ?? undefined,
            checked: selectedPort === port.portName,
            disabled: portControlsDisabled,
            action: () => onSelectPort(port.portName),
          }))
          : [{ id: 'no-ports', label: labels.noPorts, disabled: true }]];
      case 'view':
        return [
          [commands.monitor, commands.firmware],
          [commands.pause, commands.diagnostics],
          [
            { id: 'theme', label: menuNames.theme, icon: 'palette', detail: labels.themes[theme], submenu: 'theme' },
            { id: 'window-size', label: menuNames['window-size'], icon: 'app-window', submenu: 'window-size', disabled: !nativeWindow },
            { id: 'language', label: menuNames.language, icon: 'languages', detail: languages[locale], submenu: 'language' },
          ],
        ];
      case 'theme':
        return [(Object.keys(labels.themes) as Theme[]).map((choice) => ({
          id: choice, label: labels.themes[choice], checked: theme === choice, action: () => onTheme(choice),
        }))];
      case 'language':
        return [(Object.keys(languages) as Locale[]).map((choice) => ({
          id: choice,
          label: languages[choice],
          lang: choice,
          checked: locale === choice,
          action: () => onLanguage(choice),
        }))];
      case 'window-size':
        return [windowSizeCommands];
      case 'help':
        return [[
          commands.help,
          commands.checkForUpdates,
          {
            id: 'about',
            label: labels.about,
            icon: 'info',
            detail: version ? `v${version}` : undefined,
            action: () => openDialog(onAbout),
          },
        ]];
      default:
        return [];
    }
  });

  function getTrigger(menu: RootMenu) {
    return menuArea.querySelector<HTMLButtonElement>(`#title-menu-${menu}`);
  }

  function updateMenuAnchor() {
    const trigger = getTrigger(activeTrigger);
    if (trigger) menuAnchor = trigger.getBoundingClientRect().left - titleBar.getBoundingClientRect().left;
  }

  function focusTrigger(menu: RootMenu) {
    getTrigger(menu)?.focus({ preventScroll: true });
  }

  function focusPanelItem(item?: HTMLButtonElement) {
    if (!item) return;
    item.focus({ preventScroll: true });
    const scroller = item.closest<HTMLElement>('.menu-content');
    if (!scroller) return;

    const row = item.getBoundingClientRect();
    const area = scroller.getBoundingClientRect();
    if (row.top < area.top) scroller.scrollTop += row.top - area.top;
    else if (row.bottom > area.bottom) scroller.scrollTop += row.bottom - area.bottom;
  }

  function focusMenuItem(position: 'first' | 'last' | string = 'first') {
    const items = Array.from(menuPanel?.querySelectorAll<HTMLButtonElement>('[data-menu-item]') ?? []);
    const item = position === 'last' ? items.at(-1) :
      items.find((item) => item.dataset.menuItem === position) ?? items.find((item) => item.dataset.menuItem !== 'back');
    focusPanelItem(item);
  }

  function openRoot(menu: RootMenu, position = 'first') {
    activeTrigger = menu;
    updateMenuAnchor();
    menuPath = [menu];
    void tick().then(() => focusMenuItem(position));
  }

  function closeMenu(restoreFocus = false) {
    menuPath = [];
    if (restoreFocus) focusTrigger(activeTrigger);
  }

  function openDialog(open: () => void) {
    if (currentMenu) closeMenu(true);
    open();
  }

  function selectWorkspace(next: View) {
    closeMenu();
    viewSwitch.querySelector<HTMLButtonElement>(`[data-view="${next}"]`)?.focus({ preventScroll: true });
    onViewChange(next);
  }

  function onShortcut(event: KeyboardEvent) {
    const keys = shortcutForEvent(event);
    if (!keys) return;
    const command = Object.values(commands).find((item) => item.shortcut === keys) ??
      windowSizeCommands.find((item) => item.shortcut === keys);
    if (!command) return;

    event.preventDefault();
    if (event.repeat || command.disabled || document.querySelector('dialog[open]')) return;
    if (currentMenu) closeMenu(true);
    command.action();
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
        focusPanelItem(items[(focusedIndex + offset + items.length) % items.length]);
        break;
      }
      case 'Home':
      case 'End':
        focusPanelItem(items[event.key === 'Home' ? 0 : items.length - 1]);
        break;
      case 'ArrowRight':
        if (items[focusedIndex]?.getAttribute('aria-haspopup') === 'menu') items[focusedIndex].click();
        else if (!parentMenu) openRoot(shiftRoot(activeTrigger, 1));
        break;
      case 'ArrowLeft':
        if (parentMenu) goBack();
        else openRoot(shiftRoot(activeTrigger, -1));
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
    const breakpoint = window.matchMedia('(max-width: 680px)');
    function updateLayout() {
      if (compact === breakpoint.matches) return;
      const focused = document.activeElement;
      const restoreFocus = menuArea.contains(focused);
      const focusedItem = focused instanceof HTMLButtonElement ? focused.dataset.menuItem : undefined;
      compact = breakpoint.matches;
      if (currentMenu === 'overflow' && !compact) {
        menuPath = [overflowMenus.find((menu) => menu === focusedItem) ?? 'view'];
      } else if (compact && (menuPath[0] === 'view' || menuPath[0] === 'help')) {
        menuPath = ['overflow', ...menuPath];
      } else if (!compact && menuPath[0] === 'overflow') {
        menuPath = menuPath.slice(1);
      }
      const nextTrigger = menuPath[0] ?? activeTrigger;
      activeTrigger = rootMenus.find((menu) => menu === nextTrigger) ?? (compact ? 'overflow' : 'view');
      void tick().then(() => {
        updateMenuAnchor();
        if (!restoreFocus || menuArea.contains(document.activeElement)) return;
        if (currentMenu) focusMenuItem(focusedItem);
        else focusTrigger(activeTrigger);
      });
    }
    const resizeObserver = new ResizeObserver(updateMenuAnchor);
    resizeObserver.observe(titleBar);
    resizeObserver.observe(menuArea);
    updateLayout();
    breakpoint.addEventListener('change', updateLayout);
    return () => {
      resizeObserver.disconnect();
      breakpoint.removeEventListener('change', updateLayout);
    };
  });
</script>

<svelte:window onkeydown={onShortcut} onpointerdown={closeOutside} onfocusin={closeOutside} onblur={() => closeMenu()} />

<header class="title-bar" bind:this={titleBar}>
  <div class="brand" data-tauri-drag-region>
    <span class="app-name" data-tauri-drag-region>SolderLink</span>
  </div>
  <div class="menu-area" bind:this={menuArea}>
    <div class="menu-bar" role="menubar" aria-label={menuNames.overflow} aria-keyshortcuts={shortcuts.focusMenu}>
      {#each rootMenus as menu (menu)}
        <button
          id={`title-menu-${menu}`}
          class:icon-menu={compact}
          type="button"
          role="menuitem"
          aria-label={menuNames[menu]}
          title={compact ? menuNames[menu] : undefined}
          aria-haspopup="menu"
          aria-expanded={menuPath[0] === menu}
          aria-controls={menuPath[0] === menu ? 'title-menu-panel' : undefined}
          tabindex={activeTrigger === menu ? 0 : -1}
          onclick={() => menuPath[0] === menu ? closeMenu(true) : openRoot(menu)}
          onkeydown={(event) => onRootKeydown(event, menu)}
        >
          {#if compact}
            <Icon name={menu === 'overflow' ? 'menu' : 'usb'} size={17} />
          {:else}
            {menuNames[menu]}
          {/if}
        </button>
      {/each}
    </div>

    {#if currentMenu}
      {#key currentMenu}
        <div
          class={['menu-panel', { 'menu-panel-wide': currentMenu === 'connection' || currentMenu === 'view' || currentMenu === 'ports' }]}
          id="title-menu-panel"
          style:--menu-anchor={`${menuAnchor}px`}
          role="menu"
          aria-label={menuNames[currentMenu]}
          tabindex="-1"
          bind:this={menuPanel}
          onkeydown={onMenuKeydown}
        >
          {#if parentMenu}
            <button class="back" type="button" role="menuitem" tabindex="-1" data-menu-item="back"
              aria-label={labels.back} title={labels.back} onclick={goBack}>
              <Icon name="chevron-left" />
              <span>{menuNames[currentMenu]}</span>
            </button>
          {/if}
          <div class="menu-content">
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
                    aria-keyshortcuts={item.shortcut}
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
                    <span class="menu-copy">
                      <span lang={item.lang}>{item.label}</span>
                      {#if item.caption}<span class="caption">{item.caption}</span>{/if}
                    </span>
                    {#if item.detail || item.shortcut || item.submenu}
                      <span class={['menu-meta', { 'has-shortcut': item.shortcut }]}>
                        {#if item.detail}<span class="detail">{item.detail}</span>{/if}
                        {#if item.shortcut}<kbd aria-hidden="true">{formatShortcut(item.shortcut)}</kbd>{/if}
                        {#if item.submenu}<Icon name="chevron-right" size={14} />{/if}
                      </span>
                    {/if}
                  </button>
                {/each}
              </div>
            {/each}
          </div>
        </div>
      {/key}
    {/if}
  </div>

  <div class="view-switch" role="group" aria-label={labels.workspaceView} bind:this={viewSwitch}>
    <button type="button" data-view="monitor" aria-pressed={view === 'monitor'} aria-keyshortcuts={shortcuts.monitor}
      aria-label={messages.views.monitor} title={`${messages.views.monitor} (${formatShortcut(shortcuts.monitor)})`} onclick={commands.monitor.action}>
      <Icon name="chart-line" /> <span>{messages.views.monitor}</span>
    </button>
    <button type="button" data-view="firmware" aria-pressed={view === 'firmware'} aria-keyshortcuts={shortcuts.firmware}
      aria-label={messages.views.firmware} title={`${messages.views.firmware} (${formatShortcut(shortcuts.firmware)})`} onclick={commands.firmware.action}>
      <Icon name="microchip" /> <span>{messages.views.firmware}</span>
    </button>
  </div>

  <div class="drag-area" data-tauri-drag-region></div>

  {#if nativeWindow}
    <div class="window-controls" role="group" aria-label={labels.windowControls}>
      <button type="button" aria-label={labels.minimize} title={labels.minimize} onclick={onMinimize}>
        <Icon name="minus" size={14} />
      </button>
      <button id="window-maximize" type="button" aria-label={maximizeLabel} title={maximizeLabel} onclick={onToggleMaximize}>
        <Icon name={maximized ? 'copy' : 'square'} size={14} />
      </button>
      <button class="close" type="button" aria-label={labels.close} title={labels.close} onclick={onClose}>
        <Icon name="x" size={14} />
      </button>
    </div>
  {/if}
</header>

<ShortcutsDialog bind:this={shortcutsDialog} {messages} {windowSizeCommands} />

<style>
  .title-bar {
    --bar-height: 44px;
    --control-size: 32px;
    --caption-width: 44px;
    position: sticky;
    top: 0;
    z-index: 1;
    display: flex;
    flex-shrink: 0;
    align-items: stretch;
    height: var(--bar-height);
    border-bottom: 1px solid var(--border-default);
    background: var(--surface-panel);
    user-select: none;
  }

  .brand {
    display: flex;
    align-items: center;
    min-width: 0;
    padding-inline: 14px 10px;
  }

  .app-name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    font-size: 14px;
    font-weight: 650;
    white-space: nowrap;
  }

  .menu-area {
    display: flex;
    flex-shrink: 0;
  }

  .menu-bar, .view-switch, .window-controls { display: flex; }
  .window-controls { flex-shrink: 0; }
  .drag-area { flex: 1; min-width: 8px; }

  .menu-bar {
    align-items: center;
    gap: 2px;
  }

  .view-switch {
    align-self: center;
    flex-shrink: 0;
    gap: 2px;
    margin-inline-start: 6px;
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
    min-width: var(--control-size);
    min-height: var(--control-size);
    padding-inline: 10px;
    border-radius: var(--radius-control);
    color: var(--text-muted);
  }

  .menu-bar button.icon-menu {
    display: grid;
    place-items: center;
    padding-inline: 0;
  }

  .menu-bar button:hover,
  .menu-bar button[aria-expanded='true'],
  .window-controls button:not(:disabled):hover,
  .menu-panel button:not([aria-disabled='true']):is(:hover, :focus-visible) {
    background: var(--surface-hover);
    color: var(--text-primary);
  }

  .view-switch button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-height: calc(var(--control-size) - 6px);
    padding-inline: 10px;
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
    box-shadow: inset 0 0 0 1px color-mix(in oklab, var(--accent-primary) 55%, var(--surface-selected));
  }

  .view-switch button:active {
    background: var(--surface-hover);
    color: var(--text-primary);
    box-shadow: inset 0 0 0 1px var(--border-default);
  }

  .menu-panel {
    --menu-gutter: 8px;
    --menu-max-width: 18rem;
    --menu-width: min(var(--menu-max-width), calc(100% - 2 * var(--menu-gutter)));
    position: absolute;
    inset-block-start: calc(100% + 4px);
    inset-inline-start: clamp(var(--menu-gutter), var(--menu-anchor), calc(100% - var(--menu-width) - var(--menu-gutter)));
    display: flex;
    flex-direction: column;
    inline-size: var(--menu-width);
    max-block-size: calc(100dvh - var(--bar-height) - 16px);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-control);
    background: var(--surface-panel);
    box-shadow: var(--shadow-floating);
  }

  .menu-panel-wide { --menu-max-width: 22rem; }

  .menu-content {
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    padding: 4px;
    scroll-padding-block: 4px;
  }

  .menu-panel button {
    display: grid;
    grid-template-columns: 16px minmax(0, 1fr) auto;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-height: 34px;
    padding: 6px 10px;
    border-radius: 3px;
    text-align: start;
    line-height: 1.25;
  }

  .menu-panel .back {
    flex-shrink: 0;
    grid-template-columns: 16px minmax(0, 1fr);
    inline-size: auto;
    margin: 4px 4px 0;
    background: var(--surface-app);
    font-weight: 650;
  }

  .menu-panel button[aria-checked='true'] { background: var(--surface-selected); }
  .menu-panel button[aria-disabled='true'] { opacity: 0.6; cursor: default; }
  .separator { margin: 4px; border-top: 1px solid var(--border-default); }
  .menu-icon { display: grid; place-items: center; color: var(--text-muted); }
  .menu-icon.checked { color: var(--accent-primary); }
  .menu-copy { display: grid; gap: 2px; overflow-wrap: anywhere; }
  .caption { color: var(--text-muted); font-size: 12px; }
  .menu-meta {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--text-muted);
    font-size: 12px;
    max-width: 12ch;
    text-align: end;
    overflow-wrap: anywhere;
  }

  .menu-meta.has-shortcut { max-width: none; }

  .menu-panel kbd {
    font: 11px/1.3 var(--font-measured);
    white-space: nowrap;
  }

  .window-controls button {
    display: grid;
    place-items: center;
    width: var(--caption-width);
  }

  .window-controls .close:not(:disabled):hover {
    background: var(--status-fault);
    color: var(--text-on-fault);
    outline-color: currentColor;
  }

  @media (max-width: 600px) {
    .title-bar { --caption-width: 34px; }
    .brand { padding-inline: 8px; }
    .view-switch button { padding-inline: 7px; }
  }

  @media (width < 500px) and (pointer: fine) {
    .title-bar { --caption-width: 32px; }
    .brand { padding-inline-end: 4px; }
    .drag-area { min-width: 6px; }
    .menu-bar { gap: 1px; }
    .menu-bar button { min-width: 29px; }
    .view-switch { margin-inline-start: 4px; }
    .view-switch button { gap: 4px; padding-inline: 4px; }
  }

  @media (width < 410px), (width < 540px) and (pointer: coarse) {
    .title-bar { --caption-width: 32px; }
    .view-switch button { min-width: var(--control-size); }
    .view-switch span { display: none; }
  }

  @media (width < 380px) and (pointer: fine) {
    .title-bar { --caption-width: 28px; }
  }

  @media (prefers-reduced-motion: no-preference) {
    .title-bar button {
      transition: background-color var(--motion-fast), color var(--motion-fast);
    }
  }

  @media (pointer: coarse) {
    .title-bar { --bar-height: 52px; --control-size: 44px; }
    .view-switch button { min-height: 44px; }
    .menu-panel button { min-height: 44px; }
  }

  @media (max-height: 540px) {
    .title-bar { --bar-height: 36px; }
  }

  @media (max-height: 540px) and (pointer: coarse) {
    .title-bar { --bar-height: 52px; }
  }

  @media (width >= 1536px) and (height >= 720px) {
    .brand { padding-inline: 20px 12px; }
    .app-name { font-size: 15px; }
    button { font-size: 14px; }
    .view-switch { margin-inline-start: 12px; }
    .view-switch button { padding-inline: 12px; }
  }

  @media (width >= 1536px) and (height >= 720px) and (pointer: fine) {
    .title-bar { --bar-height: 48px; --control-size: 36px; }
  }
</style>
