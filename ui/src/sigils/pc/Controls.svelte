<script lang="ts">
  import { COMMANDS } from '../../commands';
  import { partName } from '../../parts';
  import type { Session } from '../../session.svelte';
  import Slider from '../../glyphs/Slider.svelte';

  import Button from '../../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  const isOpen = $derived(session.side === 'sounds');
  const chosen = $derived(partName(session.selected));
  /** A slider also takes the room of the knobs after it that do nothing. */
  const sliders = $derived(
    session.dials.map((slider, at, all) => ({
      slider,
      columns: `${String(slider.knob + 2)} / ${String((all[at + 1]?.knob ?? slider.knob + 1) + 2)}`,
    })),
  );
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
      aria-label={COMMANDS.previousSound}
      title={session.beside?.[0]}
      onclick={session.commands.previousSound}>◀</Button
    >
    <Button
      aria-label={COMMANDS.nextSound}
      title={session.beside?.[1]}
      onclick={session.commands.nextSound}>▶</Button
    >
  </div>
  {#each sliders as { slider, columns } (slider.knob)}
    <div class="slider" style:grid-column={columns}>
      <Slider
        {slider}
        onchange={(value) => {
          session.turnTo(slider.knob, value);
        }}
      />
    </div>
  {/each}
</div>

<style>
  /* Every slider stays where it is, also when another knob does nothing. */
  .controls {
    display: grid;
    grid-template-columns: 104px repeat(5, minmax(0, 1fr));
    gap: 8px;
    min-height: 82px;
  }
  .sound {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 5.6px;
  }
  .slider {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
  }
  .sound > :global(:first-child) {
    grid-column: 1 / -1;
  }
</style>
