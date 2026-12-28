<script lang="ts">
  import { CAP, reachOf } from '../../device/decks';
  import type { Item } from '../../device/measurements';
  import { lying, type Placer } from '../../placing';
  import type { Session } from '../../session.svelte';
  import Fader from '../../sparks/Fader.svelte';

  type Props = {
    session: Session;
    sliders: readonly Item[];
    place: Placer;
    /** Pixels per millimetre. */
    scale: number;
  };
  const { session, sliders, place, scale }: Props = $props();

  /** How high its name is, and how far it stays away from the slider. */
  const NAME = { height: 2.4, away: 0.8 } as const;
  const shown = $derived(
    sliders.map((slider) => {
      const reach = reachOf(slider);
      return {
        name: slider.name,
        slot: slider.window ?? slider,
        isUp: slider.height > slider.width,
        reach,
        above: {
          ...slider,
          y: Math.min(slider.y, reach.y) - NAME.away - NAME.height,
          height: NAME.height,
        },
        fader: session.faders.named(slider.name),
      };
    }),
  );
  const cap = $derived(
    `--long: ${String(CAP.long * scale)}px; --wide: ${String(CAP.wide * scale)}px`,
  );
</script>

{#each shown as { name, slot, isUp, reach, above, fader } (name)}
  <span class={{ up: isUp }} style={place(above)}>{name}</span>
  <i style={place(slot)}></i>
  <Fader
    label={name}
    value={fader?.value ?? 0}
    text={fader?.text}
    {isUp}
    style="{place(isUp ? lying(reach) : reach)}; {cap}"
    onchange={(value) => {
      void fader?.turnTo(value);
    }}
  />
{/each}

<style>
  span {
    display: grid;
    place-content: end center;
    font-size: max(var(--words), 9px);
    line-height: 1;
    white-space: nowrap;
  }
  /* On a small picture the name grows away from the pads. */
  .up {
    place-content: start center;
  }
  i {
    background: var(--paint-slot);
    border-radius: 99px;
    box-shadow: inset 0 1px 2px #000;
  }
</style>
