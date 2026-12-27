<script lang="ts">
  import { COMMANDS } from '../commands';
  import GuideStep from '../glyphs/GuideStep.svelte';
  import { DECK_GUIDES, type Guide, GUIDES } from '../help';
  import { keyName, SHORTCUTS } from '../keyboard';
  import type { Session } from '../session.svelte';

  import Button from '../sparks/Button.svelte';
  import Scroll from '../sparks/Scroll.svelte';

  type Props = {
    session: Session;
    /** The computer shows the deck itself, so it gets the same steps. */
    isDrawn?: boolean;
    /** Goes back from the page. On the screen of the deck there is nothing to go back to. */ onback?: () => void;
  };
  const { session, isDrawn = false, onback }: Props = $props();
  const isDeck = $derived(!onback);

  const guides = $derived(isDeck || isDrawn ? DECK_GUIDES : GUIDES);
  const HEADINGS = { how: 'Step by step', tip: 'Tips', more: 'Good to know' } as const;
  type Page = { title: string; kind: keyof typeof HEADINGS };
  const pages: readonly Page[] = $derived([
    ...guides.map(({ title, kind }): Page => ({ title, kind: kind ?? 'how' })),
    { title: 'All the synths', kind: 'more' },
    ...(isDeck ? [] : ([{ title: 'Keys on your keyboard', kind: 'more' }] as const)),
  ]);
  let page = $state(0);
  const guide = $derived(guides[page]);
  const isSounds = $derived(page === guides.length);

  const show = (shown: Guide) => {
    session.coach.start(shown);
    onback?.();
  };
</script>

<!-- On the deck this is one page of the screen, on the computer it is all there is. -->
<svelte:element this={isDeck ? 'div' : 'main'} class={isDeck ? 'narrow' : 'whole'}>
  <nav aria-label="Help">
    <Scroll>
      {#each pages as { title, kind }, at (title)}
        {#if kind !== pages[at - 1]?.kind}<h2>{HEADINGS[kind]}</h2>{/if}
        <Button
          isOn={page === at}
          aria-current={page === at ? 'page' : undefined}
          onclick={() => {
            page = at;
          }}>{title}</Button
        >
      {/each}
    </Scroll>
  </nav>
  <!-- The arrows move a text that is longer than its place. -->
  <article data-reads>
    {#if !isDeck}<header>
        <h1>{pages[page]?.title}</h1>
        {#if guide && !guide.isReading && !isDeck}
          <Button
            isOn
            onclick={() => {
              show(guide);
            }}>Show me on the deck</Button
          >
        {/if}
        {#if onback}<Button onclick={onback}>Back to the deck</Button>{/if}
      </header>{/if}
    {#if guide}
      <ol>
        {#each guide.steps as step (step)}<li><GuideStep {step} /></li>{/each}
      </ol>
    {:else if isSounds}
      <dl>
        {#each session.sounds as { name, about, dials } (name)}
          <dt>{name}</dt>
          <dd>
            {about}
            <small>{dials.map((dial) => dial.name).join(' · ')}</small>
          </dd>
        {/each}
      </dl>
    {:else}
      <dl>
        <dt>A to ; and the row above</dt>
        <dd>The piano</dd>
        <dt>1 to 8</dt>
        <dd>The first eight pads</dd>
        {#each Object.entries(SHORTCUTS) as [code, command] (code)}
          <dt>{keyName(code)}</dt>
          <dd>{COMMANDS[command]}</dd>
        {/each}
      </dl>
    {/if}
  </article>
</svelte:element>

<style>
  .narrow,
  .whole {
    display: grid;
    grid-template-columns: 15em minmax(0, 1fr);
    gap: 1.2em;
    min-height: 0;
  }
  .whole {
    box-sizing: border-box;
    height: 100vh;
    padding: 1em;
  }
  .narrow {
    grid-template-columns: 12.5em minmax(0, 1fr);
    gap: 0.7em;
  }
  nav {
    display: grid;
    min-height: 0;
  }
  h2 {
    margin-top: 0.4em;
    color: var(--accent);
  }
  h2:first-child {
    margin-top: 0;
  }
  article {
    min-height: 0;
    overflow-y: auto;
  }
  nav :global(button) {
    padding: 0.4em 0.7em;
    text-align: left;
  }
  header {
    display: flex;
    align-items: center;
    gap: 0.6em;
  }
  h1 {
    flex: 1;
    margin: 0;
    font-size: 1.3rem;
  }
  ol {
    max-width: 42em;
    padding-left: 1.5em;
  }
  li {
    margin-bottom: 0.8em;
    line-height: 1.5;
  }
  .narrow ol {
    margin: 0.2em 0 0;
  }
  .narrow li {
    margin-bottom: 0.5em;
    line-height: 1.35;
  }
  dl {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 0.5em 1.2em;
  }
  dt {
    font-weight: 600;
  }
  dd {
    margin: 0;
  }
  .narrow dl {
    grid-template-columns: minmax(0, 1fr);
    gap: 0.2em;
    margin: 0;
  }
  .narrow dd {
    margin-bottom: 0.6em;
  }
  small {
    display: block;
    color: #cfc8da;
  }
</style>
