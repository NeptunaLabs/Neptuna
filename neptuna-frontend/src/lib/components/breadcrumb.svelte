<script lang="ts" module>
import type { Component, ComponentProps } from 'svelte';

// biome-ignore lint/suspicious/noExplicitAny: idk weird generics
export type BreadcrumbLinkItem<C extends Component<any> = Component<any>> = {
	label?: string;
	href?: string;
	component?: {
		component: C;
		props: ComponentProps<C>;
	};
};

export type BreadcrumbList = BreadcrumbLinkItem[];
</script>

<script lang="ts">
import * as Breadcrumb from '#lib/components/ui/breadcrumb/index.ts';

const { items }: { items: BreadcrumbList } = $props();
</script>

<Breadcrumb.Root>
	<Breadcrumb.List>
		{#each items as item, i}
			<Breadcrumb.Item>
				{#if item.component}
					<item.component.component {...item.component.props} />
				{:else}
					<Breadcrumb.Link href={item.href}>{item.label}</Breadcrumb.Link>
				{/if}
			</Breadcrumb.Item>

			{#if i < items.length - 1}
				<Breadcrumb.Separator />
			{/if}
		{/each}
	</Breadcrumb.List>
</Breadcrumb.Root>
