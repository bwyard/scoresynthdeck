<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { onMount } from 'svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import * as deck from './deck';
  import Knob from './Knob.svelte';
  import Piano from './Piano.svelte';
  import Screen from './Screen.svelte';
  import Steps from './Steps.svelte';

  const KEY_COUNT = 25;
  const POINTS = 512;
  const FLASH = 120;

  let sounds = $state.raw<deck.Sound[]>([]);
  let parts = $state.raw<deck.Part[]>([]);
  let song = $state.raw<deck.Song>({ tempo: 100, bars: 2, steps: [], layers: [], canUndo: false });
  let selected = $state(0);
  let lowest = $state(48);
  /** What a step on the piano plays: the last key that was pressed. */
  let pianoNote = $state(60);
  let side = $state<'pads' | 'sounds' | 'songs'>('pads');
  let saved = $state.raw<string[]>([]);
  let recording = $state(false);
  let playing = $state(false);
  let clicking = $state(true);
  let step = $state<number | null>(null);
  /** The deck has real keys, pads and knobs, so its screen leaves those out. */
  let device = $state(false);
  let message = $state('Play something!');
  let keyboards = $state.raw<string[]>([]);
  let wave = $state.raw<number[]>(Array(POINTS).fill(0));
  const lit = new SvelteSet<string>();
  /** The note held by each computer key or finger, so that the right one is let go. */
  const held = new Map<string, { part: number; note: number }>();
  let previewEnd: ReturnType<typeof setTimeout> | undefined;

  const part = $derived(parts[selected]);
  const sound = $derived(part && sounds[part.sound]);
  const title = $derived(selected === 0 ? 'piano' : `pad ${selected}`);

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
    press(by, pad, note);
  };
  const hitKey = (by: string, note: number) => {
    press(by, 0, note);
  };
  /** Changes the sound, and plays it once unless that would end up in the recording. */
  const choose = (next: number) => {
    letGo('preview');
    deck.play({ kind: 'sound', part: selected, sound: next });
    if (recording) return;
    press('preview', selected, selected === 0 ? pianoNote : (part?.note ?? 60));
    clearTimeout(previewEnd);
    previewEnd = setTimeout(() => letGo('preview'), 500);
  };
  const pick = (by: number) => {
    if (part) choose((part.sound + by + sounds.length) % sounds.length);
  };
  const octave = (by: number) => {
    lowest = Math.min(84, Math.max(24, lowest + by * 12));
  };

  const edit = async (change: deck.Change) => {
    song = await deck.edit(change);
  };
  const toggleStep = (at: number) => {
    const note = selected === 0 ? pianoNote : (part?.note ?? 60);
    const filled = (song.steps[selected]?.[at] ?? null) !== null;
    void edit({ kind: 'step', part: selected, step: at, note: filled ? null : note });
  };

  const stopRecording = async () => {
    recording = false;
    const before = song.layers.length;
    song = await deck.record(false);
    message = Math.max(before, song.layers.length) ? 'Undo takes the last layer away' : 'No notes, so nothing was added';
  };
  const toggleRecord = async () => {
    if (recording) return stopRecording();
    recording = true;
    await deck.record(true);
    if (!playing) await deck.run(true);
    playing = true;
    message = 'What you play goes round in the loop';
  };
  const stop = async () => {
    if (recording) await stopRecording();
    await deck.stop();
    playing = false;
    step = null;
  };
  const togglePlay = async () => {
    if (playing) return stop();
    playing = true;
    await deck.run(false);
  };
  const toggleClick = () => {
    clicking = !clicking;
    deck.click(clicking);
  };
  const undo = async () => {
    song = await deck.undo();
    message = 'Undone';
  };
  const clear = async () => {
    await edit({ kind: 'clear' });
    message = 'Empty. Undo brings the song back';
  };
  const save = async () => {
    message = await deck.save().then(
      (name) => `Saved in Music, Synth Deck: ${name}.wav`,
      (problem) => `Not saved: ${problem}`,
    );
    saved = await deck.songs();
  };
  const show = async (next: 'sounds' | 'songs') => {
    side = side === next ? 'pads' : next;
    if (side === 'songs') saved = await deck.songs();
  };
  const take = (all: deck.Everything) => {
    sounds = all.sounds;
    parts = all.parts;
    song = all.song;
    device = all.device;
  };
  const open = async (name: string) => {
    await stop();
    await deck.open(name).then(
      (all) => {
        take(all);
        side = 'pads';
        message = `Opened the song of ${deck.savedAt(name)}`;
      },
      (problem) => {
        message = `Not opened: ${problem}`;
      },
    );
  };

  const shortcuts: Readonly<Record<string, () => void>> = {
    Space: () => void togglePlay(),
    KeyR: () => void toggleRecord(),
    KeyZ: () => octave(-1),
    KeyX: () => octave(1),
    ArrowLeft: () => pick(-1),
    ArrowRight: () => pick(1),
    Escape: () => (side = 'pads'),
  };
  const VOLUME_KNOB = 4;
  const TURN = 0.03;
  const turn = (knob: number, by: number) => {
    if (!part) return;
    const value = (knob === VOLUME_KNOB ? part.volume : (part.knobs[knob] ?? 0)) + by * TURN;
    const inRange = Math.min(1, Math.max(0, value));
    deck.play(
      knob === VOLUME_KNOB
        ? { kind: 'volume', part: selected, value: inRange }
        : { kind: 'knob', part: selected, knob, value: inRange },
    );
  };
  const buttons: Readonly<Record<string, () => void>> = {
    play: () => void togglePlay(),
    record: () => void toggleRecord(),
    click: () => toggleClick(),
    undo: () => void undo(),
    sounds: () => void show('sounds'),
  };
  const touched = (control: deck.Control) => {
    if (control.kind === 'turn') turn(control.knob, control.by);
    if (control.kind === 'lowest') lowest = control.note;
    if (control.kind === 'press') buttons[control.button]?.();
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

  const light = (event: deck.DeckEvent) => {
    if (event.kind === 'noteOn') {
      lit.add(`live:${event.part}:${event.note}`);
      selected = event.part;
      if (event.part === 0) pianoNote = event.note;
    }
    if (event.kind === 'noteOff') lit.delete(`live:${event.part}:${event.note}`);
  };
  const flash = (key: string) => {
    lit.add(key);
    setTimeout(() => lit.delete(key), FLASH);
  };
  const isLit = (to: number, note: number) => lit.has(`live:${to}:${note}`) || lit.has(`loop:${to}:${note}`);

  onMount(() => {
    const following = [
      listen<deck.DeckEvent>('live', ({ payload }) => {
        light(payload);
        parts = deck.changed(parts, sounds, payload);
      }),
      listen<deck.Control>('control', ({ payload }) => touched(payload)),
      listen<[number, number]>('loop', ({ payload: [to, note] }) => flash(`loop:${to}:${note}`)),
      listen<number>('step', ({ payload }) => {
        if (playing) step = payload;
      }),
      listen<deck.Song>('song', ({ payload }) => {
        song = payload;
      }),
      listen<number[]>('drawing', ({ payload }) => {
        wave = [...wave, ...payload].slice(-POINTS);
      }),
    ];
    void deck.everything().then((all) => {
      take(all);
      if (all.problem) message = `No sound: ${all.problem}`;
    });
    const look = () =>
      void deck.keyboards().then((now) => {
        keyboards = now;
      });
    look();
    const timer = setInterval(look, 2000);
    return () => {
      clearInterval(timer);
      following.forEach((started) => void started.then((end) => end()));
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

<main class={{ device }}>
  <section class="top">
    <div class="left">
      {#if device && side !== 'pads'}
        {@render picker()}
      {:else}
      <Screen
        title={title.toUpperCase()}
        sound={sound?.name ?? '...'}
        {song}
        {step}
        {recording}
        {message}
        {wave}
        onmute={(layer, muted) => edit({ kind: 'mute', layer, muted })}
      />
      {/if}
      <div class="controls">
        <div class="sound">
          <button class={{ on: side === 'sounds' }} aria-expanded={side === 'sounds'} onclick={() => show('sounds')}>
            {side === 'sounds' ? 'Done' : 'Sounds'}
          </button>
          <button aria-label="Previous sound" onclick={() => pick(-1)}>◀</button>
          <button aria-label="Next sound" onclick={() => pick(1)}>▶</button>
        </div>
        {#each sound?.labels ?? [] as label, knob (knob)}
          <Knob
            {label}
            value={part?.knobs[knob] ?? 0}
            onchange={(value) => deck.play({ kind: 'knob', part: selected, knob, value })}
          />
        {/each}
        <Knob
          label="Volume"
          value={part?.volume ?? 0}
          onchange={(value) => deck.play({ kind: 'volume', part: selected, value })}
        />
      </div>
    </div>
    {#if !device}
      {@render picker()}
    {/if}
  </section>

  {#snippet picker()}
    {#if side === 'sounds'}
      <div class="list">
        <h2>Pick a sound for {selected === 0 ? 'the piano' : title}</h2>
        {#each sounds as { name }, at (name)}
          <button class={{ on: part?.sound === at }} aria-pressed={part?.sound === at} onclick={() => choose(at)}>
            {name}
          </button>
        {/each}
      </div>
    {:else if side === 'songs'}
      <div class="songs">
        <h2>Open a song</h2>
        {#each saved as name (name)}
          <button onclick={() => open(name)}>{deck.savedAt(name)}</button>
        {:else}
          <p>No saved songs yet.</p>
        {/each}
      </div>
    {:else}
      <div class="pads">
        {#each parts.slice(1) as pad, at (at)}
          <button
            class={['pad', { lit: isLit(at + 1, pad.note), chosen: selected === at + 1 }]}
            onpointerdown={(event) => hitPad(`p${event.pointerId}`, at + 1)}
          >
            <small>{at + 1}</small>{sounds[pad.sound]?.name}
          </button>
        {/each}
      </div>
    {/if}
  {/snippet}

  <Steps
    {title}
    steps={song.steps[selected] ?? []}
    now={step === null || step < 0 ? null : step % deck.STEPS}
    named={selected === 0}
    ontoggle={toggleStep}
  />

  <section class="transport">
    <button class={{ on: playing }} onclick={togglePlay}>{playing ? 'Stop' : 'Play'} <kbd>Space</kbd></button>
    <button class={{ rec: recording }} onclick={toggleRecord}>{recording ? 'Finish' : 'Record'} <kbd>R</kbd></button>
    <button class={{ on: clicking }} aria-pressed={clicking} onclick={toggleClick}>Click</button>
    <label>
      Speed {song.tempo}
      <input
        type="range"
        min="60"
        max="180"
        value={song.tempo}
        onkeydown={(event) => event.stopPropagation()}
        oninput={(event) => edit({ kind: 'tempo', tempo: event.currentTarget.valueAsNumber })}
      />
    </label>
    <label>
      Loop
      <select value={song.bars} onchange={(event) => edit({ kind: 'bars', bars: Number(event.currentTarget.value) })}>
        {#each deck.LOOPS as bars (bars)}
          <option value={bars}>{bars} {bars === 1 ? 'bar' : 'bars'}</option>
        {/each}
      </select>
    </label>
    <button disabled={!song.canUndo} onclick={undo}>Undo</button>
    <button onclick={clear}>New</button>
    <button onclick={save}>Save</button>
    <button class={{ on: side === 'songs' }} aria-expanded={side === 'songs'} onclick={() => show('songs')}>Songs</button>
  </section>

  {#if !device}
  <Piano
    {lowest}
    count={KEY_COUNT}
    isLit={(note) => isLit(0, note)}
    onpress={hitKey}
    onslide={(by, note) => {
      if (held.get(by)?.part === 0) hitKey(by, note);
    }}
    onoctave={octave}
  />

  <footer>
    <span>To change a pad or the piano, play it first. Then pick a sound, or tap steps to make a beat.</span>
    <span>{keyboards.length ? `Plugged in: ${keyboards.join(', ')}` : 'No MIDI keyboard plugged in'}</span>
  </footer>
  {/if}
</main>

<style>
  :global(body) {
    margin: 0;
    background: #17151b;
    color: #f1edf7;
    font: 15px/1.3 system-ui, sans-serif;
    user-select: none;
  }
  :global(button) {
    font: inherit;
    color: inherit;
    background: #46414f;
    border: 0;
    border-bottom: 3px solid #1d1a22;
    border-radius: 9px;
    padding: 0.5rem;
    cursor: pointer;
  }
  :global(button:disabled) {
    opacity: 0.45;
    cursor: default;
  }
  :global(button:focus-visible) {
    outline: 3px solid #fff;
    outline-offset: 2px;
  }
  :global(kbd) {
    padding: 0 0.3rem;
    font: 0.7rem system-ui, sans-serif;
    border: 1px solid currentColor;
    border-radius: 4px;
  }
  main {
    --accent: #ff9d5c;
    box-sizing: border-box;
    max-width: 1060px;
    margin: 0.5rem auto;
    padding: 1rem 1.2rem;
    display: grid;
    gap: 0.75rem;
    background: linear-gradient(#37333f, #2b2832);
    border: 2px solid #47424f;
    border-radius: 22px;
  }
  /* The 5 inch screen: 1280 x 720 shown as 800 x 450, so that fingers can hit things. */
  main.device {
    zoom: 1.6;
    width: 800px;
    height: 450px;
    max-width: none;
    margin: 0;
    padding: 0.6rem 0.8rem;
    gap: 0.6rem;
    grid-template-rows: minmax(0, 1fr) auto auto;
    border: 0;
    border-radius: 0;
  }
  .device .top {
    grid-template-columns: minmax(0, 1fr);
    height: auto;
    min-height: 0;
  }
  .device .list {
    grid-template-columns: repeat(6, 1fr);
    grid-template-rows: auto repeat(4, 1fr);
  }
  .device .transport button {
    padding: 0.5rem 0.2rem;
  }
  .device :global(kbd) {
    display: none;
  }
  .top {
    display: grid;
    grid-template-columns: 1.5fr 1fr;
    gap: 1.2rem;
    height: 330px;
  }
  .left {
    display: grid;
    grid-template-rows: minmax(0, 1fr) auto;
    gap: 0.7rem;
    min-width: 0;
    min-height: 0;
  }
  .controls {
    display: flex;
    justify-content: space-between;
    min-height: 82px;
  }
  .sound {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.35rem;
    width: 110px;
  }
  .sound :first-child {
    grid-column: 1 / -1;
  }
  button.on {
    background: var(--accent);
    color: #1c1206;
  }
  button.rec {
    background: #b52f2f;
  }
  h2 {
    grid-column: 1 / -1;
    margin: 0;
    font-size: 1rem;
  }
  .list {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    grid-template-rows: auto repeat(8, 1fr);
    gap: 0.35rem;
  }
  .list button {
    padding: 0.1rem;
    font-size: 0.82rem;
  }
  .songs {
    display: grid;
    align-content: start;
    gap: 0.4rem;
    overflow-y: auto;
  }
  .pads {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    grid-template-rows: repeat(4, 1fr);
    gap: 0.5rem;
  }
  .pad {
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
  .transport {
    display: flex;
    gap: 0.5rem;
    align-items: stretch;
  }
  .transport button {
    flex: 1 1 auto;
  }
  label {
    display: grid;
    font-size: 0.75rem;
    align-content: center;
  }
  input {
    width: 110px;
    margin: 0;
    accent-color: var(--accent);
  }
  select {
    appearance: none;
    padding: 0.1rem 0.4rem;
    font: inherit;
    color: inherit;
    background: #46414f;
    border: 1px solid #6a6375;
    border-radius: 5px;
  }
  footer {
    display: flex;
    justify-content: space-between;
    gap: 1rem;
    font-size: 0.75rem;
    color: #cfc8da;
  }
</style>
