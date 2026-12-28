<script lang="ts">
  import { allEntries } from '../ready';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import Scroll from '../sparks/Scroll.svelte';
  import SettingsHead from './SettingsHead.svelte';

  type Props = { session: Session };
  /** A switch for each kind of synth, so that somebody can begin with fewer sounds. */
  const { session }: Props = $props();
  const { shelf, showing } = $derived(session);
  const countOf = (id: string) =>
    allEntries(shelf).filter(({ place, switchId }) => place.list === 'ready' && switchId === id)
      .length;
</script>

<div class="page">
  <SettingsHead {session} page="shows" next="Off only hides them" />
  <section aria-label="Which sounds show">
    <Scroll columns={2}>
      {#each shelf.switches ?? [] as one (one.id)}
        {const isOn = $derived(showing.isOn(one))}
        <Button
          size="tight"
          isLeft
          role="switch"
          aria-checked={isOn}
          aria-label={one.name}
          onclick={() => {
            showing.toggle(one);
          }}
          ><span class="row"
            ><span><b>{one.name}</b><small>{one.about} · {countOf(one.id)}</small></span><i
              class={{ isOn }}>{isOn ? 'On' : 'Off'}</i
            ></span
          ></Button
        >
      {/each}
    </Scroll>
  </section>
  <small>
    Songs, pads and favorites keep every sound they have, also when it is off. Find a sound finds
    all of them.
  </small>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    gap: 0.45rem;
    min-height: 0;
  }
  section {
    display: grid;
    min-height: 0;
  }
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 0.5rem;
    padding-block: 0.2rem;
    line-height: 1.2;
  }
  small {
    display: block;
    font-size: 0.8rem;
    opacity: 0.85;
  }
  i {
    min-width: 2.4em;
    padding: 0.3em 0.4em;
    border-radius: 6px;
    font-style: normal;
    text-align: center;
    background: #1d1b22;
  }
  i.isOn {
    background: var(--accent);
    color: var(--on-accent);
  }
</style>
