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
                label: 'Access Control',
                href: '/dashboard/access-control',
            },
        ] satisfies BreadcrumbList,
    };
}
