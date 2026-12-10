<script lang="ts">
  import { onMount } from "svelte";
  import ControlDock from "./components/ControlDock.svelte";
  import KeyboardPreview from "./components/KeyboardPreview.svelte";
  import PermissionDialog from "./components/PermissionDialog.svelte";
  import TitleBar from "./components/TitleBar.svelte";
  import Toast from "./components/Toast.svelte";
  import { connection } from "./lib/connection.svelte";
  import { lightingRequest } from "./lib/device";
  import { buildKeys, FALLBACK_LAYOUT, ZONES, type Zone } from "./lib/layout";
  import { saveSettings, settings } from "./lib/settings.svelte";

  const layout = $derived(
    settings.layout === "auto" ? (connection.info?.layout ?? FALLBACK_LAYOUT) : settings.layout,
  );
  const keys = $derived(buildKeys(layout));

  $effect(() => saveSettings(settings));

  onMount(() => {
    connection.connect();
  });

  function sendToKeyboard() {
    connection.scheduleApply(() => lightingRequest(settings, keys));
  }

  function fill(zone: Zone | "all") {
    const ids = zone === "all" ? keys.map((key) => key.id) : ZONES[zone];
    for (const id of ids) settings.colors[id] = settings.color;
    sendToKeyboard();
  }
</script>

<main>
  <TitleBar bind:layout={settings.layout} />

  <div class="stage">
    <KeyboardPreview
      {keys}
      mode={settings.mode}
      brightness={settings.brightness}
      speed={settings.speed}
      bind:colors={settings.colors}
      paintColor={settings.color}
      onpickcolor={(color) => (settings.color = color)}
      onpaintend={sendToKeyboard}
    />
    <Toast />
    {#if connection.permissionRequired}
      <PermissionDialog />
    {/if}
  </div>

  <ControlDock {settings} onfill={fill} onchange={sendToKeyboard} />
</main>

<style>
  main {
    height: 100%;
    display: flex;
    flex-direction: column;
  }

  .stage {
    position: relative;
    flex: 1;
    min-height: 0;
    display: flex;
    align-items: center;
    justify-content: center;
  }
</style>
