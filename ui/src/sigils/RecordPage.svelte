<script lang="ts">
  import NameBox, { NAME_IT } from '../glyphs/NameBox.svelte';
  import Waveform from '../glyphs/Waveform.svelte';
  import Where from '../glyphs/Where.svelte';
  import { partName } from '../parts';
  import { capital } from '../paths';
  import { secondsText } from '../samples';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  /** Records from the microphone, and gives it to the keys or the pad that is chosen. */
  const { session }: Props = $props();
  const { capture, sampling, viewing } = $derived(session);
  const { cut, sample } = $derived(sampling);
  const who = $derived(partName(capture.part));
  /** The recording that was just made, while its pad is the chosen one. */
  const made = $derived(cut !== undefined && cut.id === capture.last ? sample : undefined);
  const [start = 0, end = 1] = $derived(session.parts[session.selected]?.knobs ?? []);
  let isNaming = $state(false);

  $effect(() => {
    if (made) void viewing.show(made.id, made.seconds);
  });

  const heard = $derived.by(() => {
    if (capture.isTooLoud) return 'Too loud. Go further away';
    return capture.wasHeard ? 'It hears you' : 'It listens. Make your sound';
  });
  const next = $derived.by(() => {
    if (capture.isOpen) return 'Go to another page, and it ends too';
    if (capture.isBusy) return 'One moment, it is being kept';
    if (capture.isUnkept) return 'It is still here. Make room, and try again';
    return made ? 'Hit another pad to record one for it' : 'For another pad, hit that one first';
  });
</script>

<div class="page">
  <Where
    news={session.news}
    path={[capital(who), 'Record a sample']}
    next={isNaming ? NAME_IT : next}
  >
    <Button onclick={() => session.show('sampler')}>◀ Sampler</Button>
  </Where>
  {#if isNaming && made}
    <NameBox
      label="Name of this sample"
      name={made.name}
      done="Take this name"
      ondone={(name) => {
        isNaming = false;
        void sampling.rename(name);
      }}
      onback={() => {
        isNaming = false;
      }}
    />
  {:else}
    <section aria-label="The sample">
      {#if made}
        <Waveform
          label="How {made.name} looks"
          outline={viewing.outline}
          marks={[
            { at: viewing.shownAt(start), name: 'Start' },
            { at: viewing.shownAt(end), name: 'End' },
          ]}
          range={[viewing.shownAt(start), viewing.shownAt(end)]}
        />
      {:else}
        <Waveform label="What the microphone hears" outline={capture.outline} />
      {/if}
      <p>
        {#if made}
          <b>{secondsText((end - start) * made.seconds)}</b><small>{made.name}</small>
        {:else if capture.isOpen}
          <b>{secondsText(capture.seconds)}</b><small aria-live="polite">{heard}</small>
        {:else}
          <small>Up to 5 minutes. It is cut to where your sound begins and ends</small>
        {/if}
      </p>
    </section>
    <footer role="group" aria-label="Bottom bar">
      {#if capture.isOpen}
        <Button isRecording onclick={capture.finish}>End recording</Button>
      {:else if capture.isUnkept}
        <Button onclick={capture.finish}>Try to keep it again</Button>
      {:else}
        <Button disabled={capture.isBusy} onclick={capture.start}
          >{made ? 'Record again' : `Start recording for ${who}`}</Button
        >
      {/if}
      {#if made}
        <Button
          onclick={() => {
            session.hearPart(session.selected);
          }}>Hear it</Button
        >
        <Button
          onclick={() => {
            isNaming = true;
          }}>Give it a name</Button
        >
        <Button onclick={() => session.show('sample')}>Change it</Button>
      {/if}
    </footer>
  {/if}
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--gap);
    min-height: 0;
  }
  section {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 9em;
    gap: 0.6em;
    min-height: 0;
  }
  p {
    display: grid;
    align-content: center;
    gap: 0.3em;
    margin: 0;
    text-align: center;
  }
  b {
    font-size: var(--time);
  }
  small {
    font-size: 0.9em;
    overflow-wrap: anywhere;
  }
  footer {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: minmax(0, 1fr);
    gap: 0.4em;
    height: var(--big);
  }
</style>
