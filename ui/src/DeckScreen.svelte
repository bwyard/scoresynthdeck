<script lang="ts">
  import { KNOBS, PICTURE_BOX } from './device/measurements';
  import { knobValues } from './parts';
  import type { Session, Side } from './session.svelte';
  import ButtonSettings from './ButtonSettings.svelte';
  import type { Command } from './commands';
  import DeckBeat from './DeckBeat.svelte';
  import DeckMain from './DeckMain.svelte';
  import DeckSongs from './DeckSongs.svelte';
  import Sounds from './Sounds.svelte';
  import { steer } from './steer';
  import { COMMANDS } from './commands';

  type Props = { session: Session };
  const { session }: Props = $props();

  type View = { side: Side; command: Command; content: typeof DeckMain };
  const VIEWS: readonly View[] = [
    { side: 'pads', command: 'back', content: DeckMain },
    { side: 'beat', command: 'beat', content: DeckBeat },
    { side: 'sounds', command: 'sounds', content: Sounds },
    { side: 'songs', command: 'songs', content: DeckSongs },
    { side: 'settings', command: 'settings', content: ButtonSettings },
  ];
  const Content = $derived(VIEWS.find(({ side }) => side === session.side)?.content ?? DeckMain);

  /** What every real knob does now, right above it. */
  const knobs = $derived.by(() => {
    const names = [...(session.sound?.labels ?? []), 'Volume'];
    const values = knobValues(session.part);
    return KNOBS.map((knob, at) => ({
      name: names[at] ?? '',
      percent: Math.round((values[at] ?? 0) * 100),
      middle: ((knob.x + knob.width / 2 - PICTURE_BOX.x) / PICTURE_BOX.width) * 100,
    }));
  });
</script>

<main
  class="device"
  {@attach (screen) =>
    session.steerWith((arrow) => {
      steer(screen, arrow);
    })}
>
  <nav>
    {#each VIEWS as { side, command } (side)}
      <button
        class={{ on: session.side === side }}
        aria-current={session.side === side ? 'page' : undefined}
        onclick={() => session.commands[command]()}>{COMMANDS[command]}</button
      >
    {/each}
  </nav>
  <Content {session} />
  <div class="knobs">
    {#each knobs as { name, percent, middle }, at (at)}
      <span style:left="{middle}%">{name} <b>{percent}</b></span>
    {/each}
  </div>
</main>

<style>
  /* The 5 inch screen: 1280 x 720 shown as 800 x 450, so that fingers can hit things. */
  main {
    zoom: var(--zoom, 1.6);
    box-sizing: border-box;
    width: 800px;
    height: 450px;
    padding: 0.5rem 0 0.3rem;
    display: grid;
    grid-template-rows: 42px minmax(0, 1fr) auto;
    gap: 0.5rem;
    background: #1d1b22;
  }
  main > :global(:not(.knobs)) {
    margin: 0 0.6rem;
  }
  main :global(:focus) {
    outline: 3px solid #fff;
    outline-offset: 1px;
  }
  nav {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 0.4rem;
  }
  .knobs {
    position: relative;
    height: 1.4rem;
  }
  .knobs span {
    position: absolute;
    translate: -50% 0;
    white-space: nowrap;
    font-size: 0.85rem;
  }
  b {
    color: var(--accent);
  }
</style>
