export type Role = 'admin' | 'member';

export interface User {
    id: number;
    name: string;
    email: string;
    email_verified_at: string | null;
    role: Role;
    two_factor_confirmed_at: string | null;
    provider: string | null;
    avatar_url: string | null;
    created_at: string;
    updated_at: string;
}

export interface Crumb {
    title: string;
    href?: string;
}

export interface PageLink {
    url: string | null;
    label: string;
    page?: number;
    active: boolean;
}

export interface Paginator<T> {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    from: number | null;
    to: number | null;
    links: PageLink[];
    prev_page_url: string | null;
    next_page_url: string | null;
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            name: string;
            auth: {
                user: User | null;
                hasPassword: boolean;
                can: { manageUsers: boolean };
            };
            features: { twoFactor: boolean };
            status: string | null;
            sidebarOpen: boolean;
        };
        flashDataType: {
            toast?: string;
            recoveryCodes?: string[];
            apiToken?: string;
        };
    }
}
