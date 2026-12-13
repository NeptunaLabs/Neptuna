<script lang="ts">
import type { ComponentProps } from 'svelte';
import { FieldDescription } from '#lib/components/ui/field/index.js';
import { FormDescriptionState } from './context.svelte.js';

let {
	ref = $bindable(null),
	children,
	...restProps
}: ComponentProps<typeof FieldDescription> = $props();

const description = FormDescriptionState.create();
</script>

<FieldDescription bind:ref id={description.id} {...restProps}>
	{@render children?.()}
</FieldDescription>
