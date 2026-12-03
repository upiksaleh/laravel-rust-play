import { usePage } from '@inertiajs/react';

import type { User } from '@/types';

export function useUser(): User {
    const { user } = usePage().props.auth;

    if (!user) {
        throw new Error('useUser() was called on a page without a logged-in user.');
    }

    return user;
}
