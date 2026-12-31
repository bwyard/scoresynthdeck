<script lang="ts">
  import Button from '../sparks/Button.svelte';
  import Scroll from '../sparks/Scroll.svelte';
  import NotReady from './NotReady.svelte';

  type Page = {
    readonly name: string;
    readonly note: string;
    readonly open: () => unknown;
    readonly isOff?: boolean;
  };
  type Props = { label: string; pages: readonly Page[]; later?: readonly string[] };
  const { label, pages, later = [] }: Props = $props();
</script>

<section aria-label={label}>
  <Scroll columns={2}>
    {#each pages as { name, note, open, isOff } (name)}
      <Button isLeft {note} disabled={isOff} onclick={open}>{name}</Button>
    {/each}
    {#each later as name (name)}
      <NotReady {name} />
    {/each}
  </Scroll>
</section>

<style>
  section {
    display: grid;
    min-height: 0;
  }
  section :global(:is(button, p)) {
    padding-inline: 0.9rem;
    font-size: 1.15rem;
  }
  section :global(p) {
    min-height: 48px;
  }
  section :global(button small) {
    overflow: hidden;
    font-size: 1rem;
    line-height: 1.4;
    text-overflow: ellipsis;
  }
</style>
