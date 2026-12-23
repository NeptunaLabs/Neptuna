import HomeIcon from '@lucide/svelte/icons/home';
import KeyIcon from '@lucide/svelte/icons/key';
import KeyRoundIcon from '@lucide/svelte/icons/key-round';
import UserIcon from '@lucide/svelte/icons/user-round';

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
    {
        label: 'Administration',
        items: [
            {
                icon: KeyIcon,
                label: 'API',
                href: '/dashboard/api',
            },
            {
                icon: UserIcon,
                label: 'Users',
                href: '/dashboard/users',
            },
            {
                icon: KeyRoundIcon,
                label: 'Access Control',
                href: '/dashboard/access-control',
            },
        ],
    },
];
