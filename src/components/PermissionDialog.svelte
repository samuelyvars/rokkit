<script lang="ts">
  import { connection } from "../lib/connection.svelte";
  import { openPrivacySettings } from "../lib/device";
</script>

<div class="backdrop">
  <div class="dialog" role="alertdialog" aria-labelledby="permission-title">
    <h2 id="permission-title">Keyboard access required</h2>
    <p>Enable Rokkit in Input Monitoring, then relaunch the app.</p>
    <div class="actions">
      <button class="primary" onclick={openPrivacySettings}>Open Settings</button>
      <button onclick={() => connection.connect({ announce: true })}>Retry</button>
    </div>
  </div>
</div>

<style>
  .backdrop {
    position: absolute;
    inset: 0;
    z-index: 5;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(11, 12, 15, 0.72);
    backdrop-filter: blur(6px);
  }

  .dialog {
    width: 400px;
    padding: 24px 26px;
    border-radius: 16px;
    text-align: center;
    background: #16181d;
    border: 1px solid var(--hairline);
    box-shadow: 0 30px 60px -20px #000;
  }

  h2 {
    margin-bottom: 8px;
    font-size: 15px;
    font-weight: 600;
  }

  p {
    margin-bottom: 18px;
    color: var(--muted);
    font-size: 12.5px;
  }

  .actions {
    display: flex;
    gap: 8px;
    justify-content: center;
  }

  button {
    padding: 7px 14px;
    border: 1px solid var(--hairline);
    border-radius: 8px;
    background: var(--surface-2);
    font-size: 12.5px;
    cursor: pointer;
  }

  button.primary {
    border-color: #fff;
    background: #fff;
    color: #000;
    font-weight: 500;
  }
</style>
