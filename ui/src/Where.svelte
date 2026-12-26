<script lang="ts">
  import { untrack } from 'svelte';
  import type { Session } from './session.svelte';

  type Props = { session: Session; path: readonly (string | undefined)[]; next: string };
  /** Where somebody is, how they got there, and what comes next. News takes the place of the last. */
  const { session, path, next }: Props = $props();
  const BETWEEN = ' › ';
  const before = untrack(() => session.message);
  const isNews = $derived(session.message !== before);
</script>

<header>
  <h2>
    {#each path.filter(Boolean) as step, at (at)}
      {#if at > 0}<i>{BETWEEN}</i>{/if}<span>{step}</span>
    {/each}
  </h2>
  <p role="status">{isNews ? session.message : next}</p>
</header>

<style>
  header {
    grid-column: 1 / -1;
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 1rem;
    white-space: nowrap;
  }
  h2 {
    flex: none;
    font-size: 0.95rem;
  }
  span,
  i {
    opacity: 0.7;
    font-weight: normal;
  }
  i {
    font-style: normal;
    white-space: pre;
  }
  span:last-child {
    opacity: 1;
    font-weight: bold;
  }
  p {
    margin: 0;
    overflow: hidden;
    font-size: 0.78rem;
    opacity: 0.8;
    text-overflow: ellipsis;
  }
</style>
