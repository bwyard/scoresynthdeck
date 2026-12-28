<script lang="ts">
  import type { Entry } from '../ready';
  import Button from '../sparks/Button.svelte';
  import { comeIntoView } from '../steer';

  type Props = {
    entry: Entry;
    isChosen: boolean;
    /** What it says under the name. */
    notes?: readonly (string | false | undefined)[];
    /** What it is called for somebody who does not see where it is. */
    label?: string | undefined;
    hasStar?: boolean;
    /** The name of a block of sounds, for its first one. The arrows jump to it when they are held. */
    block?: string | undefined;
    onclick: () => void;
  };
  /** One sound to pick. */
  const { entry, isChosen, notes = [], label, hasStar = false, block, onclick }: Props = $props();
  const note = $derived(notes.filter(Boolean).join(' · '));
</script>

<Button
  size="tight"
  isLeft
  isOn={isChosen}
  aria-pressed={isChosen}
  aria-label={label ?? (note || hasStar ? entry.name : undefined)}
  data-block={block}
  {onclick}
  {@attach isChosen && comeIntoView}
  ><span>{entry.name}{hasStar ? ' ★' : ''}</span>{#if note}<small>{note}</small>{/if}</Button
>

<style>
  span {
    display: block;
  }
  small {
    display: block;
    font-size: 0.75rem;
    line-height: 1.2;
    opacity: 0.8;
  }
</style>
