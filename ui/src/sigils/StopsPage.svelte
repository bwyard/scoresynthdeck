<script lang="ts">
  import Where from '../glyphs/Where.svelte';
  import { colourOf, partName, PIANO } from '../parts';
  import { capital } from '../paths';
  import { isStopped } from '../samples';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const pads = $derived(session.beatParts.filter((part) => part !== PIANO));
  const who = $derived(partName(session.selected));
  const isPad = $derived(session.selected !== PIANO);
</script>

<div class="page">
  <Where
    news={session.news}
    path={[capital(who), session.nameFor(session.selected), 'Pads it stops']}
    next="Such as an open hi-hat, which ends at a closed one"
  >
    <Button onclick={() => session.show('sampler')}>◀ Sampler</Button>
  </Where>
  <p>
    {isPad ? `When ${who} is hit, these end:` : 'Hit a pad first. Then choose which pads it stops.'}
  </p>
  <div class="pads" role="group" aria-label="Pads it stops">
    {#each pads as pad (pad)}
      {const isOn = $derived(isPad && isStopped(session.parts[session.selected], pad))}
      <Button
        size="tight"
        disabled={!isPad}
        {isOn}
        aria-pressed={isOn}
        onclick={() => session.sampling.toggleStop(pad)}
        ><span
          ><b style:border-color={colourOf(pad)}>{pad}</b>
          {pad === session.selected ? 'Itself' : session.padName(pad)}</span
        ></Button
      >
    {/each}
  </div>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
    gap: 0.4em;
    min-height: 0;
  }
  .pads {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    grid-auto-rows: 1fr;
    gap: var(--gap);
  }
  b {
    border-bottom: 3px solid;
  }
  span {
    display: block;
    line-height: 1.25;
  }
  p {
    margin: 0;
  }
</style>
