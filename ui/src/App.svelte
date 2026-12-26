<script lang="ts">
  import { onMount } from 'svelte';
  import DeckScreen from './arcana/deck/DeckScreen.svelte';
  import PcWindow from './arcana/pc/PcWindow.svelte';
  import type { Session } from './session.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  onMount(() => session.start());
</script>

<!-- One app, two front pages. The deck has real keys, pads, knobs and buttons, so it only shows its screen. -->
{#if session.device}
  <main><DeckScreen {session} /></main>
{:else}
  <PcWindow {session} />
{/if}
