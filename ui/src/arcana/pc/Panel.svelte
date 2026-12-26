<script lang="ts">
  import type { Snippet } from 'svelte';
  import BeatOfAll from '../../sigils/pc/BeatOfAll.svelte';
  import Controls from '../../sigils/pc/Controls.svelte';
  import Pads from '../../sigils/pc/Pads.svelte';
  import Piano from '../../sigils/pc/Piano.svelte';
  import { PICTURE } from '../../device/measurements';
  import DeckScreen from '../deck/DeckScreen.svelte';
  import type { Session } from '../../session.svelte';
  import Transport from '../../sigils/pc/Transport.svelte';

  type Props = { session: Session; footer: Snippet };
  const { session, footer }: Props = $props();

  /** How high a window has to be to show the whole deck. In a lower one all of it gets smaller. */
  const WHOLE = 738;
  /** In a narrower window all of it gets smaller too, so that nothing is cut off. */
  const NARROWEST = 960;
  let height = $state(WHOLE);
  let across = $state(NARROWEST);
  let width = $state(0);
</script>

<svelte:window bind:innerHeight={height} bind:innerWidth={across} />

<main style:zoom={Math.min(1, height / WHOLE, across / NARROWEST)}>
  <h1 class="unseen">Synth Deck</h1>
  <section>
    <div class="left">
      <!-- The same screen as on the real deck. Only the beat has room here for all sounds at once. -->
      <div class="glass" style:--zoom={width / PICTURE.width} bind:clientWidth={width}>
        <DeckScreen {session} beat={BeatOfAll} />
      </div>
      <Controls {session} />
    </div>
    <Pads {session} />
  </section>

  <Transport {session} />

  <Piano {session} />
  {@render footer()}
</main>

<style>
  main {
    box-sizing: border-box;
    max-width: 1060px;
    margin: 0.5rem auto;
    padding: 1rem 1.2rem;
    display: grid;
    gap: 0.75rem;
    background: linear-gradient(#37333f, #2b2832);
    border: 2px solid #47424f;
    border-radius: 22px;
  }
  section {
    display: grid;
    grid-template-columns: 1.5fr 1fr;
    gap: 1.2rem;
  }
  .left {
    display: grid;
    align-content: start;
    gap: 0.7rem;
    min-width: 0;
  }
  .glass {
    aspect-ratio: 16 / 9;
    overflow: hidden;
    border-radius: 12px;
    box-shadow: 0 0 0 3px #100e13;
  }
</style>
