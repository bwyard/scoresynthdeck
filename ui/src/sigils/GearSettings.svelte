<script lang="ts">
  import { AUTOMATIC } from '../gear.svelte';
  import SettingsHead from './SettingsHead.svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import ChoiceBox from '../sparks/ChoiceBox.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { gear } = $derived(session);

  type Kind = {
    name: string;
    devices: typeof gear.speakers;
    chosen: string | null;
    use: (id: string | null) => unknown;
  };
  const kinds: readonly Kind[] = $derived([
    { name: 'Speaker', devices: gear.speakers, chosen: gear.speaker, use: gear.useSpeaker },
    {
      name: 'Microphone',
      devices: gear.microphones,
      chosen: gear.microphone,
      use: gear.useMicrophone,
    },
  ]);
  /** The first is the one the computer uses itself. One that was unplugged stays in the list. */
  const choicesFor = ({ devices, chosen }: Kind) => {
    const isGone = chosen !== null && !devices.some(({ id }) => id === chosen);
    return [
      { id: null, name: AUTOMATIC },
      ...devices,
      ...(isGone ? [{ id: chosen, name: 'Not plugged in' }] : []),
    ];
  };
  const heard = $derived(gear.wasHeard ? 'It hears you' : 'Say something');
</script>

<div class="page">
  <SettingsHead {session} page="gear" next="Automatic follows the computer" />
  <section aria-label="Speaker and microphone">
    {#each kinds as kind (kind.name)}
      {const choices = $derived(choicesFor(kind))}
      <div class="row">
        <span>{kind.name}</span>
        <ChoiceBox
          label={`${kind.name} to use`}
          {choices}
          at={choices.findIndex(({ id }) => id === kind.chosen)}
          onchange={(at) => {
            kind.use(choices[at]?.id ?? null);
          }}
        />
        {#if kind.name === 'Speaker'}
          <Button onclick={session.hearSpeaker}>Play a note</Button>
        {:else}
          <Button isOn={gear.isTrying} aria-pressed={gear.isTrying} onclick={gear.toggleTry}
            >Try it</Button
          >
        {/if}
      </div>
    {/each}
    <div class="row">
      <span>How loud</span>
      <!-- A real meter looks full in some browsers when it is empty. -->
      <div
        class="meter"
        role="meter"
        aria-label="How loud the microphone is"
        aria-valuemin="0"
        aria-valuemax="1"
        aria-valuenow={gear.loudness}
      >
        <i style:width="{gear.loudness * 100}%"></i>
      </div>
      <span>{gear.isTrying ? heard : 'Press Try it'}</span>
    </div>
    <div class="row">
      <span>Keyboards</span>
      <p>
        {session.keyboards.join(', ') || 'None. Plug in a MIDI keyboard and it works by itself'}
      </p>
    </div>
  </section>
  <p>Another speaker stops the song. Use headphones when you record your voice.</p>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    gap: 0.4rem;
    min-height: 0;
  }
  section {
    display: grid;
    align-content: space-evenly;
    gap: 0.3rem;
  }
  .row {
    display: grid;
    /* Not in rem: on the deck the browser of Linux does not make those larger with the rest. */
    grid-template-columns: 6.5em minmax(0, 1fr) 8em;
    align-items: center;
    gap: 0.7rem;
  }
  .row > p {
    grid-column: 2 / -1;
  }
  .row > :global(select) {
    width: 100%;
  }
  .meter {
    height: 1.2rem;
    overflow: hidden;
    background: var(--button);
    border-radius: 6px;
  }
  i {
    display: block;
    height: 100%;
    background: var(--accent);
  }
  p {
    margin: 0;
  }
</style>
