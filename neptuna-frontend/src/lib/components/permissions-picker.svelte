<script lang="ts">
import { createRolesGetPermissions } from '#lib/api/generated/index.ts';
import type { Permission } from '#lib/api/generated/schemas/index.ts';
import { Checkbox } from '#lib/components/ui/checkbox/index.ts';
import { Label } from '#lib/components/ui/label/index.ts';
import { Skeleton } from '#lib/components/ui/skeleton/index.ts';

let { selected = $bindable<Permission[]>([]) }: { selected: Permission[] } =
	$props();

const catalog = createRolesGetPermissions();

const groups = $derived.by(() => {
	const grouped = new Map<
		string,
		{ permission: Permission; label: string }[]
	>();

	for (const definition of catalog.data?.data ?? []) {
		const group = grouped.get(definition.group) ?? [];

		group.push({
			permission: definition.permission,
			label: definition.label,
		});

		grouped.set(definition.group, group);
	}

	return [...grouped];
});
</script>

{#if catalog.isSuccess}
	<div class="flex flex-col gap-4 max-h-72 overflow-y-auto pr-1">
		{#each groups as [group, permissions] (group)}
			<div class="flex flex-col gap-2">
				<span class="text-xs text-muted-foreground">{group}</span>
				{#each permissions as { permission, label } (permission)}
					<div class="flex items-center gap-2">
						<Checkbox
							id={permission}
							checked={selected.includes(permission)}
							onCheckedChange={(checked) => {
								selected = checked
									? [...selected, permission]
									: selected.filter((value) => value !== permission);
							}}
						/>
						<Label for={permission} class="text-sm font-normal">
							{label}
						</Label>
					</div>
				{/each}
			</div>
		{/each}
	</div>
{:else}
	<Skeleton class="h-72 w-full rounded-md" />
{/if}
