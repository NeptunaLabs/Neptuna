import type { BreadcrumbList } from '#lib/components/breadcrumb.svelte';

export function load() {
    return {
        breadcrumb: [
            {
                label: 'Home',
                href: '/dashboard/home',
            },
        ] satisfies BreadcrumbList,
    };
}
