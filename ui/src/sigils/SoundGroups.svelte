<script lang="ts">
  import { untrack } from 'svelte';
  import MineTools from './MineTools.svelte';
  import OwnSounds from './OwnSounds.svelte';
  import SampleTools from './SampleTools.svelte';
  import SoundFamilies from './SoundFamilies.svelte';
  import SoundList from '../glyphs/SoundList.svelte';
  import { FAVOURITES, FIND, groupNames, MINE, OWN, type Place, RECENT, SAMPLES } from '../ready';
  import type { Session } from '../session.svelte';
  import { comeIntoView } from '../steer';

  import Button from '../sparks/Button.svelte';
  import Scroll from '../sparks/Scroll.svelte';

  type Props = { session: Session; onfind: () => void; isBack: boolean };
  const { session, onfind, isBack }: Props = $props();
  const { browsing } = $derived(session);

  /** What a group says while there is nothing in it. */
  const EMPTY: Readonly<Record<string, string>> = {
    [SAMPLES]:
      'No samples yet. Open a sample takes WAV, MP3, FLAC and AIFF files, or something you recorded here.',
    [FAVOURITES]:
      'No favorites yet. Pick a sound you like in another group, then press ☆ Favorite.',
    [RECENT]:
      'Nothing yet. The sounds you choose come here when you leave this page, the newest first.',
    [MINE]: 'Nothing is kept yet. Change a sound with its knobs, then press Keep this sound.',
  };
  /** These have sounds from every group. */
  const MIXED: readonly string[] = [FAVOURITES, RECENT];
  const tools = $derived({ [SAMPLES]: SampleTools, [MINE]: MineTools }[browsing.open]);
  /** One that can't be used is not what plays, but it is what was touched. */
  const place = $derived.by((): Place | undefined => {
    const touched = session.mine.chosen;
    return touched?.problem ? { list: 'mine', at: touched.id } : session.place;
  });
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
    <section class={{ own: tools }}>
      {#if tools}
        {const Tools = $derived(tools)}
        <header><Tools {session} /></header>
      {/if}
      {#if browsing.open === OWN}
        <OwnSounds {session} />
      {:else if browsing.open in EMPTY}
        <SoundList
          shelf={session.shelf}
          entries={browsing.entries}
          {place}
          columns={2}
          showsGroup={MIXED.includes(browsing.open)}
          empty={EMPTY[browsing.open] ?? ''}
          onpick={session.choose}
        />
      {:else}
        <SoundFamilies {session} />
      {/if}
    </section>
  {/key}
</div>

<style>
  div {
    display: grid;
    grid-template-columns: 3.2fr 11.8fr;
    gap: 0.7rem;
    min-height: 0;
  }
  .own {
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.4rem;
  }
  header {
    display: grid;
    gap: 0.3em;
  }
  section,
  nav {
    display: grid;
    min-height: 0;
  }
</style>
