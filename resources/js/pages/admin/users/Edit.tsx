import { Link, router } from '@inertiajs/react';
import { History, UserRoundCog } from 'lucide-react';
import { useState } from 'react';

import { Heading } from '@/components/heading';
import { DeleteUserDialog } from '@/components/delete-user-dialog';
import { UserForm } from '@/components/user-form';
import {
    AlertDialog,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { formatDate } from '@/lib/format';
import type { User } from '@/types';

interface Props {
    user: User;
    canDelete: boolean;
    canSuspend: boolean;
    canImpersonate: boolean;
}

export default function EditUser({ user, canDelete, canSuspend, canImpersonate }: Props) {
    return (
        <div className="flex max-w-2xl flex-col gap-10">
            <div className="flex flex-col gap-6">
                <Heading title={user.name} description={`Joined ${formatDate(user.created_at)}`}>
                    <div className="flex flex-wrap items-center gap-2">
                        {user.suspended_at && <Badge variant="destructive">Suspended</Badge>}
                        <Badge variant={user.email_verified_at ? 'secondary' : 'destructive'}>
                            {user.email_verified_at ? 'Email verified' : 'Email unverified'}
                        </Badge>
                    </div>
                </Heading>
                <div className="flex flex-wrap gap-2">
                    <Button asChild variant="outline" size="sm">
                        <Link href={`/admin/activity?user=${user.id}`}>
                            <History data-icon="inline-start" />
                            View activity
                        </Link>
                    </Button>
                    {canImpersonate && (
                        <Button asChild variant="outline" size="sm">
                            <Link href={`/admin/users/${user.id}/impersonation`} method="post" as="button">
                                <UserRoundCog data-icon="inline-start" />
                                Impersonate
                            </Link>
                        </Button>
                    )}
                </div>
                <UserForm user={user} />
            </div>

            {canSuspend && <Suspension user={user} />}

            {canDelete && (
                <section className="flex flex-col gap-4 rounded-lg border border-destructive/30 p-4">
                    <Heading
                        size="section"
                        title="Delete user"
                        description="This permanently removes the account. It can't be undone."
                    />
                    <div>
                        <DeleteUserDialog user={user} trigger={<Button variant="destructive">Delete user</Button>} />
                    </div>
                </section>
            )}
        </div>
    );
}

function Suspension({ user }: { user: User }) {
    const [open, setOpen] = useState(false);
    const [processing, setProcessing] = useState(false);
    const url = `/admin/users/${user.id}/suspension`;
    const options = {
        preserveScroll: true,
        onStart: () => setProcessing(true),
        onFinish: () => setProcessing(false),
        onSuccess: () => setOpen(false),
    };

    if (user.suspended_at) {
        return (
            <section className="flex flex-col gap-4 rounded-lg border p-4">
                <Heading
                    size="section"
                    title="Suspended"
                    description={`Suspended on ${formatDate(user.suspended_at)}. They can't log in or use their API tokens.`}
                />
                <div>
                    <Button variant="outline" onClick={() => router.delete(url, options)} disabled={processing}>
                        {processing && <Spinner />}
                        Unsuspend user
                    </Button>
                </div>
            </section>
        );
    }

    return (
        <section className="flex flex-col gap-4 rounded-lg border border-destructive/30 p-4">
            <Heading
                size="section"
                title="Suspend user"
                description="Block this account without deleting it. You can lift the suspension at any time."
            />
            <div>
                <AlertDialog open={open} onOpenChange={setOpen}>
                    <AlertDialogTrigger asChild>
                        <Button variant="destructive">Suspend user</Button>
                    </AlertDialogTrigger>
                    <AlertDialogContent>
                        <AlertDialogHeader>
                            <AlertDialogTitle>Suspend {user.name}?</AlertDialogTitle>
                            <AlertDialogDescription>
                                {user.email} is logged out everywhere and can't log in or use their API tokens until you
                                unsuspend them.
                            </AlertDialogDescription>
                        </AlertDialogHeader>
                        <AlertDialogFooter>
                            <AlertDialogCancel>Cancel</AlertDialogCancel>
                            <Button
                                variant="destructive"
                                onClick={() => router.post(url, {}, options)}
                                disabled={processing}
                            >
                                {processing && <Spinner />}
                                Suspend user
                            </Button>
                        </AlertDialogFooter>
                    </AlertDialogContent>
                </AlertDialog>
            </div>
        </section>
    );
}

EditUser.layout = ({ user }: Props) => ({
    breadcrumbs: [{ title: 'Administration' }, { title: 'Users', href: '/admin/users' }, { title: user.name }],
});
