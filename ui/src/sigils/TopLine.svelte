<script lang="ts">
  import { type Snippet, untrack } from 'svelte';
  import { newsText } from '../news';
  import type { Session } from '../session.svelte';
  import BackToGrid from './BackToGrid.svelte';
  import LoopButton from './LoopButton.svelte';
  import MoreButton from './MoreButton.svelte';

  type Props = {
    session: Session;
    hint?: string | undefined;
    about?: string | undefined;
    where?: string | undefined;
    children: Snippet;
  };
  const { session, hint, about, where, children }: Props = $props();
  const before = untrack(() => session.news.said);
  const showsWhere = $derived(
    about !== undefined || hint === undefined || session.arranging.isOnlyHere,
  );
</script>

<header role="group" aria-label="Where you are" class={{ full: session.grid.isFrom }}>
  <BackToGrid {session} />
  <LoopButton looping={session.looping} />
  {@render children()}
  <div>
    {#if where && showsWhere}<small>in <span>{where}</span></small>{/if}
    <p role="status">{newsText(session.news, { before, next: about ?? hint ?? '' })}</p>
  </div>
  <MoreButton more={session.more} />
</header>

<style>
  header {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    min-height: var(--touch);
  }
  header > :global(button) {
    flex: none;
    min-width: 44px;
    min-height: var(--touch);
  }
  header > :global(button:last-child) {
    width: 5em;
  }
  .full > :global(button:nth-child(-n + 2)),
  .full > :global(button:nth-child(4)) {
    flex-shrink: 1;
    min-width: min-content;
    white-space: normal;
  }
  .full > div {
    flex: 1 0 8.5rem;
  }
  div {
    flex: 1;
    min-width: 0;
    max-height: 3.5rem;
    overflow: hidden;
    line-height: 1.15;
  }
  small {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  small:has(+ p:empty) {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    white-space: normal;
  }
  p,
  small {
    margin: 0;
    font-size: 1rem;
  }
</style>
