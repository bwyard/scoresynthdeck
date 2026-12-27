<script lang="ts">
  import { untrack } from 'svelte';
  import SampleTools from './SampleTools.svelte';
  import SoundList from '../glyphs/SoundList.svelte';
  import { FAVOURITES, FIND, groupNames, SAMPLES } from '../ready';
  import type { Session } from '../session.svelte';
  import { comeIntoView } from '../steer';

  import Button from '../sparks/Button.svelte';
  import Scroll from '../sparks/Scroll.svelte';

  type Props = { session: Session; onfind: () => void; isBack: boolean };
  const { session, onfind, isBack }: Props = $props();
  const { browsing } = $derived(session);

  const isOwn = $derived(browsing.open === SAMPLES);
  let takesFocus = untrack(() => isBack);
  const openView = (button: HTMLElement) => {
    comeIntoView(button);
    if (takesFocus) button.focus();
    takesFocus = false;
  };
</script>

<div>
  <nav aria-label="Groups of sounds">
    <Scroll>
      <Button size="tight" isLeft onclick={onfind}>{FIND}</Button>
      {#each groupNames(session.shelf) as name (name)}
        {const isOpen = $derived(browsing.open === name)}
        <Button
          size="tight"
          isOn={isOpen}
          isLeft
          hasMark={browsing.home === name}
          aria-current={isOpen ? 'true' : undefined}
          onclick={() => {
            browsing.openGroup(name);
          }}
          {@attach isOpen && openView}>{name}</Button
        >
      {/each}
    </Scroll>
  </nav>
  <!-- Another group begins at its top again. -->
  {#key browsing.open}
    <section class={{ own: isOwn }}>
      {#if isOwn}<SampleTools {session} />{/if}
      <SoundList
        entries={browsing.entries}
        place={session.place}
        columns={2}
        showsGroup={browsing.open === FAVOURITES}
        empty={isOwn
          ? 'No samples yet. Open a sample takes WAV, MP3, FLAC and AIFF files, or something you recorded here.'
          : 'No favourites yet. Pick a sound you like in another group, then press ☆ Favourite.'}
        onpick={session.choose}
      />
    </section>
  {/key}
</div>

<style>
  div {
    display: grid;
    grid-template-columns: 4fr 11fr;
    gap: 0.7rem;
    min-height: 0;
  }
  .own {
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.4rem;
  }
  section,
  nav {
    display: grid;
    min-height: 0;
  }
</style>
