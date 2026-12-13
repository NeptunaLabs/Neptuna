import { redirectToLanding } from '#lib/api/session.js';

export async function load({ fetch }) {
    await redirectToLanding(fetch);
}
