<script lang="ts">
  import type { Zone } from "../lib/layout";
  import type { LightingMode, Settings } from "../lib/settings.svelte";
  import ColorControls from "./ColorControls.svelte";
  import ModePicker from "./ModePicker.svelte";
  import RangeSlider from "./RangeSlider.svelte";

  interface Props {
    settings: Settings;
    onfill: (zone: Zone | "all") => void;
    /** Called when a change must be sent to the keyboard. */
    onchange: () => void;
  }

  let { settings, onfill, onchange }: Props = $props();

  const NOTES: Partial<Record<LightingMode, string>> = {
    default: "ROCCAT built-in effect, run by the keyboard.",
    off: "Backlight off.",
  };

  function selectMode(mode: LightingMode) {
    settings.mode = mode;
    onchange();
  }
</script>

<div class="dock">
  <section>
    <ModePicker mode={settings.mode} onselect={selectMode} />
  </section>

  <section class="grow">
    {#if settings.mode === "static"}
      <ColorControls bind:color={settings.color} {onfill} />
    {:else if settings.mode === "wave"}
      <RangeSlider
        bind:value={settings.speed}
        min={1}
        max={11}
        icon="speed"
        label="Speed"
        oninput={onchange}
      />
    {:else}
      <span class="note">{NOTES[settings.mode]}</span>
    {/if}
  </section>

  <section>
    <RangeSlider
      bind:value={settings.brightness}
      min={1}
      max={100}
      icon="brightness"
      title="Brightness"
      format={(value) => `${value}%`}
      oninput={onchange}
    />
  </section>
</div>

<style>
  .dock {
    flex: none;
    display: flex;
    align-items: center;
    width: min(980px, calc(100% - 32px));
    margin: 0 auto 22px;
    padding: 10px;
    border: 1px solid var(--hairline);
    border-radius: 16px;
    background: rgba(255, 255, 255, 0.03);
    backdrop-filter: blur(20px);
  }

  section {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 40px;
    padding: 0 12px;
  }

  section + section {
    border-left: 1px solid var(--hairline);
  }

  .grow {
    flex: 1;
  }

  .note {
    color: var(--faint);
    font-size: 12px;
  }
</style>
