<script lang="ts">
  import { type Snippet, untrack } from 'svelte';
  import { type News, newsText } from '../news';

  type Props = {
    news: News;
    path: readonly (string | undefined)[];
    /** What comes next. */
    next?: string;
    /** For a page about one thing, which has its name as a title. */
    isLarge?: boolean;
    /** Something to press at the begin of the line. */
    before?: Snippet;
    /** Something to press at the end of the line. */
    children?: Snippet;
  };
  /** Where somebody is and how they got there. News takes the place of what comes next, but a trouble never does. */
  const { news, path, next = '', isLarge = false, before, children }: Props = $props();
  const BETWEEN = ' › ';
  const old = untrack(() => news.said);
</script>

<header role="group" aria-label="Where you are">
  {@render before?.()}
  <div class={{ above: children, large: isLarge }}>
    <h2>
      {#each path.filter(Boolean) as step, at (at)}
        {#if at > 0}<i>{BETWEEN}</i>{/if}<span>{step}</span>
      {/each}
    </h2>
    <p role="status" class={{ both: news.lasting }}>{newsText(news, { before: old, next })}</p>
  </div>
  {@render children?.()}
</header>

<style>
  header {
    grid-column: 1 / -1;
    display: flex;
    align-items: center;
    gap: 0.6rem;
    white-space: nowrap;
  }
  div {
    flex: 1;
    min-width: 0;
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 1rem;
  }
  /* Beside a button there is only room for news under the path. */
  .above {
    display: block;
  }
  .above p {
    padding-bottom: 0.15em;
    line-height: 1.1;
    white-space: normal;
  }
  .both {
    white-space: normal;
  }
  h2 {
    flex: 0 1 auto;
    /* Room for the tails of letters, which would be cut off. */
    margin-bottom: -0.1em;
    padding-bottom: 0.1em;
    overflow: hidden;
    font-size: 1rem;
    line-height: 1.25;
    text-overflow: ellipsis;
  }
  .large h2 {
    font-size: 1.4rem;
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
    font-size: 0.8rem;
    opacity: 0.8;
    text-overflow: ellipsis;
  }
</style>
