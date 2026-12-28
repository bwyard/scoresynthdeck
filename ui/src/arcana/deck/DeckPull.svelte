<script lang="ts">
  import { whereText } from '../../arranging';
  import Turner from '../../glyphs/Turner.svelte';
  import Where from '../../glyphs/Where.svelte';
  import { RECORDED } from '../../pulling.svelte';
  import type { Session } from '../../session.svelte';
  import Lengths from '../../sigils/Lengths.svelte';
  import Button from '../../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { pulling, layering, tape } = $derived(session);
</script>

<div class="page">
  <Where
    news={session.news}
    path={['Build', whereText(tape.song), 'Pull into time']}
    next="For notes that were played early or late"
  >
    <Button onclick={() => session.show('layers')}>Layers</Button>
  </Where>
  <div class="line" role="group" aria-label="To the nearest">
    <span>To the nearest</span>
    <Lengths
      grid={pulling.grid}
      onlength={pulling.chooseLength}
      ontriplet={pulling.toggleTriplet}
    />
  </div>
  <div class="line" role="group" aria-label="While you record">
    <span>While you record</span>
    {#each RECORDED as { how, name } (how)}
      <Button
        size="tight"
        isOn={pulling.recorded === how}
        aria-pressed={pulling.recorded === how}
        onclick={() => {
          pulling.setRecorded(how);
        }}>{name}</Button
      >
    {/each}
  </div>
  <section aria-label="What is recorded already">
    <Turner
      name=""
      label="Layer"
      text={layering.row?.name}
      less="Layer before"
      more="Next layer"
      onturn={pulling.nextLayer}
    />
    {#if pulling.stays}
      <p>{pulling.stays}</p>
    {:else}
      <Turner
        name="How far"
        text={pulling.strengthText}
        less="Less far"
        more="Further"
        onturn={pulling.turnStrength}
      />
      <Button onclick={pulling.pull}>Pull this layer</Button>
    {/if}
  </section>
  <small>
    Only the start of a note moves, and it stays as long as it was. Two equal notes on one step
    become one. The microphone and the theremin are never pulled.
  </small>
</div>

<style>
  .page {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    align-content: space-between;
    gap: 0.4em;
    min-height: 0;
    overflow-y: auto;
  }
  .line {
    display: grid;
    grid-template-columns: minmax(0, 1.6fr) repeat(5, minmax(0, 1fr));
    align-items: center;
    gap: 0.4em;
  }
  section {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    align-items: center;
    align-content: start;
    gap: 0.4em 0.8em;
    /* So that the page stays still when a layer has nothing to pull. */
    min-height: 7em;
  }
  section > :global(button) {
    grid-column: 1 / -1;
  }
  span {
    white-space: nowrap;
  }
  p {
    margin: 0;
    line-height: 1.35;
  }
  small {
    font-size: 0.8em;
    line-height: 1.25;
  }
</style>
