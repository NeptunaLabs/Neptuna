<script lang="ts">
import CircleAlertIcon from '@lucide/svelte/icons/circle-alert';

const { error }: { error?: string } = $props();
</script>

{#if error}
	<div class="flex items-center gap-2 p-2 rounded-lg bg-red-950">
		<CircleAlertIcon class="size-4 text-destructive" />
		<span class="text-sm text-destructive">{error}</span>
	</div>
{/if}
