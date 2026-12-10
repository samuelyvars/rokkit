<script lang="ts">
  import { toast } from "../lib/toast.svelte";
</script>

<div class="toast" class:visible={toast.visible} class:error={toast.isError} role="status">
  {toast.message}
</div>

<style>
  .toast {
    position: absolute;
    bottom: 14px;
    left: 50%;
    transform: translate(-50%, 6px);
    font-size: 11.5px;
    color: var(--muted);
    opacity: 0;
    pointer-events: none;
    transition:
      opacity 0.25s,
      transform 0.25s;
  }

  .toast.visible {
    opacity: 1;
    transform: translate(-50%, 0);
  }

  .toast.error {
    color: #ff8a84;
  }
</style>
