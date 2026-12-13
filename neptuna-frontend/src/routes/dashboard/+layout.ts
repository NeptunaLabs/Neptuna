import { error } from '@sveltejs/kit';
import { getOrganizationsGetSystemQueryOptions } from '#lib/api/generated/index.ts';
import { requireUser } from '#lib/api/session.js';
import { queryClient } from '#lib/query.ts';

export async function load({ fetch }) {
    const user = await requireUser(fetch);

    const systemOrganization = await queryClient
        .query(
            getOrganizationsGetSystemQueryOptions({
                fetcher: fetch,
            }),
        )
        .catch(() => error(500));

    return {
        user,
        systemOrganization: systemOrganization.data,
    };
}
