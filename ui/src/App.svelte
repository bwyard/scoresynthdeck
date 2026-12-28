<script lang="ts">
  import { onMount } from 'svelte';
  import DeckScreen from './arcana/deck/DeckScreen.svelte';
  import PcWindow from './arcana/pc/PcWindow.svelte';
  import { DRAWN_WIDTH } from './device/measurements';
  import type { Session } from './session.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  const DRAWN = DRAWN_WIDTH.planned;
  /** The deck shows only its screen, and all of it, whatever its shape is. */
  let width = $state(0);
  let height = $state(0);

  onMount(() => session.start());
  $effect(() => (session.clicks.isOn ? session.clicks.listen() : undefined));
  $effect(() => {
    Object.entries(session.looks.colours).forEach(([name, colour]) => {
      document.documentElement.style.setProperty(name, colour);
    });
  });
</script>

<svelte:window bind:innerWidth={width} bind:innerHeight={height} />

<!-- One app, two front pages. The deck has real keys, pads, knobs and buttons, so it only shows its screen.
     Until the deck has said which one it is, there is nothing to see. -->
{#if session.front === 'deck'}
  <main style:--zoom={width / DRAWN}>
    <h1 class="unseen">Synth Deck</h1>
    <DeckScreen {session} width={DRAWN} height={(DRAWN * height) / width} />
  </main>
{:else if session.front === 'computer'}
  <PcWindow {session} />
{/if}
