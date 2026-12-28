<script lang="ts">
  import { BENDS, handleName } from '../midi.svelte';
  import SettingsHead from './SettingsHead.svelte';
  import ShareBeat from './ShareBeat.svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import ChoiceBox from '../sparks/ChoiceBox.svelte';
  import Scroll from '../sparks/Scroll.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { midi } = $derived(session);

  /** The pedal with number 64 does this without learning it. */
  const HOLD = 'hold';
  const next = $derived.by(() => {
    const { learning } = midi;
    if (!learning) return 'Press Learn, then move a knob or press a pedal';
    const what = learning.isPress ? 'press a button, a key or a pedal' : 'move a knob or a slider';
    return `Now ${what} for ${learning.name}`;
  });
</script>

<div class="page">
  <SettingsHead {session} page="midi" {next} />
  <section aria-label="Jobs">
    <Scroll>
      <ShareBeat {session} />
      <div class="job" role="group" aria-label="Pitch bend">
        <b>Pitch bend</b>
        <ChoiceBox
          label="How far the pitch goes"
          choices={BENDS}
          at={midi.bend}
          onchange={midi.setBend}
        />
      </div>
      {#each midi.jobs as { id, name, isPress, doneBy } (id)}
        {const isLearning = $derived(midi.learning?.id === id)}
        <div class="job" role="group" aria-label={name}>
          <b>{name}</b>
          <div class="handles">
            {#each doneBy as { handle, isReversed, isPlugged } (handleName(handle))}
              {const by = $derived(handleName(handle))}
              <div class="handle">
                <span>{by}{isPlugged ? '' : ' (not plugged in)'}</span>
                {#if isPress && handle.kind === 'control'}
                  <Button
                    size="tight"
                    isOn={isReversed}
                    aria-pressed={isReversed}
                    aria-label={`Other way round: ${by}`}
                    onclick={() => {
                      midi.turnRound(handle);
                    }}>Other way round</Button
                  >
                {/if}
                <Button
                  size="tight"
                  aria-label={`Remove: ${by}`}
                  onclick={() => {
                    void midi.forget(handle);
                  }}>Remove</Button
                >
              </div>
            {:else}
              <span>{id === HOLD ? 'The sustain pedal of any keyboard' : 'Nothing yet'}</span>
            {/each}
          </div>
          <Button
            size="tight"
            isOn={isLearning}
            aria-pressed={isLearning}
            aria-label={`Learn: ${name}`}
            onclick={() => {
              midi.toggleLearning(id);
            }}>{isLearning ? 'Waiting' : 'Learn'}</Button
          >
        </div>
      {/each}
    </Scroll>
  </section>
  <footer role="group" aria-label="Bottom bar">
    <p>
      A knob starts to work when it passes where the slider is now. A key with a job plays no sound.
    </p>
    <Button size="tight" disabled={midi.count === 0} onclick={midi.forgetAll}>Remove all</Button>
  </footer>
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
    min-height: 0;
  }
  .job {
    display: grid;
    /* Not in rem: on the deck the browser of Linux does not make those larger with the rest. */
    grid-template-columns: 8em minmax(0, 1fr) 5.5em;
    align-items: center;
    gap: 0.6em;
    padding-bottom: 0.25em;
    border-bottom: 1px solid var(--button);
  }
  .handles {
    display: grid;
    gap: 0.25em;
    min-width: 0;
  }
  .handle {
    display: flex;
    align-items: center;
    gap: 0.4em;
  }
  span {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  footer {
    display: flex;
    align-items: center;
    gap: 0.8em;
  }
  p {
    flex: 1;
    margin: 0;
    line-height: 1.25;
  }
</style>
