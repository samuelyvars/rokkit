<script lang="ts">
  import type { IconName } from "../lib/icons";
  import type { LightingMode } from "../lib/settings.svelte";
  import Icon from "./Icon.svelte";

  let { mode, onselect }: { mode: LightingMode; onselect: (mode: LightingMode) => void } =
    $props();

  const MODES: { value: LightingMode; label: string; icon: IconName }[] = [
    { value: "static", label: "Static", icon: "static" },
    { value: "wave", label: "Wave", icon: "wave" },
    { value: "default", label: "ROCCAT", icon: "roccat" },
    { value: "off", label: "Off", icon: "power" },
  ];
</script>

<div class="modes" role="radiogroup" aria-label="Lighting mode">
  {#each MODES as option (option.value)}
    <button
      role="radio"
      aria-checked={mode === option.value}
      class:selected={mode === option.value}
      onclick={() => onselect(option.value)}
    >
      <Icon name={option.icon} />
      {option.label}
    </button>
  {/each}
</div>

<style>
  .modes {
    display: flex;
    gap: 2px;
    padding: 3px;
    border-radius: 10px;
    background: rgba(0, 0, 0, 0.35);
  }

  button {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 3px;
    width: 58px;
    padding: 6px 0 5px;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--muted);
    font-size: 10.5px;
    cursor: pointer;
    transition:
      background 0.15s,
      color 0.15s;
  }

  button:hover {
    color: var(--text);
  }

  button.selected {
    background: var(--surface-2);
    color: var(--text);
    box-shadow:
      0 1px 2px rgba(0, 0, 0, 0.4),
      inset 0 1px 0 rgba(255, 255, 255, 0.06);
  }
</style>
