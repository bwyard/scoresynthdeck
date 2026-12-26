<script lang="ts">
  import { untrack } from 'svelte';
  import MarkFavourite from '../glyphs/MarkFavourite.svelte';
  import SoundList from '../glyphs/SoundList.svelte';
  import Where from '../glyphs/Where.svelte';
  import { soundPath } from '../paths';
  import { entriesIn, FAVOURITES, groupNames, OWN } from '../ready';
  import type { Session } from '../session.svelte';

  import Button from '../sparks/Button.svelte';

  type Props = {
    session: Session;
    onfind: () => void;
    /** Whether somebody comes back from finding, so that the arrows go on from there. */
    isBack: boolean;
  };
  const { session, onfind, isBack }: Props = $props();

  const home = $derived(session.homeOf(session.selected));
  const chosen = $derived(
    [session.selected, session.place?.list ?? 'nothing', session.place?.at].join(' '),
  );
  /** Follows the sound that is picked. In between, it stays where somebody looks. */
  let open = $derived(chosen && untrack(() => home));
  let takesFocus = untrack(() => isBack);
</script>

<Where
  message={session.message}
  path={soundPath(session)}
  next="Pick a sound, or hit another pad"
/>
<nav aria-label="Groups of sounds">
  {#each groupNames(session.shelf) as name (name)}
    <Button
      size="tight"
      isOn={open === name}
      isLeft
      hasMark={home === name}
      aria-current={open === name ? 'true' : undefined}
      onclick={() => {
        open = name;
      }}>{name}</Button
    >
  {/each}
</nav>
{#key open}
  <SoundList
    entries={entriesIn(session.shelf, open)}
    place={session.place}
    columns={open === OWN ? 4 : 3}
    rows={6}
    showsGroup={open === FAVOURITES}
    followsPlace
    empty="No favourites yet. Pick a sound you like in another group, then press ☆ Add to favourites."
    onpick={session.choose}
  >
    <MarkFavourite {...session.favourite} onclick={session.toggleFavourite} />
    <Button
      size="tight"
      onclick={onfind}
      {@attach (button: HTMLButtonElement) => {
        if (takesFocus) button.focus();
        takesFocus = false;
      }}>Find a sound</Button
    >
  </SoundList>
{/key}

<style>
  /* Two columns, so that they are large enough for a finger. */
  nav {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    grid-template-rows: repeat(6, minmax(0, 1fr));
    gap: 0.3rem;
    min-height: 0;
  }
</style>
