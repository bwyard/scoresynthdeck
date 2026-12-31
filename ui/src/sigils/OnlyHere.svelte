<script lang="ts">
  import { aboutWhere } from '../arranging';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  /** Says whether a change is for every place of the part or only for this one, and chooses it. */
  const { session }: Props = $props();
  const { arranging, tape } = $derived(session);
  const isHere = $derived(arranging.isOnlyHere);
  const canChoose = $derived(session.shows('Only here'));
  const text = $derived.by(() => {
    const where = aboutWhere(tape.song, arranging.at);
    if (!canChoose) return isHere ? `${where}. To change the others, touch one of them` : where;
    return isHere || arranging.canDiffer
      ? where
      : 'All other places are different already, so this one stays the usual one';
  });
</script>

<div role="group" aria-label="What a change is for">
  <span>A change is</span>
  {#if canChoose}
    <Button isOn={!isHere} aria-pressed={!isHere} onclick={arranging.everywhere}>Everywhere</Button>
    <Button
      isOn={isHere}
      aria-pressed={isHere}
      disabled={!isHere && !arranging.canDiffer}
      onclick={arranging.onlyHere}>Only here</Button
    >
  {/if}
  <p>{text}</p>
  {#if canChoose && isHere}<Button onclick={arranging.asElsewhere}>As elsewhere again</Button>{/if}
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
