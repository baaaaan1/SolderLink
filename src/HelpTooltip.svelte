<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';

  let { label, text, children }: {
    label?: string;
    text: string;
    children?: Snippet<[string]>;
  } = $props();

  const id = $props.id();
  let trigger = $state<HTMLSpanElement>();
  let tooltip = $state<HTMLSpanElement>();
  let hovered = $state(false);
  let focused = $state(false);
  let dismissed = $state(false);
  let left = $state(0);
  let top = $state(0);
  let above = $state(false);
  const open = $derived((hovered || focused) && !dismissed);

  function position() {
    if (!trigger || !tooltip) return;

    const margin = 8;
    const anchor = trigger.getBoundingClientRect();
    const { width, height } = tooltip.getBoundingClientRect();
    const viewport = document.documentElement;
    const spaceBelow = viewport.clientHeight - anchor.bottom;
    above = height + margin > spaceBelow && anchor.top > spaceBelow;
    const preferredTop = above ? anchor.top - height : anchor.bottom;
    left = Math.max(margin, Math.min(anchor.left, viewport.clientWidth - width - margin));
    top = Math.max(margin, Math.min(preferredTop, viewport.clientHeight - height - margin));
  }
</script>

<svelte:window
  onkeydown={open ? (event) => { if (event.key === 'Escape') dismissed = true; } : undefined}
  onresize={open ? position : undefined}
  onscroll={open ? position : undefined}
/>

<span
  class={['help', { 'help-icon': !children }]}
  role="presentation"
  bind:this={trigger}
  onpointerenter={(event) => {
    if (event.pointerType === 'touch') return;
    position();
    hovered = true;
    dismissed = false;
  }}
  onpointerleave={() => { hovered = false; }}
  onfocusin={(event) => {
    position();
    focused = event.target instanceof HTMLElement && event.target.matches(':focus-visible');
    dismissed = false;
  }}
  onfocusout={() => { focused = false; }}
>
  {#if children}
    {@render children(id)}
  {:else}
    <button
      type="button"
      aria-label={label}
      aria-describedby={id}
      onclick={() => {
        position();
        focused = true;
        dismissed = false;
      }}
    >
      <Icon name="info" size={16} />
    </button>
  {/if}
  <span class="tooltip" role="tooltip" {id} data-open={open} class:above
    bind:this={tooltip} style:left={`${left}px`} style:top={`${top}px`}>
    <span>{text}</span>
  </span>
</span>

<style>
  .help { display: grid; min-width: 0; }
  .help-icon { flex: none; }

  button {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--text-muted);
  }

  button:is(:hover, :focus-visible) {
    background: var(--surface-hover);
    color: var(--accent-primary);
  }

  .tooltip {
    position: fixed;
    z-index: 3;
    width: max-content;
    max-width: min(264px, calc(100vw - 16px));
    padding-top: 5px;
    visibility: hidden;
    opacity: 0;
    pointer-events: none;
  }

  .tooltip.above { padding: 0 0 5px; }

  .tooltip[data-open='true'] {
    visibility: visible;
    opacity: 1;
    pointer-events: auto;
  }

  .tooltip > span {
    display: block;
    padding: 8px 10px;
    border: 1px solid var(--border-default);
    border-radius: var(--radius-control);
    background: var(--surface-panel);
    color: var(--text-primary);
    box-shadow: var(--shadow-floating);
    font-size: 13px;
    font-weight: 400;
    overflow-wrap: anywhere;
  }

  @media (prefers-reduced-motion: no-preference) {
    button, .tooltip { transition: background-color var(--motion-fast), color var(--motion-fast), opacity var(--motion-fast); }
  }
</style>
