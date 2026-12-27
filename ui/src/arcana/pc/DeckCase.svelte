<script lang="ts">
  import type { DrawnDeck } from '../../device/chosen';
  import { PAINTED } from '../../device/paint';
  import { drawnFor, placer } from '../../placing';
  import type { Session } from '../../session.svelte';
  import DeckButtons from '../../sigils/pc/DeckButtons.svelte';
  import DeckFaders from '../../sigils/pc/DeckFaders.svelte';
  import DeckKeys from '../../sigils/pc/DeckKeys.svelte';
  import DeckKnobs from '../../sigils/pc/DeckKnobs.svelte';
  import DeckPads from '../../sigils/pc/DeckPads.svelte';
  import DeckScreen from '../deck/DeckScreen.svelte';

  type Props = {
    session: Session;
    deck: DrawnDeck;
    /** Pixels per millimetre. */
    scale: number;
  };
  const { session, deck, scale }: Props = $props();

  /** How high the words on the case are, in millimetres. */
  const WORDS = 2.3;
  const place = $derived(placer(scale));
  const drawn = $derived(drawnFor(deck.drawn, deck.picture.width * scale));
  const pixels = (millimetres: number) => `${String(millimetres * scale)}px`;
</script>

<div
  class="case"
  style="{PAINTED}; width: {pixels(deck.width)}; height: {pixels(deck.height)}; --corner: {pixels(
    deck.corner,
  )}; --words: {pixels(WORDS)}"
>
  <div class="glass" style={place(deck.glass)}></div>
  <div
    class="picture"
    style="{place(deck.picture)}; --zoom: {(deck.picture.width * scale) / drawn.width}"
  >
    <DeckScreen {session} {...drawn} knobCount={deck.knobs.length} />
  </div>
  <svg viewBox="0 0 {deck.width} {deck.height}" aria-hidden="true">
    {#each deck.soundHoles as { x, y, across }, at (at)}
      <circle cx={x} cy={y} r={across / 2} />
    {/each}
  </svg>
  <DeckButtons {session} buttons={deck.buttons} arrows={deck.arrows} {place} />
  <DeckPads {session} pads={deck.pads} {place} />
  <DeckKnobs {session} knobs={deck.knobs} {place} />
  <DeckFaders {session} sliders={deck.sliders} {place} {scale} />
  <DeckKeys {session} keys={deck.keys} {place} />
</div>

<style>
  .case {
    position: relative;
    flex: none;
    margin: auto;
    color: var(--paint-words);
    background: linear-gradient(
      125deg,
      color-mix(in srgb, var(--paint-case), #fff 30%),
      var(--paint-case) 45%,
      color-mix(in srgb, var(--paint-case), #000 9%)
    );
    border-radius: var(--corner);
    box-shadow:
      inset 0 1px 1px #fff,
      inset 0 -2px 3px #0005,
      0 6px 16px #0007;
  }
  .glass {
    background: #050406;
    border-radius: 2px;
    box-shadow: 0 0 0 2px #7d8088;
  }
  .picture {
    overflow: hidden;
    color: #f1edf7;
  }
  svg {
    position: absolute;
    inset: 0;
    fill: var(--paint-hole);
    pointer-events: none;
  }
  /* The usual white line is hard to see on a light case. */
  .case :global(:is(:focus-visible, [data-pointed]):not(.device *)) {
    outline: 3px solid var(--paint-words);
    outline-offset: 2px;
    box-shadow: 0 0 0 7px var(--accent);
  }
</style>
