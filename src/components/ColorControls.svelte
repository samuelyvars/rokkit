<script lang="ts">
  import type { Zone } from "../lib/layout";

  let {
    color = $bindable(),
    onfill,
  }: { color: string; onfill: (zone: Zone | "all") => void } = $props();

  const SWATCHES = [
    "#ffffff", "#ff3b30", "#ff6a2b", "#ffcc00", "#34d17a", "#00d2ff", "#3d6bff", "#ff3fa4",
  ];

  const FILLS: { zone: Zone | "all"; label: string }[] = [
    { zone: "all", label: "All" },
    { zone: "letters", label: "Letters" },
    { zone: "functionRow", label: "F row" },
    { zone: "navigation", label: "Arrows" },
  ];
</script>

<label class="current" title="Custom color" style:--color={color}>
  <input type="color" bind:value={color} />
</label>

<div class="swatches">
  {#each SWATCHES as swatch (swatch)}
    <button
      class="swatch"
      class:selected={swatch === color}
      style:background={swatch}
      aria-label="Use {swatch}"
      onclick={() => (color = swatch)}
    ></button>
  {/each}
</div>

<div class="fills">
  {#each FILLS as fill (fill.zone)}
    <button class="fill" title="Paint {fill.label.toLowerCase()}" onclick={() => onfill(fill.zone)}>
      {fill.label}
    </button>
  {/each}
</div>

<style>
  .current {
    position: relative;
    flex: none;
    width: 30px;
    height: 30px;
    border-radius: 50%;
    background: var(--color);
    box-shadow:
      0 0 0 2px var(--bg),
      0 0 0 3px rgba(255, 255, 255, 0.25),
      0 0 14px var(--color);
    cursor: pointer;
  }

  .current input {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    opacity: 0;
    cursor: pointer;
  }

  .swatches {
    display: flex;
    gap: 7px;
  }

  .swatch {
    flex: none;
    width: 16px;
    height: 16px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.15);
    cursor: pointer;
    transition: transform 0.12s;
  }

  .swatch:hover {
    transform: scale(1.18);
  }

  .swatch.selected {
    box-shadow:
      0 0 0 2px var(--bg),
      0 0 0 3.5px rgba(255, 255, 255, 0.7);
  }

  .fills {
    display: flex;
    gap: 4px;
    margin-left: auto;
  }

  .fill {
    padding: 4px 9px;
    border: 1px solid var(--hairline);
    border-radius: 7px;
    background: none;
    color: var(--muted);
    font-size: 11.5px;
    white-space: nowrap;
    cursor: pointer;
    transition:
      color 0.15s,
      background 0.15s;
  }

  .fill:hover {
    color: var(--text);
    background: var(--surface-2);
  }
</style>
