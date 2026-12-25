<script lang="ts">
  import Field from './Field.svelte'
  import { type StepMode, sim } from '../state/sim.svelte'
  import { formatClock, formatDuration } from '../lib/time'

  const modes: { id: StepMode; label: string }[] = [
    { id: 'fixed', label: 'Fixed' },
    { id: 'dynamic', label: 'Dynamic' },
    { id: 'auto', label: 'Auto' },
  ]

  // Physics steps per real second at the current settings.
  const stepsPerSec = $derived(Math.round(sim.speed / sim.dt))
</script>

<aside class="surface">
  <header>
    <button class="btn play" onclick={() => sim.toggle()} aria-label={sim.running ? 'Pause' : 'Play'}>
      <svg viewBox="0 0 16 16" aria-hidden="true">
        {#if sim.running}
          <path d="M5 3v10M11 3v10" />
        {:else}
          <path d="M4.5 3v10l8-5z" />
        {/if}
      </svg>
    </button>
    <div class="status">
      <span class="clock">t = {formatClock(sim.time)}</span>
      {#if sim.running && sim.slowdown > 1.05}
        <span class="lag">
          {Number.isFinite(sim.slowdown) ? `${sim.slowdown.toFixed(1)}× slower` : 'stalled'}
        </span>
      {/if}
    </div>
  </header>

  <section>
    <h2 class="section-title">Time</h2>

    <Field label="speed" units="speed" bind:value={() => sim.speed, (v) => sim.setSpeed(v)} />

    <div class="label-row">
      <span>Step</span>
      <div class="segmented" role="radiogroup" aria-label="Step mode">
        {#each modes as m (m.id)}
          <button
            role="radio"
            aria-checked={sim.stepMode === m.id}
            class:active={sim.stepMode === m.id}
            onclick={() => sim.setStepMode(m.id)}>{m.label}</button
          >
        {/each}
      </div>
    </div>

    {#if sim.stepMode === 'fixed'}
      <Field label="dt" units="dt" bind:value={() => sim.fixedDt, (v) => sim.setFixedDt(v)} />
    {:else if sim.stepMode === 'dynamic'}
      <Field label="dt =" unit="× speed" bind:value={() => sim.dtFactor, (v) => sim.setDtFactor(v)} />
    {/if}

    <p class="readout">
      dt = {formatDuration(sim.dt)} · {stepsPerSec.toLocaleString('en-US')} steps/s
    </p>
  </section>
</aside>

<style>
  aside {
    position: fixed;
    top: var(--edge);
    right: var(--edge);
    width: 264px;
  }

  header {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 14px;
  }
  .play {
    flex: none;
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    padding: 0;
  }
  .play svg {
    width: 18px;
    height: 18px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .status {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .clock {
    font: 700 14px var(--mono);
  }
  .lag {
    font: 700 11px var(--mono);
    color: var(--warn);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px;
    border-top: var(--line);
  }
  section .section-title {
    margin-bottom: 2px;
  }

  .label-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-top: 4px;
    font-size: 12px;
    font-weight: 600;
  }

  /* Step mode toggle */
  .segmented {
    display: flex;
    border: var(--line);
    border-radius: 999px;
    overflow: hidden;
  }
  .segmented button {
    height: 26px;
    padding: 0 11px;
    font: inherit;
    font-size: 11px;
    color: var(--text);
    background: none;
    border: none;
    cursor: pointer;
  }
  .segmented button + button {
    border-left: var(--line);
  }
  .segmented button:focus-visible {
    outline-offset: -3px; /* the pill clips anything outside it */
  }
  .segmented button:hover {
    background: var(--hover);
  }
  .segmented button.active {
    background: var(--action);
  }

  .readout {
    margin: 0;
    font: 11px var(--mono);
    color: var(--text-dim);
  }
</style>
