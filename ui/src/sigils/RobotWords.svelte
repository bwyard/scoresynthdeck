<script lang="ts">
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { isOn, turn } = $derived(session.talking);
</script>

<div role="group" aria-label="Robot voice">
  <span>Robot voice<small>What a key or pad says</small></span>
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
