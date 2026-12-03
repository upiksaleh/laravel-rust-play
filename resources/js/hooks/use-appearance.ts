import { useCallback, useSyncExternalStore } from 'react';

export type Appearance = 'light' | 'dark' | 'system';

const storageKey = 'appearance';
const listeners = new Set<() => void>();

export function isAppearance(value: string): value is Appearance {
    return value === 'light' || value === 'dark' || value === 'system';
}

export function initializeAppearance() {
    if (typeof window === 'undefined') {
        return;
    }

    applyAppearance(storedAppearance());

    prefersDark().addEventListener('change', () => applyAppearance(storedAppearance()));
}

export function useAppearance() {
    const appearance = useSyncExternalStore(subscribe, storedAppearance, () => 'system' as const);

    const updateAppearance = useCallback((value: Appearance) => {
        if (value === 'system') {
            localStorage.removeItem(storageKey);
        } else {
            localStorage.setItem(storageKey, value);
        }

        applyAppearance(value);
        listeners.forEach((listener) => listener());
    }, []);

    return { appearance, updateAppearance };
}

function storedAppearance(): Appearance {
    const value = localStorage.getItem(storageKey);

    return value === 'light' || value === 'dark' ? value : 'system';
}

function applyAppearance(appearance: Appearance) {
    const dark = appearance === 'dark' || (appearance === 'system' && prefersDark().matches);

    document.documentElement.classList.toggle('dark', dark);
    document.documentElement.style.colorScheme = dark ? 'dark' : 'light';
}

function prefersDark() {
    return window.matchMedia('(prefers-color-scheme: dark)');
}

function subscribe(listener: () => void) {
    listeners.add(listener);

    return () => {
        listeners.delete(listener);
    };
}
