<script lang="ts">
import ArrowDownWideNarrowIcon from '@lucide/svelte/icons/arrow-down-wide-narrow';
import * as Select from './ui/select';

const filters = [
	{ value: 'a-z', label: 'A-Z' },
	{ value: 'z-a', label: 'Z-A' },
	{ value: 'newest', label: 'Newest' },
	{ value: 'oldest', label: 'Oldest' },
];

let { open = $bindable(false), value = $bindable<string>('a-z') } = $props();

const triggerContent = $derived(
	filters.find((f) => f.value === value)?.label ?? 'Select filter',
);
</script>

<Select.Root type="single" bind:open bind:value>
	<Select.Trigger>
		<ArrowDownWideNarrowIcon class="size-4" />
		{triggerContent}
	</Select.Trigger>
	<Select.Content>
		{#each filters as filter}
			<Select.Item value={filter.value}>{filter.label}</Select.Item>
		{/each}
	</Select.Content>
</Select.Root>
