<script lang="ts">
  import Pads from './Pads.svelte';
  import type { Session, Side } from './session.svelte';
  import Songs from './Songs.svelte';
  import Sounds from './Sounds.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  const VIEWS: Partial<Record<Side, typeof Pads>> = { sounds: Sounds, songs: Songs };
  const View = $derived(VIEWS[session.side] ?? Pads);
</script>

<View {session} />
