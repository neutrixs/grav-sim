<script lang="ts">
  import { view } from '../state/view.svelte'
</script>

<div>
  <span class="tick"></span>
  {view.gridLabel}
</div>

<style>
  div {
    position: fixed;
    left: var(--edge);
    bottom: var(--edge);
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px;
    font: 12px/1 var(--mono);
    background: var(--surface);
    border: var(--line);
    border-radius: 999px;
    pointer-events: none;
    user-select: none;
  }

  .tick {
    width: 10px;
    height: 10px;
    box-sizing: border-box;
    border: var(--line);
  }
</style>
