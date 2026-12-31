<script lang="ts">
  import type { More } from '../more.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { more: More };
  const { more }: Props = $props();
</script>

<Button
  aria-expanded={more.box === 'more'}
  onclick={() => {
    more.open();
  }}>More</Button
>
