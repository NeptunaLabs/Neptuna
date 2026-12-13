<script lang="ts">
import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
import PlusIcon from '@lucide/svelte/icons/plus';
import { createOrganizationsGetAll } from '#lib/api/generated/index.ts';
import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.ts';
import { getOrganizationContext } from './context';
import OrganizationsCreateDialog from './organizations-create-dialog.svelte';

const organizations = createOrganizationsGetAll();

const ctx = getOrganizationContext();

let organizationCreateDialogOpen = $state(false);
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger class="flex items-center gap-1"
		>{ctx.organization.name}
		<ChevronDownIcon class="size-4" />
	</DropdownMenu.Trigger>
	<DropdownMenu.Content class="min-w-75">
		<DropdownMenu.Label>Organizations</DropdownMenu.Label>
		<DropdownMenu.Group>
			{#if organizations.isSuccess}
				{#each organizations.data.data as organization}
					<DropdownMenu.Item
						class="flex justify-between items-center z-50"
						onclick={() => ctx.set(organization)}
					>
						{organization.name}
					</DropdownMenu.Item>
				{/each}
			{/if}
			<DropdownMenu.Separator />
			<DropdownMenu.Item
				class="flex items-center gap-1"
				onclick={() => (organizationCreateDialogOpen = true)}
			>
				<PlusIcon />
				Create organization
			</DropdownMenu.Item>
		</DropdownMenu.Group>
	</DropdownMenu.Content>
</DropdownMenu.Root>

<OrganizationsCreateDialog bind:open={organizationCreateDialogOpen} />
