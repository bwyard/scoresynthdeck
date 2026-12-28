<script lang="ts">
  import { type Snippet, untrack } from 'svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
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
  /** The same on Build, Beat and Notes: how long the loop is, what the page is about, and More. */
  const { session, hint, about, where, children }: Props = $props();
  const old = untrack(() => session.news);
  /** The same words can be news again, such as when a song is saved twice. */
  const isNews = $derived(session.news !== old);
</script>

<header role="group" aria-label="Where you are">
  <LoopButton looping={session.looping} />
  {@render children()}
  <div>
    {#if where && (about !== undefined || hint === undefined || session.arranging.isOnlyHere)}<small
        >in <span>{where}</span></small
      >{/if}
    <p role="status">{isNews ? session.news.text : (about ?? hint ?? '')}</p>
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
  div {
    flex: 1;
    min-width: 0;
    max-height: 3.3rem;
    overflow: hidden;
    line-height: 1.15;
  }
  small {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  p,
  small {
    margin: 0;
    font-size: 0.8rem;
    opacity: 0.85;
  }
</style>
