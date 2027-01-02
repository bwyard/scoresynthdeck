<script lang="ts">
  import { partText } from '../arranging';
  import { COMMANDS } from '../commands';
  import Boxes from '../glyphs/Boxes.svelte';
  import Layers from '../glyphs/Layers.svelte';
  import NotesPlayed from '../glyphs/NotesPlayed.svelte';
  import { soundPath } from '../paths';
  import type { Session } from '../session.svelte';

  import Button from '../sparks/Button.svelte';
  import Wave from '../sparks/Wave.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { tape } = $derived(session);
  const ways = $derived([
    ...(session.easy.text ? [`Keys: ${session.easy.text}`] : []),
    ...(session.repeating.isOn ? [`Hold to repeat: ${session.repeating.text}`] : []),
  ]);

  /** They have no names until the sounds are there. */
  const [before = '', after = ''] = $derived(session.beside ?? []);
  const path = $derived(soundPath(session));

  const recordingKeys = $derived(tape.paused ? 'PAUSED ' : '● REC ');
  const recording = $derived(tape.listening ? '● MIC ' : tape.recording ? recordingKeys : '');
  /** Nobody knows yet how many bars the first recording gets. */
  const isCounting = $derived(tape.song.grows && session.looping.boxes.at !== null);
  const where = $derived(isCounting ? `${session.looping.boxes.seconds} s` : tape.where);
</script>

<div
  class={{ screen: true, helped: ways.length }}
  role="group"
  aria-label="The sound and its layers"
>
  <div class="line">
    <span>{path.slice(0, 2).join(' › ')}{session.isChanged ? ' › changed' : ''}</span>
    <span class={{ hot: recording }}
      >{#if recording}<Boxes boxes={session.looping.boxes} />
      {/if}{recording && ' '}{recording}{where}</span
    >
  </div>
  <div class="names">
    <strong>{session.nameFor(session.selected) ?? '...'}</strong>
    <NotesPlayed lights={session.lights} />
  </div>
  <div class="beside">
    <button
      type="button"
      aria-label="{COMMANDS.previousSound}, {before}"
      disabled={!before}
      onclick={session.commands.previousSound}>◀ {before}</button
    >
    <button
      type="button"
      aria-label="{COMMANDS.nextSound}, {after}"
      disabled={!after}
      onclick={session.commands.nextSound}>{after} ▶</button
    >
    {#if partText(tape.song)}<b>{partText(tape.song)}</b>{/if}
    {#if tape.recording}
      <Button size="tight" isOn={tape.paused} onclick={tape.togglePause}
        >{tape.paused ? 'Go on' : 'Pause'}</Button
      >
    {/if}
  </div>
  {#if ways.length}
    <div>
      {#each ways as way (way)}<p>{way}</p>{/each}
    </div>
  {/if}
  <Wave wave={session.wave} />
  <div class="layers">
    <Layers
      layers={tape.song.layers}
      onmute={(layer, muted) => tape.edit({ kind: 'mute', layer, muted })}
    />
    <Button size="tight" onclick={() => session.show('layers')}>Layers</Button>
    {#if session.shows('Groups')}
      <Button size="tight" onclick={() => session.show('groups')}>Groups</Button>
    {/if}
  </div>
</div>

<style>
  .screen {
    display: grid;
    grid-template-rows: auto auto auto minmax(0, 1fr) auto;
    grid-template-columns: minmax(0, 1fr);
    gap: 0.3rem;
    min-height: 0;
    background: #0c1412;
    color: #9ff2cf;
    border: 3px solid #100e13;
    border-radius: 12px;
    padding: 0.4rem 0.8rem;
    font-family: ui-monospace, Consolas, monospace;
  }
  .helped {
    grid-template-rows: auto auto auto auto minmax(0, 1fr) auto;
  }
  p {
    margin: 0;
    color: var(--accent);
    white-space: nowrap;
  }
  .line {
    display: flex;
    justify-content: space-between;
    white-space: pre;
  }
  /* Where Previous and Next go. */
  .beside {
    display: flex;
    gap: 1.5rem;
  }
  /* They look like words, and take no more room. A finger gets the room above and below them too. */
  .beside > button {
    position: relative;
    min-height: 0;
    padding: 0;
    border: 0;
    border-radius: 3px;
    background: none;
    line-height: inherit;
    /* Only the words are paler, not the frame of the arrows. */
    color: color-mix(in srgb, currentColor 75%, transparent);
  }
  .beside > button::after {
    content: '';
    position: absolute;
    inset: 50% -0.6rem auto;
    height: 52px;
    transform: translateY(-50%);
  }
  .beside > :nth-child(3) {
    margin-left: auto;
  }
  .layers {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    grid-auto-flow: column;
    align-items: center;
    gap: 0.6em;
  }
  .names {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 1rem;
    white-space: nowrap;
  }
  strong {
    font-size: 1.9rem;
    line-height: 1.1;
  }
  .hot {
    --box: #ff8080;
    color: #ff8080;
  }
</style>
