<script lang="ts">
  import Button from '../sparks/Button.svelte';

  type Props = { isFavourite: boolean; onclick: () => void };
  /** Keeps the sound that is chosen now, or lets it go. */
  const { isFavourite, onclick }: Props = $props();
</script>

<Button size="tight" aria-label="Favorite" aria-pressed={isFavourite} {onclick}
  >{isFavourite ? '★' : '☆'} Favorite</Button
>
