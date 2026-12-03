import { Link } from '@inertiajs/react';
import { History, X } from 'lucide-react';

import { Heading } from '@/components/heading';
import { PaginationLinks } from '@/components/pagination-links';
import { UserAvatar } from '@/components/user-avatar';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { activityLabels } from '@/lib/activity';
import { formatDateTime } from '@/lib/format';
import { describeUserAgent } from '@/lib/user-agent';
import type { Activity, Paginator, User } from '@/types';

interface Props {
    activities: Paginator<Activity>;
    subject: User | null;
}

export default function AdminActivity({ activities, subject }: Props) {
    return (
        <>
            <Heading
                title="Activity"
                description={
                    subject
                        ? `Logins and security changes for ${subject.name}.`
                        : 'Logins and security changes across every account.'
                }
            >
                {subject && (
                    <Button asChild variant="outline">
                        <Link href="/admin/activity">
                            <X data-icon="inline-start" />
                            Show everyone
                        </Link>
                    </Button>
                )}
            </Heading>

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
                <div className="overflow-hidden rounded-lg border">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Event</TableHead>
                                <TableHead>User</TableHead>
                                <TableHead className="hidden md:table-cell">By</TableHead>
                                <TableHead className="hidden lg:table-cell">Device</TableHead>
                                <TableHead className="hidden sm:table-cell">Time</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {activities.data.map((activity) => (
                                <TableRow key={activity.id}>
                                    <TableCell>
                                        <div className="flex items-center gap-2">
                                            <span className="font-medium">{activityLabels[activity.event]}</span>
                                            {activity.event === 'login_failed' && (
                                                <Badge variant="destructive">Failed</Badge>
                                            )}
                                        </div>
                                        <span className="text-xs text-muted-foreground sm:hidden">
                                            {formatDateTime(activity.created_at)}
                                        </span>
                                    </TableCell>
                                    <TableCell>
                                        {activity.user && (
                                            <Link
                                                href={`/admin/activity?user=${activity.user.id}`}
                                                className="flex items-center gap-2 hover:underline"
                                            >
                                                <UserAvatar user={activity.user} size="sm" />
                                                <span>{activity.user.name}</span>
                                            </Link>
                                        )}
                                    </TableCell>
                                    <TableCell className="hidden text-muted-foreground md:table-cell">
                                        {activity.causer?.name ?? '—'}
                                    </TableCell>
                                    <TableCell className="hidden text-muted-foreground lg:table-cell">
                                        <div className="grid leading-tight">
                                            <span>{describeUserAgent(activity.user_agent)}</span>
                                            <span className="text-xs">{activity.ip_address ?? 'Unknown IP'}</span>
                                        </div>
                                    </TableCell>
                                    <TableCell className="hidden text-muted-foreground sm:table-cell">
                                        {formatDateTime(activity.created_at)}
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </div>
            )}

            {activities.total > 0 && (
                <div className="flex flex-col items-center justify-between gap-3 sm:flex-row">
                    <p className="text-sm text-muted-foreground">
                        Showing {activities.from}–{activities.to} of {activities.total.toLocaleString()}
                    </p>
                    <PaginationLinks paginator={activities} />
                </div>
            )}
        </>
    );
}

AdminActivity.layout = {
    breadcrumbs: [{ title: 'Administration' }, { title: 'Activity' }],
};
