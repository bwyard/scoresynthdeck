<script lang="ts">
  import MarkFavourite from '../glyphs/MarkFavourite.svelte';
  import Where from '../glyphs/Where.svelte';
  import { findPath, soundPath } from '../paths';
  import { FIND } from '../ready';
  import type { Session } from '../session.svelte';
  import FindSound from './FindSound.svelte';
  import SoundGroups from './SoundGroups.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  const isFinding = $derived(session.browsing.open === FIND);
  /** Whether somebody pressed the button to come back, so that the arrows go on in the groups. */
  let isBack = $state(false);
</script>

<div>
  <Where message={session.message} path={isFinding ? findPath(session) : soundPath(session)}>
    <MarkFavourite isFavourite={session.isFavourite} onclick={session.toggleFavourite} />
  </Where>
  {#if isFinding}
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
