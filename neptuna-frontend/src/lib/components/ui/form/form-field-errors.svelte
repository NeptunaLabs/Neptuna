<script lang="ts">
import {
	type FieldErrorsProps,
	FieldErrors as FormsnapFieldErrors,
} from 'formsnap';
import { FieldError } from '#lib/components/ui/field/index.js';
import type { WithoutChildrenOrChild } from '#lib/utils.js';

let {
	ref = $bindable(null),
	...restProps
}: WithoutChildrenOrChild<FieldErrorsProps> = $props();
</script>

<FormsnapFieldErrors bind:ref {...restProps}>
	{#snippet child({ props, errors })}
		<div {...props} class="contents">
			<!-- biome-ignore lint/a11y/useValidAriaRole: shadcn -->
			<FieldError
				role={undefined}
				errors={errors.map((message) => ({ message }))}
			/>
		</div>
	{/snippet}
</FormsnapFieldErrors>
