import { QueryClient } from '@tanstack/svelte-query';
import type { ApiError } from '#lib/api/error.js';

export const queryClient = new QueryClient({
    defaultOptions: {
        queries: {
            staleTime: 30_000,
            retry: (failureCount, error) => {
                const status = (error as ApiError).status;

                if (status && status < 500) return false;

                return failureCount < 2;
            },
        },
        mutations: {
            retry: false,
        },
    },
});
