import { router, usePage } from '@inertiajs/react';
import { Monitor, Smartphone } from 'lucide-react';
import { useState } from 'react';

import { Heading } from '@/components/heading';
import { PasswordConfirmDialog } from '@/components/password-confirm-dialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Spinner } from '@/components/ui/spinner';
import { formatDateTime } from '@/lib/format';
import { describeUserAgent, isMobileUserAgent } from '@/lib/user-agent';

interface BrowserSession {
    id: string;
    ip_address: string | null;
    user_agent: string | null;
    last_activity: string;
}

interface Props {
    sessions: BrowserSession[];
    currentSession: string;
}

export default function Sessions({ sessions, currentSession }: Props) {
    const { hasPassword } = usePage().props.auth;

    return (
        <>
            <section className="flex flex-col gap-4">
                <Heading
                    size="section"
                    title="Browser sessions"
                    description="Devices signed in to your account. Logging one out also turns off “Remember me” on your other devices."
                />

                {sessions.length === 0 ? (
                    <Empty className="border">
                        <EmptyHeader>
                            <EmptyMedia variant="icon">
                                <Monitor />
                            </EmptyMedia>
                            <EmptyTitle>No sessions to show</EmptyTitle>
                            <EmptyDescription>Signed-in devices appear here.</EmptyDescription>
                        </EmptyHeader>
                    </Empty>
                ) : (
                    <ul className="divide-y rounded-lg border">
                        {sessions.map((session) => (
                            <SessionRow key={session.id} session={session} current={session.id === currentSession} />
                        ))}
                    </ul>
                )}
            </section>

            {hasPassword && (
                <section className="flex flex-col gap-4">
                    <Heading
                        size="section"
                        title="Other sessions"
                        description="Log out of every other browser and device, such as a computer you no longer use."
                    />
                    <div>
                        <PasswordConfirmDialog
                            trigger={<Button variant="outline">Log out other sessions</Button>}
                            title="Log out other sessions?"
                            description="Enter your password to sign out everywhere except this browser."
                            action="/settings/sessions"
                            method="delete"
                            confirmLabel="Log out other sessions"
                        />
                    </div>
                </section>
            )}
        </>
    );
}

function SessionRow({ session, current }: { session: BrowserSession; current: boolean }) {
    const [processing, setProcessing] = useState(false);
    const Icon = isMobileUserAgent(session.user_agent) ? Smartphone : Monitor;

    function logOut() {
        router.delete(`/settings/sessions/${session.id}`, {
            preserveScroll: true,
            onStart: () => setProcessing(true),
            onFinish: () => setProcessing(false),
        });
    }

    return (
        <li className="flex flex-wrap items-center justify-between gap-4 p-4">
            <div className="flex min-w-0 items-center gap-3">
                <Icon className="size-5 shrink-0 text-muted-foreground" />
                <div className="flex min-w-0 flex-col gap-1">
                    <div className="flex items-center gap-2">
                        <span className="truncate font-medium">{describeUserAgent(session.user_agent)}</span>
                        {current && <Badge variant="secondary">This device</Badge>}
                    </div>
                    <p className="text-sm text-muted-foreground">
                        {session.ip_address ?? 'Unknown IP'} ·{' '}
                        {current ? 'Active now' : `Last active ${formatDateTime(session.last_activity)}`}
                    </p>
                </div>
            </div>
            {!current && (
                <Button variant="outline" size="sm" onClick={logOut} disabled={processing}>
                    {processing && <Spinner />}
                    Log out
                </Button>
            )}
        </li>
    );
}

Sessions.layout = {
    breadcrumbs: [{ title: 'Settings', href: '/settings/profile' }, { title: 'Sessions' }],
};
