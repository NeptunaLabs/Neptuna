<script lang="ts">
import type { ComponentProps } from 'svelte';
import * as Select from '#lib/components/ui/select/index.ts';

const items = [
	{ label: '30 days', value: '30' },
	{ label: '60 days', value: '60' },
	{ label: '90 days', value: '90' },
];

let {
	value = $bindable<number | null | undefined>(),
	...props
}: { value: number | null | undefined } & ComponentProps<
	typeof Select.Trigger
> = $props();
</script>

<Select.Root onValueChange={(v) => (value = Number(v))} type="single" {items}>
	<Select.Trigger {...props}>
		<Select.Value placeholder="Select" />
	</Select.Trigger>
	<Select.Content>
		<Select.Group>
			<Select.Label>Expiration</Select.Label>
			{#each items as item (item.value)}
				<Select.Item value={item.value} label={item.label}>
					{item.label}
				</Select.Item>
			{/each}
		</Select.Group>
	</Select.Content>
</Select.Root>
