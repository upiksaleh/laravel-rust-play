import type { ActivityEvent } from '@/types';

export const activityLabels: Record<ActivityEvent, string> = {
    logged_in: 'Logged in',
    login_failed: 'Failed login attempt',
    logged_out: 'Logged out',
    password_changed: 'Password changed',
    two_factor_enabled: 'Two-factor authentication turned on',
    two_factor_disabled: 'Two-factor authentication turned off',
    api_token_created: 'API token created',
    api_token_deleted: 'API token deleted',
    session_revoked: 'Another device logged out',
    other_sessions_logged_out: 'All other devices logged out',
    suspended: 'Account suspended',
    unsuspended: 'Account unsuspended',
    impersonation_started: 'Impersonation started',
    impersonation_ended: 'Impersonation ended',
};
