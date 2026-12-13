import { redirect } from '@sveltejs/kit';

export async function load({ parent }) {
    const data = await parent();

    return redirect(302, `/dashboard/${data.systemOrganization.id}/home`);
}
