<script lang="ts">
import * as Select from './ui/select';

const PAGES = [
	{ value: '8', label: '8 per page' },
	{ value: '16', label: '16 per page' },
	{ value: '32', label: '32 per page' },
];

let { open = $bindable(false), value = $bindable<string>('8') } = $props();

const triggerContent = $derived(
	PAGES.find((option) => option.value === value)?.label ?? 'Select per page',
);
</script>

<Select.Root type="single" bind:open bind:value>
	<Select.Trigger>{triggerContent}</Select.Trigger>
	<Select.Content>
		{#each PAGES as option (option.value)}
			<Select.Item value={option.value}>{option.label}</Select.Item>
		{/each}
	</Select.Content>
</Select.Root>
