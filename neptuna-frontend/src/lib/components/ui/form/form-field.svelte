<script
	lang="ts"
	generics="T extends Record<string, unknown>, U extends FormPath<T>"
>
import { type FieldProps, Field as FormsnapField } from 'formsnap';
import type { ComponentProps } from 'svelte';
import type { FormPath } from 'sveltekit-superforms';
import { Field } from '#lib/components/ui/field/index.js';
import type { WithoutChildren } from '#lib/utils.js';

let {
	ref = $bindable(null),
	form,
	name,
	children: childrenProp,
	...restProps
}: FieldProps<T, U> & WithoutChildren<ComponentProps<typeof Field>> = $props();
</script>

<FormsnapField {form} {name}>
	{#snippet children({ constraints, errors, tainted, value })}
		<Field
			bind:ref
			data-invalid={errors.length > 0 ? true : undefined}
			{...restProps}
		>
			{@render childrenProp?.({
				constraints,
				errors,
				tainted,
				value: value as T[U],
			})}
		</Field>
	{/snippet}
</FormsnapField>
