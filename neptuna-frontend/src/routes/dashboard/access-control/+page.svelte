<script lang="ts">
import KeyRoundIcon from '@lucide/svelte/icons/key-round';
import SearchIcon from '@lucide/svelte/icons/search';
import { formatDistance } from 'date-fns';
import { untrack } from 'svelte';
import { apiErrorMessage } from '#lib/api/error.ts';
import { createRolesGetAll } from '#lib/api/generated/index.ts';
import type { Filter } from '#lib/api/generated/schemas/filter.ts';
import RoleActionsDropdown from '#lib/components/access-control/role-actions-dropdown.svelte';
import RoleCreateDialog from '#lib/components/access-control/role-create-dialog.svelte';
import ErrorNotice from '#lib/components/error-notice.svelte';
import FiltersSelect from '#lib/components/filters-select.svelte';
import PerPageSelect from '#lib/components/per-page-select.svelte';
import { Badge } from '#lib/components/ui/badge/index.ts';
import Button from '#lib/components/ui/button/button.svelte';
import * as Empty from '#lib/components/ui/empty/index.ts';
import * as InputGroup from '#lib/components/ui/input-group/index.ts';
import { Skeleton } from '#lib/components/ui/skeleton/index.ts';
import * as Table from '#lib/components/ui/table/index.ts';
import { debounced } from '#lib/hooks/debounced.svelte.ts';

let page = $state<number>(1);
let perPage = $state<string>('8');

let search = $state<string>('');

let filter = $state<Filter>('a-z');

const perPageCount = $derived(Number.parseInt(perPage, 10) || 8);

const debouncedSearch = debounced(() => search);

const activeSearch = $derived(debouncedSearch.current);

$effect(() => {
	activeSearch;
	filter;
	perPageCount;

	untrack(() => {
		page = 1;
	});
});

const roles = createRolesGetAll(() => ({
	page,
	perPage: perPageCount,
	search: activeSearch,
	filter,
}));
</script>

<div class="flex w-full h-full min-w-0">
	<div
		class="flex flex-col rounded-xl bg-card w-full min-w-0 h-fit overflow-hidden"
	>
		<div class="flex items-center justify-between p-5 border-b">
			<div class="flex flex-col gap-1">
				<div class="flex items-center gap-2">
					<KeyRoundIcon class="size-6 text-muted-foreground" />
					<span class="text-lg font-medium">Access Control</span>
				</div>
				<span class="text-sm text-muted-foreground">
					Define the roles your team members can be given
				</span>
			</div>
		</div>
		<div class="flex w-full flex-col p-5 gap-6">
			<div class="flex justify-between items-center">
				<InputGroup.Root class="lg:w-1/3 w-full">
					<InputGroup.Input
						placeholder="Search roles..."
						bind:value={search}
						maxlength={20}
					/>
					<InputGroup.Addon>
						<SearchIcon />
					</InputGroup.Addon>
				</InputGroup.Root>
				<div class="flex items-center gap-2">
					<FiltersSelect bind:value={filter} />
					<RoleCreateDialog />
				</div>
			</div>
			{#if roles.isSuccess}
				{#if roles.data.data.roles.length}
					<div class="w-full rounded-md border overflow-hidden">
						<Table.Root>
							<Table.Header>
								<Table.Row>
									<Table.Head class="px-4">Name</Table.Head>
									<Table.Head>Description</Table.Head>
									<Table.Head>Permissions</Table.Head>
									<Table.Head>Created</Table.Head>
									<Table.Head class="w-0"></Table.Head>
								</Table.Row>
							</Table.Header>
							<Table.Body>
								{#each roles.data.data.roles as role (role.id)}
									<Table.Row>
										<Table.Cell class="px-4 font-medium">
											<div class="flex items-center gap-2">
												{role.name}
												{#if role.system}
													<Badge variant="outline">Built-in</Badge>
												{/if}
											</div>
										</Table.Cell>
										<Table.Cell class="text-muted-foreground">
											{role.description}
										</Table.Cell>
										<Table.Cell>
											<Badge variant="secondary">
												{role.permissions.length}
												permission(s)
											</Badge>
										</Table.Cell>
										<Table.Cell class="text-muted-foreground">
											{formatDistance(new Date(role.createdAt), new Date(), {
												addSuffix: true,
											})}
										</Table.Cell>
										<Table.Cell>
											<RoleActionsDropdown {role} />
										</Table.Cell>
									</Table.Row>
								{/each}
							</Table.Body>
						</Table.Root>
					</div>
				{:else}
					<div class="flex w-full h-full items-center justify-center">
						<Empty.Root>
							<Empty.Header>
								<Empty.Media variant="icon">
									<KeyRoundIcon />
								</Empty.Media>
								<Empty.Title>No roles yet</Empty.Title>
								<Empty.Description>
									Create a role to decide what your team members can do.
								</Empty.Description>
							</Empty.Header>
						</Empty.Root>
					</div>
				{/if}
			{:else if roles.isError}
				<ErrorNotice error={apiErrorMessage(roles.error)} />
			{:else}
				<Skeleton class="w-full h-40 rounded-md" />
			{/if}
		</div>
		<div class="flex w-full justify-between items-center p-5 gap-6 border-t">
			{#if roles.isSuccess}
				<span class="text-muted-foreground text-sm">
					Showing {roles.data.data.roles.length} of
					{roles.data.data.total}
					role(s)
				</span>
			{/if}
			<div class="flex items-center gap-2">
				<PerPageSelect bind:value={perPage} />
				<Button
					variant="outline"
					onclick={() => (page = Math.max(page - 1, 1))}
					disabled={page === 1}
				>
					Previous
				</Button>
				<Button
					variant="outline"
					onclick={() => (page = page + 1)}
					disabled={!roles.isSuccess ||
						roles.data.data.roles.length < perPageCount}
				>
					Next
				</Button>
			</div>
		</div>
	</div>
</div>
