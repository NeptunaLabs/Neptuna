<script lang="ts">
import * as Sidebar from '#lib/components/ui/sidebar/index.ts';
import Breadcrumb, { type BreadcrumbList } from './breadcrumb.svelte';
import Separator from './ui/separator/separator.svelte';

const { breadcrumbItems }: { breadcrumbItems: BreadcrumbList } = $props();
</script>

<div class="flex h-12 shrink-0 items-center gap-2 border-b">
	<div class="flex items-center w-full gap-2 px-4">
		<Sidebar.Trigger />
		<Separator
			orientation="vertical"
			class="mx-2 data-vertical:h-4 data-vertical:self-auto"
		/>
		<Breadcrumb items={breadcrumbItems} />
	</div>
</div>
