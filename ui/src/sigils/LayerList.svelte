<script lang="ts">
  import { aboutRow, volumeText } from '../layering.svelte';
  import type { Layering } from '../layering.svelte';
  import Button from '../sparks/Button.svelte';
  import Scroll from '../sparks/Scroll.svelte';
  import { comeIntoView } from '../steer';

  type Props = { layering: Layering };
  const { layering }: Props = $props();
</script>

<Scroll name="All layers">
  {#each layering.rows as row, at (at)}
    {const { name, muted, volume, isMove } = $derived(row)}
    {const about = $derived(aboutRow(row))}
    {const isChosen = $derived(at === layering.at)}
    <div role="group" aria-label={name} {@attach isChosen && comeIntoView}>
      <Button
        isLeft
        isOn={isChosen}
        aria-pressed={isChosen}
        onclick={() => {
          layering.pick(at);
        }}
        ><span class={{ muted }}>{name}</span>
        {#if about}<small>{about}</small>{/if}
        {#if !isMove}<b>{volumeText(volume)}</b>{/if}</Button
      >
      <Button
        aria-label="{name} is {muted ? 'off' : 'on'}"
        aria-pressed={!muted}
        onclick={() => layering.toggle(at)}>{muted ? 'Off' : 'On'}</Button
      >
    </div>
  {/each}
</Scroll>

<style>
  div {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 3.6em;
    gap: 0.3em;
  }
  div > :global(button:first-child) {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.6em;
  }
  .muted {
    text-decoration: line-through;
  }
</style>
