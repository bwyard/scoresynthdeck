<script lang="ts">
  import Help from './Help.svelte';
  import type { Session } from '../session.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
</script>

<Help {session} isDeck />
