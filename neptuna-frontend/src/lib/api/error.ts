import type { ApiResponseError } from './generated/schemas';

const FALLBACK_MESSAGE = 'Something went wrong, please try again.';

export type ApiError = globalThis.Error & {
    info?: ApiResponseError;
    status?: number;
};

export function apiErrorMessage(error: unknown): string {
    const info = (error as ApiError | undefined)?.info;

    if (!info) return FALLBACK_MESSAGE;

    const message = info.message ?? FALLBACK_MESSAGE;

    return info.errorId ? `${message} (${info.errorId})` : message;
}
