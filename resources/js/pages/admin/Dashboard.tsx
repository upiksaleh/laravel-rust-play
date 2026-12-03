import { Link } from '@inertiajs/react';

import { Heading } from '@/components/heading';
import { UserAvatar } from '@/components/user-avatar';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { formatDate } from '@/lib/format';
import type { User } from '@/types';

interface Props {
    stats: {
        total: number;
        new_this_week: number;
        unverified: number;
        admins: number;
    };
    recentUsers: User[];
}

export default function AdminDashboard({ stats, recentUsers }: Props) {
    const tiles = [
        { label: 'Total users', value: stats.total },
        { label: 'Joined in the last 7 days', value: stats.new_this_week },
        { label: 'Unverified emails', value: stats.unverified },
        { label: 'Administrators', value: stats.admins },
    ];

    return (
        <>
            <Heading title="Overview" description="A snapshot of the people using your application." />

            <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                {tiles.map((tile) => (
                    <Card key={tile.label}>
                        <CardHeader>
                            <CardDescription>{tile.label}</CardDescription>
                            <CardTitle className="text-3xl tabular-nums">{tile.value.toLocaleString()}</CardTitle>
                        </CardHeader>
                    </Card>
                ))}
            </div>

            <Card>
                <CardHeader>
                    <CardTitle>Newest users</CardTitle>
                    <CardDescription>The five most recent sign-ups.</CardDescription>
                    <CardAction>
                        <Button asChild variant="outline" size="sm">
                            <Link href="/admin/users">View all</Link>
                        </Button>
                    </CardAction>
                </CardHeader>
                <CardContent>
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>User</TableHead>
                                <TableHead>Role</TableHead>
                                <TableHead className="text-right">Joined</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {recentUsers.map((user) => (
                                <TableRow key={user.id}>
                                    <TableCell>
                                        <Link href={`/admin/users/${user.id}/edit`} className="flex items-center gap-3">
                                            <UserAvatar user={user} size="sm" />
                                            <div className="grid leading-tight">
                                                <span className="font-medium">{user.name}</span>
                                                <span className="text-xs text-muted-foreground">{user.email}</span>
                                            </div>
                                        </Link>
                                    </TableCell>
                                    <TableCell>
                                        <Badge
                                            variant={user.role === 'admin' ? 'default' : 'outline'}
                                            className="capitalize"
                                        >
                                            {user.role}
                                        </Badge>
                                    </TableCell>
                                    <TableCell className="text-right text-muted-foreground">
                                        {formatDate(user.created_at)}
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </CardContent>
            </Card>
        </>
    );
}

AdminDashboard.layout = {
    breadcrumbs: [{ title: 'Administration' }, { title: 'Overview' }],
};
