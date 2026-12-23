import type { BreadcrumbList } from '#lib/components/breadcrumb.svelte';
import OrganizationsBreadcrumbDropdown from '#lib/components/organizations/organizations-breadcrumb-dropdown.svelte';

export function load() {
    return {
        breadcrumb: [
            {
                component: {
                    component: OrganizationsBreadcrumbDropdown,
                    props: {},
                },
            },
            {
                label: 'API',
                href: '/dashboard/api',
            },
        ] satisfies BreadcrumbList,
    };
}
