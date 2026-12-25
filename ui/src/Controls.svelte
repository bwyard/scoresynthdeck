<script lang="ts">
  import Knob from './Knob.svelte';
  import { knobValues } from './parts';
  import type { Session } from './session.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  const labels = $derived([...(session.sound?.labels ?? []), 'Volume']);
  const values = $derived(knobValues(session.part));
  const isOpen = $derived(session.side === 'sounds');
</script>

<div class="controls">
  <div class="sound">
    <button class={{ on: isOpen }} aria-expanded={isOpen} onclick={session.commands.sounds}>
      {isOpen ? 'Done' : 'Sounds'}
    </button>
    <button aria-label="Previous sound" onclick={session.commands.previousSound}>◀</button>
    <button aria-label="Next sound" onclick={session.commands.nextSound}>▶</button>
  </div>
  {#each labels as label, knob (knob)}
    <Knob
      {label}
      value={values[knob] ?? 0}
      onchange={(value) => {
        session.turnTo(knob, value);
      }}
    />
  {/each}
</div>

<style>
  .controls {
    display: flex;
    justify-content: space-between;
    min-height: 82px;
  }
  .sound {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.35rem;
    width: 110px;
  }
  .sound :first-child {
    grid-column: 1 / -1;
  }
</style>
