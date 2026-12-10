<script lang="ts">
  import { connection } from "../lib/connection.svelte";
  import { LAYOUT_OPTIONS } from "../lib/layout";
  import type { LayoutChoice } from "../lib/settings.svelte";

  let { layout = $bindable() }: { layout: LayoutChoice } = $props();

  const statusLabel = $derived.by(() => {
    switch (connection.status) {
      case "searching":
        return "Searching…";
      case "connected":
        return connection.info?.name.replace(/^ROCCAT /, "") ?? "Connected";
      case "disconnected":
        return "Not connected";
    }
  });

  const statusTitle = $derived(
    connection.status === "connected" && connection.info
      ? `${connection.info.name} · firmware ${connection.info.firmware}`
      : "Click to reconnect",
  );
</script>

<header data-tauri-drag-region>
  <h1 data-tauri-drag-region>Rokkit</h1>
  <div class="actions">
    <select class="pill" title="Key layout" bind:value={layout}>
      <option value="auto">Auto</option>
      {#each LAYOUT_OPTIONS as option (option.value)}
        <option value={option.value}>{option.label}</option>
      {/each}
    </select>
    <button
      class="pill status {connection.status}"
      title={statusTitle}
      onclick={() => connection.connect({ announce: true })}
    >
      <span class="dot"></span>
      {statusLabel}
    </button>
  </div>
</header>

<style>
  header {
    position: relative;
    flex: none;
    height: 52px;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  h1 {
    font-size: inherit;
    font-weight: 600;
    letter-spacing: 0.2px;
    pointer-events: none;
  }

  .actions {
    position: absolute;
    right: 16px;
    display: flex;
    gap: 8px;
    align-items: center;
  }

  .pill {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    height: 26px;
    padding: 0 11px;
    border-radius: 13px;
    background: var(--surface);
    border: 1px solid var(--hairline);
    color: var(--muted);
    font-size: 12px;
    cursor: pointer;
    transition: background 0.15s;
  }

  .pill:hover {
    background: var(--surface-2);
  }

  select.pill {
    appearance: none;
    outline: none;
    width: 96px;
    text-align: center;
    text-align-last: center;
  }

  .status {
    min-width: 128px;
  }

  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--faint);
    transition:
      background 0.3s,
      box-shadow 0.3s;
  }

  .connected .dot {
    background: var(--success);
    box-shadow: 0 0 8px color-mix(in srgb, var(--success) 60%, transparent);
  }

  .disconnected .dot {
    background: var(--danger);
    box-shadow: 0 0 8px color-mix(in srgb, var(--danger) 60%, transparent);
  }
</style>
