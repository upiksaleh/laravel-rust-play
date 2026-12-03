import { Heading } from '@/components/heading';
import { DeleteUserDialog } from '@/components/delete-user-dialog';
import { UserForm } from '@/components/user-form';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { formatDate } from '@/lib/format';
import type { User } from '@/types';

interface Props {
    user: User;
    canDelete: boolean;
}

export default function EditUser({ user, canDelete }: Props) {
    return (
        <div className="flex max-w-2xl flex-col gap-10">
            <div className="flex flex-col gap-6">
                <Heading title={user.name} description={`Joined ${formatDate(user.created_at)}`}>
                    <Badge variant={user.email_verified_at ? 'secondary' : 'destructive'}>
                        {user.email_verified_at ? 'Email verified' : 'Email unverified'}
                    </Badge>
                </Heading>
                <UserForm user={user} />
            </div>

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

EditUser.layout = ({ user }: Props) => ({
    breadcrumbs: [{ title: 'Administration' }, { title: 'Users', href: '/admin/users' }, { title: user.name }],
});
