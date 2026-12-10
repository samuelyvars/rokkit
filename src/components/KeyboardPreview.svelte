<!--
  Live preview of the keyboard lighting. In static mode, keys can be painted
  by clicking or dragging; Option-click picks the color of a key.
-->
<script lang="ts">
  import type { Key } from "../lib/layout";
  import type { LightingMode } from "../lib/settings.svelte";

  interface Props {
    keys: Key[];
    mode: LightingMode;
    brightness: number;
    speed: number;
    colors: Record<number, string>;
    /** Color applied by painting. */
    paintColor: string;
    onpickcolor: (color: string) => void;
    /** Called once a paint stroke is finished. */
    onpaintend: () => void;
  }

  let {
    keys,
    mode,
    brightness,
    speed,
    colors = $bindable(),
    paintColor,
    onpickcolor,
    onpaintend,
  }: Props = $props();

  const UNIT_PX = 44;
  const GAP_PX = 5;
  const RAINBOW = "#ff3b30, #ffcc00, #34d17a, #00d2ff, #a24bff";

  const editable = $derived(mode === "static");
  const width = $derived(Math.max(...keys.map((k) => k.x + k.width)));
  const height = $derived(Math.max(...keys.map((k) => k.y + k.height)));

  /** Preview intensity, from 0 (off) to 1 (full brightness). */
  const intensity = $derived(mode === "off" ? 0 : 0.35 + (0.65 * brightness) / 100);
  const waveDuration = $derived(`${(14 - speed) * 0.7}s`);

  function colorOf(key: Key): string | null {
    switch (mode) {
      case "static":
        return colors[key.id] ?? null;
      case "off":
        return null;
      default:
        // Effects run on the keyboard itself: show a rainbow that the CSS animates.
        return `hsl(${Math.round((key.x / width) * 300)} 95% 58%)`;
    }
  }

  const glow = $derived.by(() => {
    if (mode === "off") return "transparent";
    if (mode !== "static") return `linear-gradient(90deg, ${RAINBOW})`;
    const lit = [...new Set(keys.map((k) => colors[k.id]).filter(Boolean))].slice(0, 6);
    if (lit.length === 0) return "transparent";
    if (lit.length === 1) lit.push(lit[0]);
    return `linear-gradient(90deg, ${lit.join(", ")})`;
  });

  // Painting: the first key clicked toggles; dragging paints every key crossed.
  let painting = false;
  let strokeStarted = false;

  function paint(key: Key) {
    if (!strokeStarted && colors[key.id] === paintColor) delete colors[key.id];
    else colors[key.id] = paintColor;
    strokeStarted = true;
  }

  function handlePointerDown(event: MouseEvent, key: Key) {
    if (!editable) return;
    if (event.altKey) {
      if (colors[key.id]) onpickcolor(colors[key.id]);
      return;
    }
    painting = true;
    strokeStarted = false;
    paint(key);
  }

  function handlePointerEnter(key: Key) {
    if (painting) paint(key);
  }

  function handlePointerUp() {
    if (!painting) return;
    painting = false;
    onpaintend();
  }
</script>

<svelte:window onmouseup={handlePointerUp} />

<div
  class="preview"
  class:animated={mode === "wave" || mode === "default"}
  style:--intensity={intensity}
  style:--cycle={mode === "wave" ? waveDuration : "18s"}
>
  <div class="glow" style:background={glow}></div>
  <div class="case">
    <div
      class="board"
      class:editable
      style:width="{width * UNIT_PX - GAP_PX}px"
      style:height="{height * UNIT_PX - GAP_PX}px"
    >
      {#each keys as key (key.id)}
        {@const color = colorOf(key)}
        <div
          class="key"
          class:unlit={!color}
          class:small={key.label.length > 2}
          style:--color={color ?? "#000"}
          style:left="{key.x * UNIT_PX}px"
          style:top="{key.y * UNIT_PX}px"
          style:width="{key.width * UNIT_PX - GAP_PX}px"
          style:height="{key.height * UNIT_PX - GAP_PX}px"
          role="presentation"
          onmousedown={(event) => handlePointerDown(event, key)}
          onmouseenter={() => handlePointerEnter(key)}
        >
          {key.label}
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .preview {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .glow {
    position: absolute;
    width: 760px;
    height: 260px;
    border-radius: 50%;
    filter: blur(90px);
    opacity: calc(0.45 * var(--intensity));
    pointer-events: none;
    transition:
      background 0.4s,
      opacity 0.3s;
  }

  .case {
    position: relative;
    padding: 16px;
    border-radius: 18px;
    background: linear-gradient(180deg, #17191e, #111317);
    box-shadow:
      0 1px 0 rgba(255, 255, 255, 0.06) inset,
      0 30px 60px -20px #000,
      0 0 0 1px #000;
  }

  .board {
    position: relative;
  }

  .key {
    position: absolute;
    display: flex;
    padding: 6px 7px;
    border-radius: 7px;
    font-size: 11px;
    font-weight: 500;
    color: color-mix(in srgb, var(--color) calc(100% * var(--intensity)), #6b707a);
    text-shadow: 0 0 6px color-mix(in srgb, var(--color) calc(70% * var(--intensity)), transparent);
    background: linear-gradient(
      180deg,
      color-mix(in srgb, var(--color) calc(9% * var(--intensity)), #24272d),
      color-mix(in srgb, var(--color) calc(5% * var(--intensity)), #191b20)
    );
    box-shadow:
      0 0 0 1px rgba(0, 0, 0, 0.55),
      inset 0 1px 0 rgba(255, 255, 255, 0.07),
      inset 0 -2px 0 color-mix(in srgb, var(--color) calc(60% * var(--intensity)), transparent),
      0 2px 6px 0 color-mix(in srgb, var(--color) calc(90% * var(--intensity)), transparent),
      0 0 16px 2px color-mix(in srgb, var(--color) calc(45% * var(--intensity)), transparent);
    transition:
      box-shadow 0.25s,
      transform 0.08s;
  }

  .key.small {
    font-size: 9.5px;
  }

  .key.unlit {
    color: #6b707a;
    text-shadow: none;
  }

  .editable .key {
    cursor: crosshair;
  }

  .editable .key:hover {
    transform: translateY(-1px);
  }

  .animated .board {
    animation: hue-cycle var(--cycle) linear infinite;
  }

  .animated .glow {
    animation: glow-cycle var(--cycle) linear infinite;
  }

  @keyframes hue-cycle {
    to {
      filter: hue-rotate(360deg);
    }
  }

  @keyframes glow-cycle {
    from {
      filter: blur(90px) hue-rotate(0deg);
    }
    to {
      filter: blur(90px) hue-rotate(360deg);
    }
  }
</style>
