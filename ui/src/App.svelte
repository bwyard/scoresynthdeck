<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { onMount } from 'svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import * as deck from './deck';
  import Knob from './Knob.svelte';

  const KEY_COUNT = 25;
  const POINTS = 512;

  let sounds = $state<deck.Sound[]>([]);
  let parts = $state<deck.Part[]>([]);
  let selected = $state(0);
  let lowest = $state(48);
  let recording = $state(false);
  let playing = $state(false);
  let hasTake = $state(false);
  let choosing = $state(false);
  let message = $state('Play something!');
  let status = $state<deck.Status>({ keyboards: [], buffer: 0 });
  let wave = $state.raw<number[]>(Array(POINTS).fill(0));
  const lit = new SvelteSet<string>();
  /** The note held by each computer key or finger, so that the right one is let go. */
  const held = new Map<string, { part: number; note: number }>();
  let previewEnd: ReturnType<typeof setTimeout> | undefined;

  const part = $derived(parts[selected]);
  const sound = $derived(part && sounds[part.sound]);
  const notes = $derived(Array.from({ length: KEY_COUNT }, (_, at) => lowest + at));
  const whites = $derived(notes.filter((note) => !deck.isBlack(note)));
  const path = $derived(wave.map((x, at) => `${(at * 100) / POINTS},${20 - x * 19}`).join(' '));

  const letGo = (by: string) => {
    const was = held.get(by);
    if (!was) return;
    held.delete(by);
    deck.play({ kind: 'noteOff', ...was });
  };
  const press = (by: string, to: number, note: number) => {
    letGo(by);
    held.set(by, { part: to, note });
    deck.play({ kind: 'noteOn', part: to, note, velocity: 0.8 });
  };
  const letAllGo = () => [...held.keys()].forEach(letGo);

  const hitPad = (by: string, pad: number) => {
    const note = parts[pad]?.note;
    if (note === undefined) return;
    selected = pad;
    press(by, pad, note);
  };
  const hitKey = (by: string, note: number) => {
    selected = 0;
    press(by, 0, note);
  };
  /** Changes the sound, and plays it once unless that would end up in the recording. */
  const choose = (next: number) => {
    letGo('preview');
    deck.play({ kind: 'sound', part: selected, sound: next });
    if (recording) return;
    press('preview', selected, selected === 0 ? 60 : (part?.note ?? 60));
    clearTimeout(previewEnd);
    previewEnd = setTimeout(() => letGo('preview'), 500);
  };
  const pick = (by: number) => {
    if (part) choose((part.sound + by + sounds.length) % sounds.length);
  };
  const octave = (by: number) => {
    lowest = Math.min(84, Math.max(24, lowest + by * 12));
  };

  const toggleRecord = async () => {
    recording = !recording;
    hasTake = await deck.record(recording);
    if (recording) message = 'Recording starts at your first note';
    else message = hasTake ? 'Recorded. Press Play to hear it' : 'No notes, so nothing was recorded';
  };
  const togglePlay = async () => {
    if (recording) await toggleRecord();
    playing = await deck.tape(!playing);
  };
  const save = async () => {
    message = await deck.save().then(
      (where) => `Saved: ${where}`,
      (problem) => `Not saved: ${problem}`,
    );
  };

  const shortcuts: Readonly<Record<string, () => void>> = {
    Space: () => hasTake && void togglePlay(),
    Escape: () => (choosing = false),
    KeyR: () => void toggleRecord(),
    KeyZ: () => octave(-1),
    KeyX: () => octave(1),
    ArrowLeft: () => pick(-1),
    ArrowRight: () => pick(1),
  };
  const keydown = (event: KeyboardEvent) => {
    if (event.ctrlKey || event.altKey || event.metaKey) return;
    const above = deck.PIANO_KEYS[event.code];
    const pad = /^Digit([1-8])$/.exec(event.code)?.[1];
    const act =
      above !== undefined
        ? () => hitKey(event.code, lowest + above)
        : pad
          ? () => hitPad(event.code, Number(pad))
          : shortcuts[event.code];
    if (!act) return;
    event.preventDefault();
    if (!event.repeat) act();
  };

  const light = (from: string, event: deck.DeckEvent) => {
    if (event.kind === 'noteOn') lit.add(`${from}:${event.part}:${event.note}`);
    if (event.kind === 'noteOff') lit.delete(`${from}:${event.part}:${event.note}`);
  };
  const isLit = (to: number, note: number) => lit.has(`live:${to}:${note}`) || lit.has(`tape:${to}:${note}`);

  onMount(() => {
    const following = [
      listen<deck.DeckEvent>('live', ({ payload }) => {
        light('live', payload);
        parts = deck.changed(parts, sounds, payload);
      }),
      listen<deck.DeckEvent>('tape', ({ payload }) => light('tape', payload)),
      listen('tape-ended', () => {
        playing = false;
        [...lit].filter((key) => key.startsWith('tape:')).forEach((key) => lit.delete(key));
      }),
      listen<number[]>('drawing', ({ payload }) => {
        wave = [...wave, ...payload].slice(-POINTS);
      }),
    ];
    void deck.everything().then((all) => {
      sounds = all.sounds;
      parts = all.parts;
      if (all.problem) message = `No sound: ${all.problem}`;
    });
    const look = () =>
      void deck.status().then((now) => {
        status = now;
      });
    look();
    const timer = setInterval(look, 2000);
    return () => {
      clearInterval(timer);
      following.forEach((started) => void started.then((stop) => stop()));
    };
  });
</script>

<svelte:window
  onkeydown={keydown}
  onkeyup={(event) => letGo(event.code)}
  onblur={letAllGo}
  onpointerup={(event) => letGo(`p${event.pointerId}`)}
  onpointercancel={(event) => letGo(`p${event.pointerId}`)}
/>

<main>
  <section class="top">
    <div class="left">
      <div class="screen">
        <div class="line">
          <span>{selected === 0 ? 'PIANO' : `PAD ${selected}`}</span>
          <span class={{ hot: recording }}>{recording ? '● REC' : playing ? '▶ PLAY' : ''}</span>
        </div>
        <strong>{sound?.name ?? '...'}</strong>
        <svg viewBox="0 0 100 40" preserveAspectRatio="none" aria-hidden="true"><polyline points={path} /></svg>
        <div class="message" role="status">{message}</div>
      </div>
      <div class="knobs">
        {#each sound?.labels ?? [] as label, knob (knob)}
          <Knob
            {label}
            value={part?.knobs[knob] ?? 0}
            onchange={(value) => deck.play({ kind: 'knob', part: selected, knob, value })}
          />
        {/each}
      </div>
      <div class="buttons">
        <button aria-label="Previous sound" onclick={() => pick(-1)}>◀</button>
        <button class={{ on: choosing }} aria-expanded={choosing} onclick={() => (choosing = !choosing)}>
          {choosing ? 'Done' : 'Sounds'}
        </button>
        <button aria-label="Next sound" onclick={() => pick(1)}>▶</button>
        <button class={{ rec: recording }} onclick={toggleRecord}>{recording ? 'Stop' : 'Record'} <kbd>R</kbd></button>
        <button class={{ on: playing }} disabled={!hasTake} onclick={togglePlay}>
          {playing ? 'Stop' : 'Play'} <kbd>Space</kbd>
        </button>
        <button disabled={!hasTake || recording} onclick={save}>Save</button>
      </div>
    </div>
    {#if choosing}
      <div class="list">
        <h2>Pick a sound for {selected === 0 ? 'the piano' : `pad ${selected}`}</h2>
        {#each sounds as { name }, at (name)}
          <button class={{ on: part?.sound === at }} aria-pressed={part?.sound === at} onclick={() => choose(at)}>
            {name}
          </button>
        {/each}
      </div>
    {:else}
    <div class="pads">
      {#each parts.slice(1) as pad, at (at)}
        <button
          class={["pad", { lit: isLit(at + 1, pad.note), chosen: selected === at + 1 }]}
          onpointerdown={(event) => hitPad(`p${event.pointerId}`, at + 1)}
        >
          <small>{at + 1}</small>{sounds[pad.sound]?.name}
        </button>
      {/each}
    </div>
    {/if}
  </section>

  <section class="keyboard">
    <button aria-label="Octave down" onclick={() => octave(-1)}>−<br /><kbd>Z</kbd></button>
    <div class="piano" style:--whites={whites.length}>
      {#each notes as note (note)}
        <button
          class={[deck.isBlack(note) ? "black" : "white", { lit: isLit(0, note) }]}
          style:--at={whites.filter((white) => white < note).length}
          aria-label="Note {note}"
          tabindex="-1"
          onpointerdown={(event) => {
            event.currentTarget.releasePointerCapture(event.pointerId);
            hitKey(`p${event.pointerId}`, note);
          }}
          onpointerenter={(event) => {
            const by = `p${event.pointerId}`;
            if (held.get(by)?.part === 0) press(by, 0, note);
          }}>{deck.letter(note - lowest)}</button
        >
      {/each}
    </div>
    <button aria-label="Octave up" onclick={() => octave(1)}>+<br /><kbd>X</kbd></button>
  </section>

  <footer>
    <span>To change a pad or the piano, play it, then press Sounds.</span>
    <span>
      {status.keyboards.length ? `Plugged in: ${status.keyboards.join(', ')}` : 'No MIDI keyboard plugged in'}
    </span>
  </footer>
</main>

<style>
  :global(body) {
    margin: 0;
    background: #17151b;
    color: #f1edf7;
    font: 15px/1.3 system-ui, sans-serif;
    user-select: none;
  }
  main {
    --accent: #ff9d5c;
    box-sizing: border-box;
    max-width: 1000px;
    margin: 1rem auto;
    padding: 1.4rem;
    display: grid;
    gap: 1.2rem;
    background: linear-gradient(#37333f, #2b2832);
    border: 2px solid #47424f;
    border-radius: 22px;
  }
  button {
    font: inherit;
    color: inherit;
    background: #46414f;
    border: 0;
    border-bottom: 3px solid #1d1a22;
    border-radius: 9px;
    padding: 0.6rem;
    cursor: pointer;
  }
  button:disabled {
    opacity: 0.45;
    cursor: default;
  }
  button:focus-visible {
    outline: 3px solid #fff;
    outline-offset: 2px;
  }
  .top {
    display: grid;
    grid-template-columns: 1.15fr 1fr;
    gap: 1.4rem;
  }
  .left {
    display: grid;
    gap: 1rem;
    align-content: space-between;
  }
  .screen {
    background: #0c1412;
    color: #9ff2cf;
    border: 3px solid #100e13;
    border-radius: 12px;
    padding: 0.8rem 1.1rem;
    font-family: ui-monospace, Consolas, monospace;
  }
  .screen strong {
    display: block;
    font-size: 1.7rem;
  }
  .screen svg {
    display: block;
    width: 100%;
    height: 60px;
  }
  .screen polyline {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    vector-effect: non-scaling-stroke;
  }
  .line {
    display: flex;
    justify-content: space-between;
  }
  .hot {
    color: #ff8080;
  }
  .message {
    font-size: 0.8rem;
    min-height: 2.6em;
    overflow-wrap: anywhere;
    user-select: text;
  }
  .knobs {
    display: flex;
    justify-content: space-around;
    min-height: 84px;
  }
  .buttons {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 0.5rem;
  }
  .on {
    background: var(--accent);
    color: #1c1206;
  }
  .rec {
    background: #b52f2f;
  }
  kbd {
    margin-left: 0.3rem;
    padding: 0 0.3rem;
    font: 0.7rem system-ui, sans-serif;
    border: 1px solid currentColor;
    border-radius: 4px;
  }
  .keyboard kbd {
    margin: 0;
  }
  .list {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    grid-template-rows: auto repeat(8, 1fr);
    gap: 0.4rem;
  }
  .list h2 {
    grid-column: 1 / -1;
    margin: 0;
    font-size: 1rem;
  }
  .list button {
    padding: 0.2rem;
    font-size: 0.85rem;
  }
  .pads {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 0.6rem;
  }
  .pad {
    height: 92px;
    display: grid;
    align-content: space-between;
    text-align: left;
    font-size: 0.78rem;
    touch-action: none;
  }
  .pad.chosen {
    box-shadow: inset 0 0 0 2px var(--accent);
  }
  .pad.lit {
    background: var(--accent);
    color: #1c1206;
  }
  .keyboard {
    display: grid;
    grid-template-columns: 44px 1fr 44px;
    gap: 0.6rem;
  }
  .piano {
    position: relative;
    height: 140px;
    touch-action: none;
  }
  .piano button {
    position: absolute;
    display: grid;
    place-content: end center;
    padding: 0 0 0.5rem;
    font-size: 0.8rem;
    touch-action: none;
  }
  .piano .white {
    left: calc(100% / var(--whites) * var(--at));
    width: calc(100% / var(--whites) - 3px);
    height: 100%;
    background: #f3efe6;
    color: #4a4453;
  }
  .piano .black {
    left: calc(100% / var(--whites) * (var(--at) - 0.3));
    width: calc(60% / var(--whites));
    height: 60%;
    z-index: 1;
    background: #1a181e;
  }
  .piano .lit {
    background: var(--accent);
    color: #1c1206;
  }
  footer {
    display: flex;
    justify-content: space-between;
    gap: 1rem;
    font-size: 0.75rem;
    color: #cfc8da;
  }
</style>
