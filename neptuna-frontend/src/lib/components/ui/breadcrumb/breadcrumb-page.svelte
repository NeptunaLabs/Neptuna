<script lang="ts">
import type { HTMLAttributes } from 'svelte/elements';
import { cn, type WithElementRef } from '#lib/utils.js';

let {
	ref = $bindable(null),
	class: className,
	children,
	...restProps
}: WithElementRef<HTMLAttributes<HTMLSpanElement>> = $props();
</script>

<!-- biome-ignore lint/a11y/useFocusableInteractive: shadcn -->
<!-- biome-ignore lint/a11y/useSemanticElements: shadcn -->
<span
	bind:this={ref}
	data-slot="breadcrumb-page"
	role="link"
	aria-disabled="true"
	aria-current="page"
	class={cn('text-foreground font-normal', className)}
	{...restProps}
>
	{@render children?.()}
</span>
