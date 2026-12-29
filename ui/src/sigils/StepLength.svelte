<script lang="ts">
  import type { Beating } from '../beating.svelte';
  import Turner from '../glyphs/Turner.svelte';

  type Props = { beating: Beating };
  /** How long the steps of the beat are. */
  const { beating }: Props = $props();
</script>

<span>
  <Turner
    name=""
    label="How long a step is"
    text={beating.gridText}
    less="Longer steps"
    more="Shorter steps"
    onturn={beating.gridBy}
  />
</span>

<style>
  span {
    flex: none;
    width: 14.5em;
  }
</style>
