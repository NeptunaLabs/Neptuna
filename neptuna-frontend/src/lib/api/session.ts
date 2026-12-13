import { redirect } from '@sveltejs/kit';
import { getAuthMeQueryOptions } from '#lib/api/generated/auth/auth.ts';
import { queryClient } from '#lib/query.ts';
import type { User } from './generated/schemas';

const SIGN_IN = '/auth/sign-in';
const DASHBOARD = '/dashboard';

export async function getCurrentUser(
    fetch: typeof globalThis.fetch,
): Promise<User | null> {
    const response = await queryClient
        .query(getAuthMeQueryOptions({ fetcher: fetch }))
        .catch(() => null);

    return response?.data ?? null;
}

export async function requireUser(
    fetch: typeof globalThis.fetch,
): Promise<User> {
    const user = await getCurrentUser(fetch);

    if (!user) redirect(302, SIGN_IN);

    return user;
}

export async function requireGuest(
    fetch: typeof globalThis.fetch,
): Promise<void> {
    if (await getCurrentUser(fetch)) redirect(302, DASHBOARD);
}

export async function redirectToLanding(
    fetch: typeof globalThis.fetch,
): Promise<never> {
    redirect(302, (await getCurrentUser(fetch)) ? DASHBOARD : SIGN_IN);
}
