<script lang="ts">
  import { untrack } from 'svelte';
  import { type News, newsText } from '../news';
  import Button from '../sparks/Button.svelte';

  type Way = { readonly isOff: boolean; readonly go: () => void };
  type Props = {
    news: News;
    name: string;
    /** What a touch on the name does, for below it while there is no news. */
    hint: string;
    before: Way;
    after: Way;
    /** Opens the sound. Something without one of its own has nothing to open. */
    onopen?: (() => void) | undefined;
  };
  /** Which sound is chosen? A touch on its name opens it. */
  const { news, name, hint, before, after, onopen }: Props = $props();
  const old = untrack(() => news.said);
</script>

<header role="group" aria-label="The chosen sound">
  <Button aria-label="Sound before" disabled={before.isOff} onclick={before.go}>◀</Button>
  <div>
    {#if onopen}
      <button type="button" aria-label="Another sound, {name}" onclick={onopen}
        ><strong>{name}</strong></button
      >
    {:else}
      <strong>{name}</strong>
    {/if}
    <p role="status">{newsText(news, { before: old, next: hint })}</p>
  </div>
  <Button aria-label="Sound after" disabled={after.isOff} onclick={after.go}>▶</Button>
</header>

<style>
  header {
    --button: #1d3a30;
    display: flex;
    align-items: center;
    gap: 0.6rem;
    padding: 0.1rem 0.5rem;
    color: #9ff2cf;
    background: #0c1412;
    border-radius: 8px;
  }
  header > :global(button) {
    min-width: 2.75em;
    color: inherit;
  }
  div {
    flex: 1;
    position: relative;
    min-width: 0;
    text-align: center;
  }
  /* All of the head but the arrows can be touched. The name needs no more room for that. */
  div > button[type] {
    min-height: 0;
    max-width: 100%;
    padding: 0;
    color: inherit;
    background: none;
    border: 0;
    border-radius: 3px;
    box-shadow: none;
  }
  button::after {
    content: '';
    position: absolute;
    inset: 0;
  }
  strong {
    display: block;
    overflow: hidden;
    font-size: 1.4rem;
    line-height: 1.35;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  p {
    margin: 0;
    overflow: hidden;
    font-size: 0.875rem;
    line-height: 1.2;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
