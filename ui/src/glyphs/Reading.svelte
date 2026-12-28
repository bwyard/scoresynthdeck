<script lang="ts">
  import type { Snippet } from 'svelte';
  import Button from '../sparks/Button.svelte';
  import Scroll from '../sparks/Scroll.svelte';

  type Page = {
    readonly title: string;
    /** Stands above the first page of each group. */
    readonly group?: string;
  };
  type Props = {
    label: string;
    pages: readonly Page[];
    /** The page that is chosen. */
    text: Snippet<[at: number]>;
  };
  /** A list of pages, with the chosen one beside it. */
  const { label, pages, text }: Props = $props();
  let chosen = $state(0);
</script>

<section>
  <nav aria-label={label}>
    <Scroll>
      {#each pages as { title, group }, at (at)}
        {#if group && group !== pages[at - 1]?.group}<h2>{group}</h2>{/if}
        <Button
          isLeft
          isOn={at === chosen}
          aria-current={at === chosen ? 'page' : undefined}
          onclick={() => {
            chosen = at;
          }}>{title}</Button
        >
      {/each}
    </Scroll>
  </nav>
  <!-- The arrows move a text that is longer than its place. Another page begins at its top. -->
  {#key chosen}
    <article data-reads>{@render text(chosen)}</article>
  {/key}
</section>

<style>
  section {
    display: grid;
    grid-template-columns: 12em minmax(0, 1fr);
    gap: 0.9em;
    min-height: 0;
  }
  nav {
    display: grid;
    min-height: 0;
  }
  h2 {
    margin-top: 0.4em;
    font-size: 1em;
    color: var(--accent);
  }
  nav :global(button) {
    overflow-wrap: anywhere;
  }
  article {
    min-height: 0;
    overflow-y: auto;
  }
</style>
