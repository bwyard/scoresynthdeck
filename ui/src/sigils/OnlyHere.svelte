<script lang="ts">
  import { aboutWhere } from '../arranging';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  /** Says whether a change is for every place of the part or only for this one, and chooses it. */
  const { session }: Props = $props();
  const { arranging, tape } = $derived(session);
  const isHere = $derived(arranging.isOnlyHere);
</script>

<div role="group" aria-label="What a change is for">
  <span>A change is</span>
  <Button isOn={!isHere} aria-pressed={!isHere} onclick={arranging.everywhere}>Everywhere</Button>
  <Button
    isOn={isHere}
    aria-pressed={isHere}
    disabled={!isHere && !arranging.canDiffer}
    onclick={arranging.onlyHere}>Only here</Button
  >
  <p>
    {isHere || arranging.canDiffer
      ? aboutWhere(tape.song, arranging.at)
      : 'All other places are different already, so this one stays the usual one'}
  </p>
  {#if isHere}<Button onclick={arranging.asElsewhere}>As elsewhere again</Button>{/if}
</div>

<style>
  div {
    display: flex;
    align-items: center;
    gap: 0.5em;
    min-width: 0;
  }
  span {
    white-space: nowrap;
    opacity: 0.7;
  }
  p {
    flex: 1;
    margin: 0;
    font-size: 0.85em;
    opacity: 0.85;
  }
</style>
