import { requireGuest } from '#lib/api/session.js';

export async function load({ fetch }) {
    await requireGuest(fetch);
}
