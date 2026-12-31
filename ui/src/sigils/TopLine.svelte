<script lang="ts">
  import { type Snippet, untrack } from 'svelte';
  import { newsText } from '../news';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import BackToGrid from './BackToGrid.svelte';
  import LoopButton from './LoopButton.svelte';

  type Props = {
    session: Session;
    /** The one thing to know here, for who did not do it yet. */
    hint?: string | undefined;
    /** Something that is so just now. It goes before the hint. */
    about?: string | undefined;
    /** Which part it is about. The hint takes its place, unless a change is only for here. */
    where?: string | undefined;
    /** What the page is about. */
    children: Snippet;
  };
  /** The same on Build, Steps of this sound and Notes: how long the loop is, what the page is about, and More. */
  const { session, hint, about, where, children }: Props = $props();
  const before = untrack(() => session.news.said);
</script>

<header role="group" aria-label="Where you are" class={{ full: session.grid.isFrom }}>
  <BackToGrid {session} />
  <LoopButton looping={session.looping} />
  {@render children()}
  <div>
    {#if where && (about !== undefined || hint === undefined || session.arranging.isOnlyHere)}<small
        >in <span>{where}</span></small
      >{/if}
    <p role="status">{newsText(session.news, { before, next: about ?? hint ?? '' })}</p>
  </div>
  <Button
    aria-expanded={session.more.box === 'more'}
    onclick={() => {
      session.more.open();
    }}>More</Button
  >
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
  /* With one more button, a word goes below another one before the name or the words beside it are cut. */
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
  /* With nothing else to say, a long name goes on below. There is room for three lines. */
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
