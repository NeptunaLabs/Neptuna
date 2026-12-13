<script lang="ts">
import type { User } from '#lib/api/generated/schemas/index.ts';
import * as Sidebar from '#lib/components/ui/sidebar/index.ts';
import AppSidebarHeader from './app-sidebar-header.svelte';
import AppSidebarMain from './app-sidebar-main.svelte';
import AppSidebarSecondary from './app-sidebar-secondary.svelte';
import AppSidebarUser from './app-sidebar-user.svelte';

const {
	user,
}: {
	user: User;
} = $props();
</script>

<Sidebar.Root variant="inset" collapsible="offcanvas">
	<Sidebar.Header>
		<AppSidebarHeader />
	</Sidebar.Header>
	<Sidebar.Content>
		<AppSidebarMain />
		<AppSidebarSecondary />
	</Sidebar.Content>
	<Sidebar.Footer>
		<AppSidebarUser {user} />
	</Sidebar.Footer>
</Sidebar.Root>
