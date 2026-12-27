<script lang="ts">
  import SettingsHead from './SettingsHead.svelte';
  import type { Session } from '../session.svelte';
  import { songNote } from '../show.svelte';
  import { savedAt } from '../song';
  import Button from '../sparks/Button.svelte';
  import Scroll from '../sparks/Scroll.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { concert: show, tape, commands } = $derived(session);
  const now = $derived(show.now);
  const next = $derived(
    show.isAdding ? 'Pick the songs in their order' : 'Which songs, and in which order',
  );
</script>

<div class="page">
  <SettingsHead {session} page="show" {next} />
  <section aria-label={show.isAdding ? 'All songs' : 'Songs of the show'}>
    <Scroll>
      {#if show.isAdding}
        {#each tape.saved as name (name)}
          <Button isLeft onclick={() => show.add(name)}>{savedAt(name)}</Button>
        {:else}
          <p>No saved songs yet. New song puts this one in the list.</p>
        {/each}
      {:else}
        <!-- One song can be in it more than once. -->
        {#each now.songs as song, place (place)}
          <Button
            isLeft
            isOn={place === now.at}
            hasMark={place === (show.isOn ? now.next : show.at)}
            aria-pressed={place === (show.isOn ? now.next : show.at)}
            note={songNote(now, song, place) || undefined}
            onclick={() => {
              show.pick(place);
            }}>{place + 1}. {savedAt(song.name)}</Button
          >
        {:else}
          <p>
            Add your songs in the order you play them. Each is ready before the one before it ends.
          </p>
        {/each}
      {/if}
    </Scroll>
  </section>
  <section class="buttons" aria-label="The show">
    {#if show.asked !== null}
      <p>
        {show.asked === 0
          ? 'No song was changed. End the show?'
          : `You changed ${String(show.asked)} of them. Put these beside the saved ones?`}
      </p>
      {#if show.asked > 0}
        <Button onclick={() => show.end(true)}>Keep the changed ones too</Button>
      {/if}
      <Button onclick={() => show.end(false)}>End it, all as saved</Button>
      <!-- Where "End the show" was, so that pressing twice by accident does nothing. -->
      <Button onclick={show.stay}>Go on with the show</Button>
    {:else if show.isOn}
      <Button
        isOn={now.isWaiting}
        aria-pressed={now.isWaiting}
        disabled={now.next === null}
        note="At the next bar. Again takes it back"
        onclick={commands.nextSong}>Next song</Button
      >
      <Button
        isOn={now.byItself}
        aria-pressed={now.byItself}
        note="Where one ends, the next begins"
        onclick={show.toggleByItself}>Go on by itself</Button
      >
      <Button onclick={show.askToEnd}>End the show</Button>
    {:else if show.isAdding}
      <Button isOn onclick={show.toggleAdding}>That is all</Button>
    {:else}
      <Button onclick={show.toggleAdding}>Add songs</Button>
      <div class="pair">
        <Button disabled={show.at === 0} onclick={show.earlier}>Earlier</Button>
        <Button disabled={show.at >= now.songs.length - 1} onclick={show.later}>Later</Button>
      </div>
      <Button disabled={now.songs.length === 0} onclick={show.takeOut}>Take it out</Button>
      <Button
        isOn={now.byItself}
        aria-pressed={now.byItself}
        note="Where one ends, the next begins"
        onclick={show.toggleByItself}>Go on by itself</Button
      >
      <Button disabled={now.songs.length === 0} onclick={show.begin}>Start with this song</Button>
    {/if}
  </section>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1.5fr) minmax(0, 1fr);
    gap: 0.6rem;
    min-height: 0;
  }
  section {
    display: grid;
    min-height: 0;
  }
  section:not(.buttons) :global(button) {
    min-height: 52px;
  }
  .buttons {
    grid-auto-rows: minmax(0, 1fr);
    gap: 0.5rem;
  }
  .pair {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.5rem;
  }
  .page :global(small) {
    overflow: hidden;
    font-size: 0.85rem;
    text-overflow: ellipsis;
  }
  p {
    margin: 0;
    line-height: 1.3;
  }
</style>
