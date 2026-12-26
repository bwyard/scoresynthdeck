<script lang="ts">
  import Screen from '../sigils/Screen.svelte';
  import type { Session } from '../session.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
</script>

<Screen {session} />
