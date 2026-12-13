<script lang="ts">
import type { ComponentProps } from 'svelte';
import { FieldError } from '#lib/components/ui/field/index.js';
import { FormFieldState } from './context.svelte.js';

let {
	ref = $bindable(null),
	...restProps
}: Omit<ComponentProps<typeof FieldError>, 'errors'> = $props();

const fieldState = FormFieldState.get();
</script>

{#if fieldState.isInvalid}
	<FieldError
		bind:ref
		id={fieldState.errorId}
		errors={fieldState.errors}
		{...restProps}
	/>
{/if}
