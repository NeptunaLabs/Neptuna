<script lang="ts">
import SearchIcon from '@lucide/svelte/icons/search';
import UserRoundIcon from '@lucide/svelte/icons/user-round';
import { formatDistance } from 'date-fns';
import { untrack } from 'svelte';
import { apiErrorMessage } from '#lib/api/error.ts';
import type { Filter } from '#lib/api/generated/schemas/filter.ts';
import { createUsersGetAll } from '#lib/api/generated/users/users.ts';
import ErrorNotice from '#lib/components/error-notice.svelte';
import FiltersSelect from '#lib/components/filters-select.svelte';
import PerPageSelect from '#lib/components/per-page-select.svelte';
import Badge from '#lib/components/ui/badge/badge.svelte';
import Button from '#lib/components/ui/button/button.svelte';
import * as Empty from '#lib/components/ui/empty/index.ts';
import * as InputGroup from '#lib/components/ui/input-group/index.ts';
import Skeleton from '#lib/components/ui/skeleton/skeleton.svelte';
import * as Table from '#lib/components/ui/table/index.ts';
import UserActionsDropdown from '#lib/components/users/user-actions-dropdown.svelte';
import UserCreateDialog from '#lib/components/users/user-create-dialog.svelte';
import { debounced } from '#lib/hooks/debounced.svelte.ts';
import { page } from '$app/state';

let pageNumber = $state<number>(1);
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
		pageNumber = 1;
	});
});

const users = createUsersGetAll(() => ({
	page: pageNumber,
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
					<UserRoundIcon class="size-6 text-muted-foreground" />
					<span class="text-lg font-medium">Users</span>
				</div>
				<span class="text-sm text-muted-foreground">
					Manage who can sign in and what they are allowed to do
				</span>
			</div>
		</div>
		<div class="flex w-full flex-col p-5 gap-6">
			<div class="flex justify-between items-center">
				<InputGroup.Root class="lg:w-1/3 w-full">
					<InputGroup.Input
						placeholder="Search users..."
						bind:value={search}
						maxlength={20}
					/>
					<InputGroup.Addon>
						<SearchIcon />
					</InputGroup.Addon>
				</InputGroup.Root>
				<div class="flex items-center gap-2">
					<FiltersSelect bind:value={filter} />
					<UserCreateDialog />
				</div>
			</div>
			{#if users.isSuccess}
				{#if users.data.data.users.length}
					<div class="w-full rounded-md border overflow-hidden">
						<Table.Root>
							<Table.Header>
								<Table.Row>
									<Table.Head class="px-4">Username</Table.Head>
									<Table.Head>Email</Table.Head>
									<Table.Head>Role</Table.Head>
									<Table.Head>Joined</Table.Head>
									<Table.Head class="w-0"></Table.Head>
								</Table.Row>
							</Table.Header>
							<Table.Body>
								{#each users.data.data.users as user (user.id)}
									{@const self = user.id === page.data.user?.id}
									<Table.Row>
										<Table.Cell class="px-4 font-medium">
											<div class="flex items-center gap-2">
												{user.username}
												{#if self}
													<Badge variant="outline">You</Badge>
												{/if}
											</div>
										</Table.Cell>
										<Table.Cell class="text-muted-foreground">
											{user.email}
										</Table.Cell>
										<Table.Cell>
											{#if user.role}
												<Badge variant="secondary">{user.role.name}</Badge>
											{:else if user.owner}
												<Badge>Owner</Badge>
											{:else}
												<Badge variant="outline">None</Badge>
											{/if}
										</Table.Cell>
										<Table.Cell class="text-muted-foreground">
											{formatDistance(new Date(user.createdAt), new Date(), {
												addSuffix: true,
											})}
										</Table.Cell>
										<Table.Cell>
											<UserActionsDropdown {user} {self} />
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
									<UserRoundIcon />
								</Empty.Media>
								<Empty.Title>No users found</Empty.Title>
								<Empty.Description>
									Invite your team by creating their accounts here.
								</Empty.Description>
							</Empty.Header>
						</Empty.Root>
					</div>
				{/if}
			{:else if users.isError}
				<ErrorNotice error={apiErrorMessage(users.error)} />
			{:else}
				<Skeleton class="w-full h-40 rounded-md" />
			{/if}
		</div>
		<div class="flex w-full justify-between items-center p-5 gap-6 border-t">
			{#if users.isSuccess}
				<span class="text-muted-foreground text-sm">
					Showing {users.data.data.users.length} of
					{users.data.data.total}
					user(s)
				</span>
			{/if}
			<div class="flex items-center gap-2">
				<PerPageSelect bind:value={perPage} />
				<Button
					variant="outline"
					onclick={() => (pageNumber = Math.max(pageNumber - 1, 1))}
					disabled={pageNumber === 1}
				>
					Previous
				</Button>
				<Button
					variant="outline"
					onclick={() => (pageNumber = pageNumber + 1)}
					disabled={!users.isSuccess ||
						users.data.data.users.length < perPageCount}
				>
					Next
				</Button>
			</div>
		</div>
	</div>
</div>
