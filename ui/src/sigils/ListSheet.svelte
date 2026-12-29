<script lang="ts">
  import MoreBox from '../glyphs/MoreBox.svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  /** Everything that the arrows beside a name go through, all at once. */
  const { session }: Props = $props();
  const { more } = $derived(session);
</script>

{#if more.list}
  {const { name, names, at, pick } = $derived(more.list)}
  <MoreBox {name} columns={2} onclose={more.close}>
    {#each names as one, index (index)}
      <Button
        isLeft
        isOn={index === at}
        aria-pressed={index === at}
        data-chosen={index === at ? '' : undefined}
        onclick={() => {
          pick(index);
          more.close();
        }}>{one}</Button
      >
    {/each}
  </MoreBox>
{/if}
