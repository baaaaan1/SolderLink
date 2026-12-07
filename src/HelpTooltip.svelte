<script lang="ts">
  import Icon from './Icon.svelte';

  let { label, text }: { label: string; text: string } = $props();
  const id = $props.id();
  let hovered = $state(false);
  let focused = $state(false);
  let dismissed = $state(false);
  const open = $derived((hovered || focused) && !dismissed);
</script>

<svelte:window onkeydown={(event) => { if (event.key === 'Escape' && open) dismissed = true; }} />

<span
  class="help"
  role="presentation"
  onpointerenter={(event) => {
    if (event.pointerType === 'touch') return;
    hovered = true;
    dismissed = false;
  }}
  onpointerleave={() => { hovered = false; }}
>
  <button
    type="button"
    aria-label={label}
    aria-describedby={id}
    onfocus={() => { focused = true; dismissed = false; }}
    onblur={() => { focused = false; }}
    onclick={(event) => { event.currentTarget.focus(); dismissed = false; }}
  >
    <Icon name="info" size={16} />
  </button>
  <span class="tooltip" role="tooltip" {id} data-open={open}>
    <span>{text}</span>
  </span>
</span>

<style>
  .help { position: relative; flex: none; }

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
    position: absolute;
    z-index: 2;
    inset: 100% 0 auto auto;
    width: max-content;
    max-width: min(248px, calc(100vw - 64px));
    padding-top: 5px;
    visibility: hidden;
    opacity: 0;
    pointer-events: none;
  }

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
  }

  @media (prefers-reduced-motion: no-preference) {
    button, .tooltip { transition: background-color var(--motion-fast), color var(--motion-fast), opacity var(--motion-fast); }
  }
</style>
