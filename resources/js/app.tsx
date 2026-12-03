import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { initializeAppearance } from '@/hooks/use-appearance';
import AppLayout from '@/layouts/app-layout';
import AuthLayout from '@/layouts/auth-layout';
import SettingsLayout from '@/layouts/settings-layout';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: 'var(--primary)',
    },
    layout: (name) => {
        if (name === 'Welcome' || name === 'Error') {
            return null;
        }

        if (name.startsWith('auth/')) {
            return AuthLayout;
        }

        if (name.startsWith('settings/')) {
            return [AppLayout, SettingsLayout];
        }

        return AppLayout;
    },
});

initializeAppearance();

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
