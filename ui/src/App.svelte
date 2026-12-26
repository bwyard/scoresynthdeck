<script lang="ts">
  import { onMount } from 'svelte';
  import DeckScreen from './arcana/deck/DeckScreen.svelte';
  import PcWindow from './arcana/pc/PcWindow.svelte';
  import type { Session } from './session.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  onMount(() => session.start());
  $effect(() => {
    Object.entries(session.looks.colours).forEach(([name, colour]) => {
      document.documentElement.style.setProperty(name, colour);
    });
  });
</script>

<!-- One app, two front pages. The deck has real keys, pads, knobs and buttons, so it only shows its screen.
     Until the deck has said which one it is, there is nothing to see. -->
{#if session.front === 'deck'}
  <main>
    <h1 class="unseen">Synth Deck</h1>
    <DeckScreen {session} />
  </main>
{:else if session.front === 'computer'}
  <PcWindow {session} />
{/if}
