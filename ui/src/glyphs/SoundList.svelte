<script lang="ts">
  import { type Entry, isSame, type Place } from '../ready';
  import { comeIntoView } from '../steer';

  import Button from '../sparks/Button.svelte';
  import Scroll from '../sparks/Scroll.svelte';

  type Props = {
    entries: readonly Entry[];
    /** The sound that is chosen now. */
    place: Place | undefined;
    columns: number;
    /** For a list with sounds from more than one group. */
    showsGroup?: boolean;
    /** What to say when there is nothing. */
    empty: string;
    onpick: (place: Place) => void;
  };
  const { entries, place, columns, showsGroup = false, empty, onpick }: Props = $props();
</script>

{#if entries.length > 0}
  <Scroll {columns} name="Sounds">
    {#each entries as { name, group, problem, place: here } (`${here.list} ${String(here.at)}`)}
      {const isChosen = $derived(isSame(here, place))}
      <Button
        size="tight"
        isLeft
        isOn={isChosen}
        aria-pressed={isChosen}
        aria-label={showsGroup ? `${name}, ${group}` : undefined}
        onclick={() => {
          onpick(here);
        }}
        {@attach isChosen && comeIntoView}
        >{name}{#if showsGroup}<small>{group}</small>{/if}{#if problem !== undefined}<small
            >can't be used</small
          >{/if}</Button
      >
    {/each}
  </Scroll>
{:else}
  <p>{empty}</p>
{/if}

<style>
  p {
    align-self: center;
    margin: 0;
    padding: 0 1.5rem;
    text-align: center;
  }
  small {
    display: block;
    font-size: 0.8rem;
    opacity: 0.8;
  }
</style>
