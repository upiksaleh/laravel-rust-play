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
    suspended_at: string | null;
    created_at: string;
    updated_at: string;
}

export type ActivityEvent =
    | 'logged_in'
    | 'login_failed'
    | 'logged_out'
    | 'password_changed'
    | 'two_factor_enabled'
    | 'two_factor_disabled'
    | 'api_token_created'
    | 'api_token_deleted'
    | 'session_revoked'
    | 'other_sessions_logged_out'
    | 'suspended'
    | 'unsuspended'
    | 'impersonation_started'
    | 'impersonation_ended';

export interface Activity {
    id: number;
    user_id: number;
    causer_id: number | null;
    event: ActivityEvent;
    ip_address: string | null;
    user_agent: string | null;
    created_at: string;
    user?: User;
    causer?: User | null;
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
                impersonating: boolean;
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
