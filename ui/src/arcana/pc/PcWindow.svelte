<script lang="ts">
  import type { Snippet } from 'svelte';
  import { type Action, actionOf } from '../../keyboard';
  import type { Session } from '../../session.svelte';
  import { hasRows } from '../../sides';
  import Coach from '../../sigils/pc/Coach.svelte';
  import Footer from '../../sigils/pc/Footer.svelte';
  import Help from '../Help.svelte';
  import Licences from './Licences.svelte';
  import DeckBar from '../../sigils/pc/DeckBar.svelte';
  import DeckDesk from './DeckDesk.svelte';
  import Panel from './Panel.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { fingers, desk } = $derived(session);
  let view = $state<'desk' | 'trying' | 'licences' | 'help'>('desk');
  const back = () => {
    view = 'desk';
  };

  const tip = $derived(
    hasRows(session.side)
      ? `The keys play ${session.nameFor(session.keysPart) ?? 'this sound'} now. Click a step to add the last one you heard.`
      : 'To change a pad or the piano, play it first. Then pick a sound, or press Beat grid.',
  );

  const cover = (next: 'help' | 'licences') => {
    session.endUnseen();
    view = next;
  };
  const openHelp = () => {
    cover('help');
  };
  const openLicences = () => {
    cover('licences');
  };
  const act = (by: string, action: Action) => {
    const command = action.kind === 'command' ? action.command : undefined;
    if (command === 'help') openHelp();
    else if (command === 'back' && view !== 'desk') back();
    else session.act(by, action);
  };
  const keydown = (event: KeyboardEvent) => {
    const action = actionOf(event);
    if (!action) return;
    event.preventDefault();
    if (!event.repeat) act(event.code, action);
  };
  const pointerEnd = (event: PointerEvent) => {
    fingers.letGo(`p${String(event.pointerId)}`);
  };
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

{#snippet withCoach(footer: Snippet)}
  {#if session.coach.guide}
    <Coach coach={session.coach} />
  {:else}
    {@render footer()}
  {/if}
{/snippet}

{#if view === 'licences'}
  <Licences onback={back} />
{:else if view === 'help'}
  <Help {session} isDrawn={desk.page === 'deck'} onback={back} />
{:else if desk.page === 'deck'}
  {#snippet bar()}
    <DeckBar
      keyboards={session.keyboards}
      onhelp={openHelp}
      oncontrols={() => {
        desk.show('controls');
      }}
      isTried={!session.trying.isStart}
      ontry={() => {
        view = 'trying';
      }}
      onlicences={openLicences}
    />
  {/snippet}
  <DeckDesk {session} ontried={view === 'trying' ? back : undefined}>
    {#snippet footer()}{@render withCoach(bar)}{/snippet}
  </DeckDesk>
{:else}
  {#snippet line()}
    <Footer
      keyboards={session.keyboards}
      {tip}
      onhelp={openHelp}
      onlook={() => {
        desk.show('deck');
      }}
      onlicences={openLicences}
    />
  {/snippet}
  <Panel {session}>
    {#snippet footer()}{@render withCoach(line)}{/snippet}
  </Panel>
{/if}
