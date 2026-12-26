<script lang="ts">
  import Button from '../sparks/Button.svelte';

  type Props = { name: string | undefined; isFavourite: boolean; onclick: () => void };
  /** Keeps the sound that is chosen now, or takes it away again. */
  const { name, isFavourite, onclick }: Props = $props();
</script>

<Button size="tight" note={name} {onclick}
  >{isFavourite ? '★ Remove favourite' : '☆ Add to favourites'}</Button
>
