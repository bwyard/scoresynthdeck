<script lang="ts">
  import { onMount } from 'svelte';
  import Coach from './Coach.svelte';
  import DeckScreen from './DeckScreen.svelte';
  import Footer from './Footer.svelte';
  import Help from './Help.svelte';
  import Licences from './Licences.svelte';
  import { actionOf } from './keyboard';
  import Panel from './Panel.svelte';
  import RealDeck from './RealDeck.svelte';
  import type { Session } from './session.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { fingers } = $derived(session);
  let view = $state<'panel' | 'realDeck' | 'licences'>('panel');
  const back = () => {
    view = 'panel';
  };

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
{:else if view === 'realDeck'}
  <RealDeck {session} onback={back} />
{:else if view === 'licences'}
  <Licences onback={back} />
{:else if session.side === 'help'}
  <Help {session} />
{:else}
  <Panel {session}>
    {#snippet footer()}
      {#if session.coach.guide}
        <Coach coach={session.coach} />
      {:else}
        <Footer
          keyboards={session.keyboards}
          onhelp={session.commands.help}
          onlook={() => {
            view = 'realDeck';
          }}
          onlicences={() => {
            view = 'licences';
          }}
        />
      {/if}
    {/snippet}
  </Panel>
{/if}
