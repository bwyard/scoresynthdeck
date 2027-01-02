<script lang="ts">
  import NameBox, { NAME_IT } from '../glyphs/NameBox.svelte';
  import MarkFavourite from '../glyphs/MarkFavourite.svelte';
  import Where from '../glyphs/Where.svelte';
  import { findPath, soundPath } from '../paths';
  import { FIND } from '../ready';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import FindSound from './FindSound.svelte';
  import SoundGroups from './SoundGroups.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  const isFinding = $derived(session.browsing.open === FIND);
  const { grid, mine, returning } = $derived(session);
  const hint = $derived.by(() => {
    if (grid.isAdding) return 'Touch a sound or hit a pad. Then press Add this sound';
    if (grid.picksFor !== undefined)
      return `The row ${grid.picksFor} gets what you touch. So does the piano`;
    return returning.name === undefined
      ? 'Touch a sound to hear it'
      : 'You hear it now. It stays when you leave this page';
  });
  /** Whether somebody pressed the button to come back, so that the arrows go on in the groups. */
  let isBack = $state(false);
</script>

<div>
  <Where
    news={session.news}
    path={isFinding ? findPath(session) : soundPath(session)}
    next={mine.naming ? NAME_IT : hint}
  >
    {#if grid.isAdding && !mine.naming}
      <Button size="tight" onclick={grid.add}>Add this sound</Button>
    {/if}
    {#if returning.name !== undefined && !mine.naming}
      <Button size="tight" onclick={returning.goBack}>Back to {returning.name}</Button>
    {/if}
    <MarkFavourite isFavourite={session.isFavourite} onclick={session.toggleFavourite} />
    {#if !mine.naming}
      <Button size="tight" onclick={() => session.showEffects(null)}>Effects of this sound</Button>
    {/if}
  </Where>
  {#if mine.naming}
    <NameBox
      label="Name of this sound"
      name={mine.naming.name}
      done={mine.naming.isNew ? 'Keep it' : 'Take this name'}
      ondone={mine.take}
      onback={mine.endNaming}
    />
  {:else if isFinding}
    <FindSound
      {session}
      onback={() => {
        isBack = true;
        session.browsing.goHome();
      }}
    />
  {:else}
    <SoundGroups
      {session}
      {isBack}
      onfind={() => {
        isBack = false;
        session.browsing.openGroup(FIND);
      }}
    />
  {/if}
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.35rem;
    min-height: 0;
  }
</style>
