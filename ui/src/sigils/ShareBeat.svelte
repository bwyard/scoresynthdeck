<script lang="ts">
  import type { Session } from '../session.svelte';
  import { WAYS } from '../sharing.svelte';
  import Button from '../sparks/Button.svelte';
  import ChoiceBox from '../sparks/ChoiceBox.svelte';

  type Props = { session: Session };
  /** Whether the deck leads other MIDI devices, or follows one. */
  const { session }: Props = $props();
  const { sharing } = $derived(session);

  const choices = $derived([
    { id: null, name: 'No device' },
    ...sharing.outputs.map((name) => ({ id: name, name })),
  ]);
</script>

<div class="shared" role="group" aria-label="Shared beat">
  <b>Shared beat</b>
  <div class="ways">
    {#each WAYS as { way, name } (way)}
      {const isOn = $derived(sharing.way === way)}
      <Button size="tight" {isOn} aria-pressed={isOn} onclick={() => sharing.share(way)}
        >{name}</Button
      >
    {/each}
  </div>
  {#if sharing.way === 'leads'}
    <ChoiceBox
      label="Device that follows"
      {choices}
      at={choices.findIndex(({ id }) => id === sharing.output)}
      onchange={(at) => {
        void sharing.lead(choices[at]?.id ?? null);
      }}
    />
  {/if}
  <p>{sharing.text}</p>
</div>

<style>
  .shared {
    display: grid;
    grid-template-columns: 8em minmax(0, 1fr);
    align-items: center;
    gap: 0.3em 0.6em;
    padding-bottom: 0.4em;
    border-bottom: 1px solid var(--button);
  }
  .ways {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4em;
  }
  .shared > :global(select),
  p {
    grid-column: 2;
  }
  p {
    margin: 0;
    line-height: 1.25;
    overflow-wrap: anywhere;
  }
</style>
