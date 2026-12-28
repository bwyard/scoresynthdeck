<script lang="ts">
  import Button from '../sparks/Button.svelte';

  type Props = { text: string; onclick: () => void };
  /** Says that there are more sounds than somebody sees, and goes to where they are turned on. */
  const { text, onclick }: Props = $props();
</script>

<div>
  <p>{text}</p>
  <Button size="tight" data-block="Switched off" {onclick}>Which sounds show</Button>
</div>

<style>
  div {
    grid-column: 1 / -1;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.8rem;
    margin-top: 0.25rem;
  }
  p {
    margin: 0;
    line-height: 1.2;
  }
</style>
