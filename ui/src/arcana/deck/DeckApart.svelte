<script lang="ts">
  import { titleOf } from '../../arranging';
  import { filesText } from '../../apart.svelte';
  import Where from '../../glyphs/Where.svelte';
  import type { Session } from '../../session.svelte';
  import Button from '../../sparks/Button.svelte';
  import Scroll from '../../sparks/Scroll.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { apart, tape } = $derived(session);
  const isArranged = $derived(tape.song.order.length > 0);
  const choices = $derived([
    { name: titleOf(tape.song, tape.song.open), whole: false },
    { name: 'Whole song', whole: true },
  ]);

  $effect(() => {
    // A layer can be turned off, or a change taken back, while this is open.
    void apart.refresh(tape.song);
  });
</script>

<div class="page">
  <Where
    news={session.news}
    path={['Menu', 'Songs', 'Layers apart']}
    next="A sound file of every layer"
  >
    {#if isArranged}
      {#each choices as { name, whole } (whole)}
        <Button
          isOn={apart.isWhole === whole}
          aria-pressed={apart.isWhole === whole}
          disabled={apart.progress !== null}
          onclick={() => apart.setWhole(whole)}>{name}</Button
        >
      {/each}
    {/if}
    <Button onclick={session.commands.songs}>All songs</Button>
  </Where>
  <section>
    <Scroll>
      <ul aria-label="Files of this song">
        {#each apart.layers as { name, isOff } (name)}
          <li class={{ off: isOff }}>
            <span>{name}</span><small>{isOff ? 'Off, so no file' : 'Gets a file'}</small>
          </li>
        {:else}
          <li>There is nothing in the song yet</li>
        {/each}
      </ul>
    </Scroll>
    <div class="make" role="group" aria-label="Make the files">
      <Button
        isOn={apart.progress !== null}
        disabled={apart.count === 0 && apart.progress === null}
        onclick={apart.toggle}>{apart.progress ? 'Stop' : `Make ${filesText(apart.count)}`}</Button
      >
      {#if apart.progress}
        <p>Making file {Math.max(apart.progress[0], 1)} of {apart.progress[1]}</p>
      {:else if apart.result}
        <p>{apart.result}</p>
      {:else}
        <p>
          All of them begin together and are equally long, so they fit in another music program.
          They have the delay and the groups in them.
        </p>
      {/if}
    </div>
  </section>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
    gap: 0.4em;
    min-height: 0;
  }
  section {
    display: grid;
    grid-template-columns: minmax(0, 1.5fr) minmax(0, 1fr);
    gap: 0.8em;
    min-height: 0;
  }
  ul {
    display: grid;
    gap: 0.3em;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 0.6em;
    padding: 0.45em 0.5em;
    background: #26232c;
    border-radius: 0.4em;
  }
  .off span {
    text-decoration: line-through;
  }
  small {
    white-space: nowrap;
  }
  .make {
    display: grid;
    align-content: start;
    gap: 0.6em;
    min-height: 0;
    overflow-y: auto;
  }
  p {
    margin: 0;
    font-size: 0.85em;
    overflow-wrap: anywhere;
  }
</style>
