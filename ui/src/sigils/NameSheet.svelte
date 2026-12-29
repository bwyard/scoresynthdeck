<script lang="ts">
  import { NAME_CHOICES } from '../arranging';
  import MoreBox from '../glyphs/MoreBox.svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  /** What the open part can be called, all at once. */
  const { session }: Props = $props();
  const { arranging, more } = $derived(session);
</script>

<MoreBox name="Name of this part" columns={2} onclose={more.close}>
  {#each NAME_CHOICES as { name }, choice (name)}
    {const isOn = $derived(choice === arranging.name)}
    <Button
      {isOn}
      aria-pressed={isOn}
      data-chosen={isOn ? '' : undefined}
      onclick={() => {
        void arranging.setName(choice);
        more.close();
      }}>{name}</Button
    >
  {/each}
  <Button
    isOn={arranging.ownName !== undefined}
    data-chosen={arranging.ownName === undefined ? undefined : ''}
    note={arranging.ownName}
    onclick={() => {
      more.open('ownName');
    }}>Own name</Button
  >
</MoreBox>
