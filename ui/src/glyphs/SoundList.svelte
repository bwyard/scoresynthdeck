<script lang="ts">
  import { type Entry, isOff, isSame, type Place, type Shelf } from '../ready';
  import Scroll from '../sparks/Scroll.svelte';
  import SoundButton from './SoundButton.svelte';

  type Props = {
    shelf: Shelf;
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
  const { shelf, entries, place, columns, showsGroup = false, empty, onpick }: Props = $props();

  const synthOf = ({ name, synth }: Entry) => synth !== name && synth;
</script>

{#if entries.length > 0}
  <Scroll {columns} name="Sounds">
    {#each entries as entry (`${entry.place.list} ${String(entry.place.at)}`)}
      <SoundButton
        {entry}
        isChosen={isSame(entry.place, place)}
        label={showsGroup ? `${entry.name}, ${entry.group}` : undefined}
        notes={[
          showsGroup && entry.group,
          showsGroup && synthOf(entry),
          isOff(shelf, entry) && 'switched off',
          entry.problem !== undefined && "can't be used",
        ]}
        onclick={() => {
          onpick(entry.place);
        }}
      />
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
</style>
