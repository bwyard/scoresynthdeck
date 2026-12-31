<script lang="ts">
  import NameBox from '../glyphs/NameBox.svelte';
  import type { Session } from '../session.svelte';

  type Props = { session: Session };
  /** Asks what a sound that somebody keeps is called, or gets another name. */
  const { session }: Props = $props();
  const { mine } = $derived(session);
</script>

{#if mine.naming}
  <NameBox
    label="Name of this sound"
    name={mine.naming.name}
    done={mine.naming.isNew ? 'Keep it' : 'Take this name'}
    ondone={mine.take}
    onback={mine.endNaming}
  />
{/if}
