import { History } from 'lucide-react';

import { Heading } from '@/components/heading';
import { PaginationLinks } from '@/components/pagination-links';
import { Badge } from '@/components/ui/badge';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { activityLabels } from '@/lib/activity';
import { formatDateTime } from '@/lib/format';
import { describeUserAgent } from '@/lib/user-agent';
import type { Activity as ActivityEntry, Paginator } from '@/types';

export default function Activity({ activities }: { activities: Paginator<ActivityEntry> }) {
    return (
        <section className="flex flex-col gap-4">
            <Heading
                size="section"
                title="Security activity"
                description="Logins and security changes on your account. Report anything you don't recognize."
            />

            {activities.data.length === 0 ? (
                <Empty className="border">
                    <EmptyHeader>
                        <EmptyMedia variant="icon">
                            <History />
                        </EmptyMedia>
                        <EmptyTitle>No activity yet</EmptyTitle>
                        <EmptyDescription>Logins and security changes appear here.</EmptyDescription>
                    </EmptyHeader>
                </Empty>
            ) : (
                <ul className="divide-y rounded-lg border">
                    {activities.data.map((activity) => (
                        <li key={activity.id} className="flex flex-col gap-1 p-4">
                            <div className="flex items-center gap-2">
                                <span className="font-medium">{activityLabels[activity.event]}</span>
                                {activity.event === 'login_failed' && <Badge variant="destructive">Failed</Badge>}
                            </div>
                            <p className="text-sm text-muted-foreground">
                                {formatDateTime(activity.created_at)} · {describeUserAgent(activity.user_agent)} ·{' '}
                                {activity.ip_address ?? 'Unknown IP'}
                            </p>
                        </li>
                    ))}
                </ul>
            )}

            <PaginationLinks paginator={activities} />
        </section>
    );
}

Activity.layout = {
    breadcrumbs: [{ title: 'Settings', href: '/settings/profile' }, { title: 'Activity' }],
};
