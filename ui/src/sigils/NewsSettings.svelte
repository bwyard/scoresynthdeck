<script lang="ts">
  import { RELEASES } from '../releases';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import Scroll from '../sparks/Scroll.svelte';
  import SettingsHead from './SettingsHead.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  let chosen = $state(0);
  const release = $derived(RELEASES[chosen]);
</script>

<div class="page">
  <SettingsHead {session} page="news" next="What each version brought" />
  <section>
    <nav aria-label="Versions">
      <Scroll>
        {#each RELEASES as { version }, at (version)}
          <Button
            isOn={at === chosen}
            aria-current={at === chosen ? 'page' : undefined}
            onclick={() => {
              chosen = at;
            }}>Version {version}</Button
          >
        {/each}
      </Scroll>
    </nav>
    <!-- The arrows move a text that is longer than its place. -->
    <article data-reads>
      {#if release}
        <p>{release.date}</p>
        {#each release.parts as { name, items } (name)}
          <h3>{name}</h3>
          <ul>
            {#each items as item (item)}<li>{item}</li>{/each}
          </ul>
        {/each}
      {/if}
    </article>
  </section>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.4rem;
    min-height: 0;
  }
  section {
    display: grid;
    grid-template-columns: 10rem minmax(0, 1fr);
    gap: 0.9rem;
    min-height: 0;
  }
  nav {
    display: grid;
    min-height: 0;
  }
  article {
    min-height: 0;
    overflow-y: auto;
  }
  p {
    margin: 0;
    opacity: 0.8;
  }
  h3 {
    margin: 0.4rem 0 0;
    font-size: 1rem;
    color: var(--accent);
  }
  ul {
    margin: 0.2rem 0 0;
    /* Not in rem, which the browser of Linux does not make larger here. */
    padding-left: 1.2em;
  }
  li {
    margin-bottom: 0.3rem;
    line-height: 1.35;
  }
</style>
