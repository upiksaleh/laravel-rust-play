import { Heading } from '@/components/heading';
import { UserForm } from '@/components/user-form';

export default function CreateUser() {
    return (
        <div className="flex max-w-2xl flex-col gap-6">
            <Heading title="New user" description="The user can log in with this email and password right away." />
            <UserForm />
        </div>
    );
}

CreateUser.layout = {
    breadcrumbs: [{ title: 'Administration' }, { title: 'Users', href: '/admin/users' }, { title: 'New user' }],
};
