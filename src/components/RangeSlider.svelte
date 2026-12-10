<script lang="ts">
  import type { IconName } from "../lib/icons";
  import Icon from "./Icon.svelte";

  interface Props {
    value: number;
    min: number;
    max: number;
    icon: IconName;
    /** Visible label next to the icon. */
    label?: string;
    /** Accessible name and tooltip, when there is no visible label. */
    title?: string;
    format?: (value: number) => string;
    oninput: () => void;
  }

  let {
    value = $bindable(),
    min,
    max,
    icon,
    label,
    title,
    format = String,
    oninput,
  }: Props = $props();

  const progress = $derived(((value - min) / (max - min)) * 100);
</script>

<label class="slider" {title}>
  <Icon name={icon} size={15} />
  {#if label}<span class="label">{label}</span>{/if}
  <input
    type="range"
    {min}
    {max}
    aria-label={label ?? title}
    style:--progress="{progress}%"
    bind:value
    {oninput}
  />
  <span class="value">{format(value)}</span>
</label>

<style>
  .slider {
    display: flex;
    align-items: center;
    gap: 9px;
    color: var(--muted);
  }

  .label,
  .value {
    font-size: 11.5px;
  }

  .value {
    width: 30px;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  input {
    appearance: none;
    width: 96px;
    height: 4px;
    border-radius: 2px;
    outline: none;
    background: linear-gradient(
      to right,
      var(--text) var(--progress),
      rgba(255, 255, 255, 0.12) var(--progress)
    );
  }

  input::-webkit-slider-thumb {
    appearance: none;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 4px rgba(0, 0, 0, 0.6);
    cursor: pointer;
  }
</style>
