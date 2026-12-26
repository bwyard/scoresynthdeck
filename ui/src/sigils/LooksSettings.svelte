<script lang="ts">
  import Where from '../glyphs/Where.svelte';
  import { COLOURS, GROUNDS, SIZES } from '../looks.svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { looks } = $derived(session);

  const colours = COLOURS.map(({ name, value }) => ({ name, colour: value }));
  const grounds = GROUNDS.map(({ name, value }) => ({ name, colour: value.button }));
  const sizes = SIZES.map(({ name }) => ({ name, colour: undefined }));
  /** The words on the deck's own screen are already as large as fits. */
  const rows = $derived([
    { what: 'colour', name: 'Lights', choices: colours, chosen: looks.colour },
    { what: 'ground', name: 'Background', choices: grounds, chosen: looks.ground },
    ...(session.device
      ? []
      : [{ what: 'size', name: 'Size', choices: sizes, chosen: looks.size } as const]),
  ] as const);
</script>

<div class="page">
  <Where
    message={session.message}
    path={['Settings', 'Screen and colours']}
    next="You see it right away"
  />
  <section>
    {#each rows as { what, name, choices, chosen } (what)}
      <div class="row" role="group" aria-label={name}>
        <span>{name}</span>
        <div class="choices">
          {#each choices as choice (choice.name)}
            <Button
              size="tight"
              isOn={choice.name === chosen}
              aria-pressed={choice.name === chosen}
              onclick={() => {
                looks.choose(what, choice.name);
              }}
            >
              {#if choice.colour}<i style:background={choice.colour}></i>{/if}{choice.name}
            </Button>
          {/each}
        </div>
      </div>
    {/each}
  </section>
  <footer><Button onclick={looks.reset}>Back to how it was</Button></footer>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    gap: 0.4rem;
    min-height: 0;
  }
  section {
    display: grid;
    align-content: space-evenly;
  }
  .row {
    display: grid;
    grid-template-columns: 6rem minmax(0, 1fr);
    align-items: center;
    gap: 0.6rem;
  }
  .choices {
    display: flex;
    gap: 0.35rem;
  }
  .choices > :global(button) {
    flex: 1 1 auto;
    padding-inline: 0.3rem;
    white-space: nowrap;
  }
  i {
    display: inline-block;
    width: 0.8rem;
    height: 0.8rem;
    margin-right: 0.35rem;
    border: 1px solid #fff;
    border-radius: 50%;
    vertical-align: -0.05rem;
  }
  footer {
    display: flex;
    justify-content: end;
  }
</style>
