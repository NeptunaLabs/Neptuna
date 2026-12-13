<script lang="ts">
import EllipsisVerticalIcon from '@lucide/svelte/icons/ellipsis-vertical';
import LogoutIcon from '@lucide/svelte/icons/log-out';
import ServerIcon from '@lucide/svelte/icons/server';
import SettingsIcon from '@lucide/svelte/icons/settings';
import UserCircleIcon from '@lucide/svelte/icons/user-circle';
import { createAuthSignOut } from '#lib/api/generated/index.ts';
import type { User } from '#lib/api/generated/schemas/index.ts';
import * as Avatar from '#lib/components/ui/avatar/index.ts';
import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.ts';
import * as Sidebar from '#lib/components/ui/sidebar/index.ts';
import { queryClient } from '#lib/query.ts';
import { goto } from '$app/navigation';
import ThemeSwitcher from '../theme-switcher.svelte';

const signOutMutation = createAuthSignOut(() => ({
	mutation: {
		onSettled: async () => {
			queryClient.clear();

			await goto('/auth/sign-in');
		},
	},
}));

const sidebar = Sidebar.useSidebar();

const { user }: { user: User } = $props();
</script>

<Sidebar.Menu>
	<Sidebar.MenuItem>
		<DropdownMenu.Root>
			<DropdownMenu.Trigger>
				{#snippet child({ props })}
					<Sidebar.MenuButton
						{...props}
						size="lg"
						class="data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground"
					>
						<Avatar.Root class="size-8 rounded-lg">
							<Avatar.Fallback class="rounded-lg"
								>{user.username.slice(0, 2).toUpperCase()}</Avatar.Fallback
							>
						</Avatar.Root>
						<div class="grid flex-1 text-start text-sm leading-tight">
							<span class="truncate font-medium">{user.username}</span>
							<span class="truncate text-xs text-muted-foreground"
								>{user.email}</span
							>
						</div>
						<EllipsisVerticalIcon class="ms-auto size-4" />
					</Sidebar.MenuButton>
				{/snippet}
			</DropdownMenu.Trigger>
			<DropdownMenu.Content
				class="w-(--bits-dropdown-menu-anchor-width) min-w-56 rounded-lg"
				side={sidebar.isMobile ? 'bottom' : 'right'}
				align="end"
				sideOffset={4}
			>
				<DropdownMenu.Label class="p-0 font-normal">
					<div class="flex items-center gap-2 px-1 py-1.5 text-start text-sm">
						<Avatar.Root class="size-8 rounded-lg">
							<Avatar.Fallback class="rounded-lg"
								>{user.username.slice(0, 2).toUpperCase()}</Avatar.Fallback
							>
						</Avatar.Root>
						<div class="grid flex-1 text-start text-sm leading-tight">
							<span class="truncate font-medium">{user.username}</span>
							<span class="truncate text-xs text-muted-foreground"
								>{user.email}</span
							>
						</div>
						<ThemeSwitcher />
					</div>
				</DropdownMenu.Label>
				<DropdownMenu.Separator />
				<DropdownMenu.Group>
					<DropdownMenu.Item>
						{#snippet child({ props })}
							<a href="/dashboard/account" {...props}>
								<UserCircleIcon />
								Account
							</a>
						{/snippet}
					</DropdownMenu.Item>
					<DropdownMenu.Item>
						{#snippet child({ props })}
							<a href="/dashboard/projects" {...props}>
								<ServerIcon />
								Projects
							</a>
						{/snippet}
					</DropdownMenu.Item>
					<DropdownMenu.Item>
						{#snippet child({ props })}
							<a href="/dashboard/settings" {...props}>
								<SettingsIcon />
								Settings
							</a>
						{/snippet}
					</DropdownMenu.Item>
					<DropdownMenu.Separator />
					<DropdownMenu.Item onclick={() => signOutMutation.mutate()}>
						<LogoutIcon />
						Logout
					</DropdownMenu.Item>
				</DropdownMenu.Group>
			</DropdownMenu.Content>
		</DropdownMenu.Root>
	</Sidebar.MenuItem>
</Sidebar.Menu>
