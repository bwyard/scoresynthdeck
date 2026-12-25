<script lang="ts">
  import { onMount } from 'svelte';
  import DeckScreen from './DeckScreen.svelte';
  import Footer from './Footer.svelte';
  import { actionOf } from './keyboard';
  import Panel from './Panel.svelte';
  import RealDeck from './RealDeck.svelte';
  import type { Session } from './session.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { fingers } = $derived(session);
  let asRealDeck = $state(false);

  const keydown = (event: KeyboardEvent) => {
    const action = actionOf(event);
    if (!action) return;
    event.preventDefault();
    if (!event.repeat) session.act(event.code, action);
  };
  const pointerEnd = (event: PointerEvent) => {
    fingers.letGo(`p${String(event.pointerId)}`);
  };

  onMount(() => session.start());
</script>

<svelte:window
  onkeydown={keydown}
  onkeyup={(event) => {
    fingers.letGo(event.code);
  }}
  onblur={fingers.letAllGo}
  onpointerup={pointerEnd}
  onpointercancel={pointerEnd}
/>

{#if session.device}
  <DeckScreen {session} />
{:else if asRealDeck}
  <RealDeck
    {session}
    onback={() => {
      asRealDeck = false;
    }}
  />
{:else}
  <Panel {session}>
    {#snippet footer()}
      <Footer
        keyboards={session.keyboards}
        onlook={() => {
          asRealDeck = true;
        }}
      />
    {/snippet}
  </Panel>
{/if}
