<script lang="ts">
  import { COMMANDS } from '../commands';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
</script>

{#if session.grid.isFrom}
  <Button onclick={() => session.show('grid')}>◀ {COMMANDS.beat}</Button>
{/if}
