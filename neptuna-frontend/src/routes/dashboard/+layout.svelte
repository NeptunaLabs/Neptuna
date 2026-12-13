<script lang="ts">
import AppHeader from '#lib/components/app-header.svelte';
import { createOrganizationContext } from '#lib/components/organizations/context.js';
import AppSidebar from '#lib/components/sidebar/app-sidebar.svelte';
import * as Sidebar from '#lib/components/ui/sidebar/index.js';
import { goto } from '$app/navigation';
import { page } from '$app/state';

const { children, data } = $props();

// svelte-ignore state_referenced_locally
let organization = $state(data.systemOrganization);

createOrganizationContext({
	get() {
		return organization;
	},
	async set(org) {
		organization = org;

		await goto('/dashboard/home');
	},
});
</script>

<Sidebar.Provider style="--sidebar-width: calc(var(--spacing) * 72);">
	<AppSidebar user={data.user} />
	<Sidebar.Inset>
		<AppHeader breadcrumbItems={page.data.breadcrumb ?? []} />
		<main class="flex flex-1 flex-col p-4">
			{@render children?.()}
		</main>
	</Sidebar.Inset>
</Sidebar.Provider>
