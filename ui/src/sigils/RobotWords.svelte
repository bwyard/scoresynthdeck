<script lang="ts">
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import { canTalk } from '../talking.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { isOn, turn } = $derived(session.talking);
  const isThere = $derived(isOn || canTalk(session.parts, session.sounds));
</script>

{#if isThere}
  <div role="group" aria-label="Robot voice">
    <span>Robot voice<small>Each key says</small></span>
    <Button
      size="tight"
      isOn={!isOn}
      aria-pressed={!isOn}
      onclick={() => {
        turn(false);
      }}
    >
      The chosen word
    </Button>
    <Button
      size="tight"
      {isOn}
      aria-pressed={isOn}
      onclick={() => {
        turn(true);
      }}>The next word</Button
    >
  </div>
{/if}

<style>
  /* As wide as the lengths above it. */
  div {
    display: grid;
    grid-template-columns: minmax(0, 1.6fr) repeat(2, minmax(0, 3fr));
    align-items: center;
    gap: 0.4em;
  }
  span {
    white-space: nowrap;
    line-height: 1.2;
  }
  small {
    display: block;
    font-size: 0.8em;
    opacity: 0.8;
  }
</style>
