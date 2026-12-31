<script lang="ts">
  import NameBox, { NAME_IT } from '../glyphs/NameBox.svelte';
  import Where from '../glyphs/Where.svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import Scroll from '../sparks/Scroll.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { sampling } = $derived(session);

  let isNaming = $state(false);
  /** The kit that was opened or kept last. */
  let chosen = $state<string | undefined>();
  /** A name that another kit has already. */
  let taken = $state<string | undefined>();
  /** The first one is the kit of a new song, which is always there. */
  const first = $derived(sampling.kits[0]);

  const openKit = async (name: string) => {
    if (await sampling.openKit(name)) chosen = name;
  };
  const keep = async (name: string, replaces: boolean) => {
    if (await sampling.keepKit(name, replaces)) chosen = name;
    taken = undefined;
    isNaming = false;
  };
  const isSame = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();
  const take = (name: string) => {
    const other = sampling.kits.find((kit) => isSame(kit, name));
    if (other) taken = other;
    else void keep(name, false);
  };
</script>

<div class="page">
  <Where
    news={session.news}
    path={['Pads', 'Drum kits']}
    next={isNaming ? NAME_IT : 'A kit is what all 16 pads play'}
  >
    <Button onclick={() => session.show('sampler')}>◀ Sampler</Button>
  </Where>
  {#if taken !== undefined}
    {const name = $derived(taken)}
    <div class="ask" role="group" aria-label="Replace it?">
      <p>There is a kit called {name} already.</p>
      <Button onclick={() => keep(name, true)}>Replace it</Button>
      <Button
        onclick={() => {
          taken = undefined;
        }}>Take another name</Button
      >
    </div>
  {:else if isNaming}
    <NameBox
      label="Name of this kit"
      name={chosen === first ? '' : (chosen ?? '')}
      done="Keep it"
      ondone={take}
      onback={() => {
        isNaming = false;
      }}
    />
  {:else}
    <section>
      <div class="list" role="group" aria-label="Kits">
        <Scroll columns={2}>
          {#each sampling.kits as kit (kit)}
            <Button
              isLeft
              size="tight"
              isOn={kit === chosen}
              aria-pressed={kit === chosen}
              onclick={() => openKit(kit)}>{kit}</Button
            >
          {/each}
        </Scroll>
      </div>
      <div class="do" role="group" aria-label="Keep or take off">
        <Button
          onclick={() => {
            isNaming = true;
          }}>Keep these pads as a kit</Button
        >
        <Button
          disabled={chosen === undefined || chosen === first}
          onclick={async () => {
            if (chosen !== undefined && (await sampling.hideKit(chosen))) chosen = undefined;
          }}>Take off the list</Button
        >
        <p>Touch a kit to put it on the pads. Hit them to hear it. The beat plays it too.</p>
      </div>
    </section>
  {/if}
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
    gap: 0.4em;
    min-height: 0;
  }
  section {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(0, 1fr);
    gap: 0.8em;
    min-height: 0;
  }
  .list {
    display: grid;
    min-height: 0;
  }
  .do,
  .ask {
    display: grid;
    align-content: start;
    grid-auto-rows: minmax(var(--touch), auto);
    gap: var(--gap);
  }
  .ask {
    justify-items: center;
    align-content: center;
  }
  p {
    margin: 0;
  }
</style>
