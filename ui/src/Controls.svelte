<script lang="ts">
  import { slidersOf } from './dials';
  import type { Session } from './session.svelte';
  import Slider from './Slider.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  const isOpen = $derived(session.side === 'sounds');
</script>

<div class="controls">
  <div class="sound">
    <button
      type="button"
      class={{ on: isOpen }}
      aria-expanded={isOpen}
      onclick={session.commands.sounds}
    >
      Sounds
    </button>
    <button type="button" aria-label="Previous sound" onclick={session.commands.previousSound}
      >◀</button
    >
    <button type="button" aria-label="Next sound" onclick={session.commands.nextSound}>▶</button>
  </div>
  {#each slidersOf(session.sound, session.part) as slider (slider.knob)}
    <Slider
      {slider}
      onchange={(value) => {
        session.turnTo(slider.knob, value);
      }}
    />
  {/each}
</div>

<style>
  .controls {
    display: flex;
    gap: 0.9rem;
    min-height: 82px;
  }
  .sound {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.35rem;
    flex: 0 0 104px;
  }
  .sound :first-child {
    grid-column: 1 / -1;
  }
</style>
