<script lang="ts">
  type Props = { name: string };
  const { name }: Props = $props();
</script>

<p>{name} <small>Not ready yet</small></p>

<style>
  p {
    display: flex;
    flex-wrap: wrap;
    align-content: center;
    align-items: baseline;
    justify-content: space-between;
    gap: 0 0.6rem;
    box-sizing: border-box;
    min-height: 44px;
    margin: 0;
    padding: 0 0.9rem;
    border-radius: 6px;
    background: repeating-linear-gradient(
      -45deg,
      color-mix(in srgb, var(--button) 35%, var(--ground)) 0 6px,
      color-mix(in srgb, var(--button) 60%, var(--ground)) 6px 12px
    );
  }
  small {
    font-size: 1rem;
  }
</style>
