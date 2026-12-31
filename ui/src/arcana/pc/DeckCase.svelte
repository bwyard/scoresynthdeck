<script lang="ts">
  import type { DrawnDeck, Piece } from '../../device/chosen';
  import type { Snippet } from 'svelte';
  import { PAINTED } from '../../device/paint';
  import { drawnFor, placer } from '../../placing';
  import type { Session } from '../../session.svelte';
  import DeckButtons from '../../sigils/pc/DeckButtons.svelte';
  import DeckFaders from '../../sigils/pc/DeckFaders.svelte';
  import DeckKeys from '../../sigils/pc/DeckKeys.svelte';
  import DeckKnobs from '../../sigils/pc/DeckKnobs.svelte';
  import DeckScroll from '../../sigils/pc/DeckScroll.svelte';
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
  /** WebKit makes no letters smaller than about 9 pixels. A smaller case is drawn at this scale, and then shrunk. */
  const SMALLEST = 2;
  const drawnAt = $derived(Math.max(scale, SMALLEST));
  const place = $derived(placer(drawnAt));
  const drawn = $derived(drawnFor(deck.drawn, deck.picture.width * drawnAt));
  /** Some layouts have a few buttons beside the sliders and the piano. */
  const underPads = $derived(Math.max(...deck.pads.map(({ y, height }) => y + height)));
  const upper = $derived(deck.buttons.filter(({ y }) => y < underPads));
  const lower = $derived(deck.buttons.filter(({ y }) => y >= underPads));
  const pieces: Readonly<Record<Piece, Snippet>> = {
    screen,
    buttons,
    arrows,
    pads,
    knobs,
    sliders,
    lower: lowerButtons,
    keys,
  };
  const pixels = (millimetres: number) => `${String(millimetres * drawnAt)}px`;
</script>

{#snippet screen()}
  <div class="glass" style={place(deck.glass)}></div>
  <div
    class="picture"
    style="{place(deck.picture)}; --zoom: {(deck.picture.width * drawnAt) / drawn.width}"
  >
    <DeckScreen {session} {...drawn} knobCount={deck.knobs.length} knobsFrom={deck.knobsFrom} />
  </div>
{/snippet}
{#snippet buttons()}<DeckButtons {session} buttons={upper} {place} />{/snippet}
{#snippet arrows()}
  <DeckButtons {session} arrows={deck.arrows} {place} />
  {#if deck.scroll}<DeckScroll {session} knob={deck.scroll} {place} />{/if}
{/snippet}
{#snippet pads()}<DeckPads {session} pads={deck.pads} {place} />{/snippet}
{#snippet knobs()}<DeckKnobs {session} knobs={deck.knobs} {place} />{/snippet}
{#snippet sliders()}<DeckFaders
    {session}
    sliders={deck.sliders}
    {place}
    scale={drawnAt}
  />{/snippet}
{#snippet lowerButtons()}<DeckButtons {session} buttons={lower} {place} />{/snippet}
{#snippet keys()}<DeckKeys {session} keys={deck.keys} {place} />{/snippet}

<div
  class="case"
  style="{PAINTED}; width: {pixels(deck.width)}; height: {pixels(deck.height)}; --corner: {pixels(
    deck.corner,
  )}; --words: {pixels(WORDS)}"
  style:transform={scale < drawnAt ? `scale(${String(scale / drawnAt)})` : undefined}
>
  <svg viewBox="0 0 {deck.width} {deck.height}" aria-hidden="true">
    {#each deck.soundHoles as { x, y, across }, at (at)}
      <circle cx={x} cy={y} r={across / 2} />
    {/each}
  </svg>
  {#if deck.free}<div class="free" style={place(deck.free)}></div>{/if}
  {#each deck.order as piece (piece)}{@render pieces[piece]()}{/each}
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
    /* The edge in steps. A blur inside something this large takes WebKit half a second at every change. */
    box-shadow:
      inset 0 1px #ffffffe3,
      inset 0 1px 0 1px #ffffff1a,
      inset 0 -2px 0 -1px #00000017,
      inset 0 -2px #00000019,
      inset 0 -2px 0 1px #00000013,
      inset 0 -2px 0 2px #0000000a,
      inset 0 -2px 0 3px #00000004,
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
  .free {
    border: 1px dashed var(--paint-words);
    border-radius: 12%;
    opacity: 0.5;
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
