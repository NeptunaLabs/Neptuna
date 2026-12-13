import HomeIcon from '@lucide/svelte/icons/home';

export const sidebarItems = [
    {
        label: 'Overview',
        items: [
            {
                icon: HomeIcon,
                label: 'Home',
                href: '/dashboard/home',
            },
        ],
    },
];
