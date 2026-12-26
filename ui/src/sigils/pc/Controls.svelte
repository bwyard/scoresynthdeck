<script lang="ts">
  import { slidersOf } from '../../dials';
  import { partName } from '../../parts';
  import type { Session } from '../../session.svelte';
  import Slider from '../../glyphs/Slider.svelte';

  import Button from '../../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  const isOpen = $derived(session.side === 'sounds');
  const chosen = $derived(partName(session.selected));
</script>

<div class="controls">
  <div class="sound">
    <Button
      note="for {chosen}"
      isOn={isOpen}
      aria-expanded={isOpen}
      onclick={session.commands.sounds}>Sounds</Button
    >
    <Button
      aria-label="Previous sound"
      title={session.beside?.[0]}
      onclick={session.commands.previousSound}>◀</Button
    >
    <Button aria-label="Next sound" title={session.beside?.[1]} onclick={session.commands.nextSound}
      >▶</Button
    >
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
  .sound > :global(:first-child) {
    grid-column: 1 / -1;
  }
</style>
