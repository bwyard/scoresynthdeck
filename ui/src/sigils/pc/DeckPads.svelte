<script lang="ts">
  import type { Item } from '../../device/measurements';
  import { colourOf } from '../../parts';
  import type { Placer } from '../../placing';
  import { createRoving } from '../../roving.svelte';
  import type { Session } from '../../session.svelte';
  import Held from '../../sparks/Held.svelte';

  type Props = { session: Session; pads: readonly Item[]; place: Placer };
  const { session, pads, place }: Props = $props();

  let group = $state<HTMLElement>();
  const roving = createRoving(() => pads.length, 4);
  const moveFrom = (at: number) => (key: string) => {
    const next = roving.after(at, key);
    if (next !== undefined) group?.querySelectorAll('button')[next]?.focus();
    return next !== undefined;
  };
</script>

<!-- They have no words, as on the real one. The name of the sound is said when the mouse is on it. -->
<div bind:this={group} role="group" aria-label="Pads">
  {#each pads as pad, at (pad.name)}
    <Held
      label="{pad.name}, {session.padName(at + 1)}"
      title={session.padName(at + 1)}
      style="{place(pad)}; --colour: {colourOf(at + 1)}"
      class={[
        'pad',
        { lit: session.lights.isPlaying(at + 1), chosen: session.selected === at + 1 },
      ]}
      tabindex={roving.tabindex(at)}
      onmove={moveFrom(at)}
      onpress={(by) => {
        roving.stay(at);
        session.hitPad(by, at + 1);
      }}
    />
  {/each}
</div>

<style>
  div {
    display: contents;
  }
  /* A light behind soft rubber. It shines in the colour of its sound while that plays. */
  div :global(.pad) {
    border: 1px solid #1a181e;
    border-radius: 9%;
    background: radial-gradient(
      circle at 50% 45%,
      color-mix(in srgb, var(--accent), #fff 14%),
      var(--accent) 75%
    );
  }
  div :global(.pad.chosen) {
    box-shadow:
      inset 0 0 0 2px #1a181e,
      inset 0 0 0 4px #fff;
  }
  div :global(.pad.lit) {
    background: radial-gradient(circle at 50% 45%, #fff 25%, var(--colour));
    box-shadow: 0 0 14px 5px var(--colour);
  }
</style>
