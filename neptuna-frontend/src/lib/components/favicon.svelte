<script lang="ts">
import { cn } from '#lib/utils.ts';

const { class: className }: { class?: string } = $props();
</script>

<svg
	class={cn('text-white size-5', className)}
	viewBox="0 0 311 311"
	fill="none"
	xmlns="http://www.w3.org/2000/svg"
>
	<title>Neptuna</title>
	<path
		d="M0 7.62939e-06L155.5 311L126.344 126.344L311 7.62939e-06L155.5 311L191.135 126.344L0 7.62939e-06Z"
		fill="currentColor"
	/>
</svg>
