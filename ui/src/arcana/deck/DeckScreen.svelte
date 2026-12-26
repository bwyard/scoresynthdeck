<script lang="ts">
  import { KNOBS, PICTURE_BOX } from '../../device/measurements';
  import { slidersOf } from '../../dials';
  import type { Session, Side } from '../../session.svelte';
  import ButtonSettings from '../../sigils/ButtonSettings.svelte';
  import type { Command } from '../../commands';
  import DeckHelp from './DeckHelp.svelte';
  import DeckBeat from './DeckBeat.svelte';
  import DeckMain from './DeckMain.svelte';
  import DeckSongs from './DeckSongs.svelte';
  import Sounds from '../../sigils/Sounds.svelte';
  import { steer } from '../../steer';
  import { COMMANDS } from '../../commands';

  import Button from '../../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  type View = { side: Side; command: Command; content: typeof DeckMain };
  const VIEWS: readonly View[] = [
    { side: 'pads', command: 'back', content: DeckMain },
    { side: 'beat', command: 'beat', content: DeckBeat },
    { side: 'sounds', command: 'sounds', content: Sounds },
    { side: 'songs', command: 'songs', content: DeckSongs },
    { side: 'settings', command: 'settings', content: ButtonSettings },
    { side: 'help', command: 'help', content: DeckHelp },
  ];
  const Content = $derived(VIEWS.find(({ side }) => side === session.side)?.content ?? DeckMain);

  /** What every real knob does now, right above it. */
  const knobs = $derived(
    slidersOf(session.sound, session.part).map(({ knob, name, text }) => {
      const { x, width } = KNOBS[knob] ?? { x: 0, width: 0 };
      return {
        knob,
        name,
        text,
        middle: ((x + width / 2 - PICTURE_BOX.x) / PICTURE_BOX.width) * 100,
      };
    }),
  );
</script>

<section
  class="device"
  aria-label="Screen"
  {@attach (screen) =>
    session.steerWith((arrow) => {
      steer(screen, arrow);
    })}
>
  <nav>
    {#each VIEWS as { side, command } (side)}
      <Button
        isOn={session.side === side}
        aria-current={session.side === side ? 'page' : undefined}
        onclick={() => session.commands[command]()}>{COMMANDS[command]}</Button
      >
    {/each}
  </nav>
  <Content {session} />
  <div class="knobs">
    {#each knobs as { knob, name, text, middle } (knob)}
      <span style:left={knob === 0 ? '0.6rem' : `${String(middle)}%`}>{name} <b>{text}</b></span>
    {/each}
  </div>
</section>

<style>
  /* The 5 inch screen: 1280 x 720 shown as 800 x 450, so that fingers can hit things. */
  section {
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
  section > :global(:not(.knobs)) {
    margin: 0 0.6rem;
  }
  section :global(:focus) {
    outline: 3px solid #fff;
    outline-offset: 1px;
  }
  nav {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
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
  /* The first knob is so near the edge that a long name would fall off the screen. */
  .knobs span:first-child {
    translate: none;
  }
  b {
    color: var(--accent);
  }
</style>
