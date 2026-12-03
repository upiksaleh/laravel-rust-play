import { Link, usePage } from '@inertiajs/react';
import { ArrowRight } from 'lucide-react';

import { Heading } from '@/components/heading';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardAction, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { useUser } from '@/hooks/use-user';
import { formatDate } from '@/lib/format';

export default function Dashboard() {
    const user = useUser();
    const { auth } = usePage().props;
    const firstName = user.name.split(' ')[0];

    return (
        <>
            <Heading title={`Welcome back, ${firstName}`} description="Here's where your account stands." />

            <div className="grid gap-4 md:grid-cols-3">
                <Card>
                    <CardHeader>
                        <CardDescription>Email</CardDescription>
                        <CardTitle className="truncate text-base">{user.email}</CardTitle>
                        <CardAction>
                            <Badge variant={user.email_verified_at ? 'secondary' : 'destructive'}>
                                {user.email_verified_at ? 'Verified' : 'Unverified'}
                            </Badge>
                        </CardAction>
                    </CardHeader>
                    <CardFooter>
                        <CardLink href="/settings/profile">Edit profile</CardLink>
                    </CardFooter>
                </Card>

                <Card>
                    <CardHeader>
                        <CardDescription>Member since</CardDescription>
                        <CardTitle className="text-base">{formatDate(user.created_at)}</CardTitle>
                        <CardAction>
                            <Badge variant="outline" className="capitalize">
                                {user.role}
                            </Badge>
                        </CardAction>
                    </CardHeader>
                    <CardFooter>
                        <CardLink href="/settings/password">Security settings</CardLink>
                    </CardFooter>
                </Card>

                {auth.can.manageUsers && (
                    <Card>
                        <CardHeader>
                            <CardDescription>Administration</CardDescription>
                            <CardTitle className="text-base">Manage users and roles</CardTitle>
                        </CardHeader>
                        <CardFooter>
                            <CardLink href="/admin">Open admin</CardLink>
                        </CardFooter>
                    </Card>
                )}
            </div>
        </>
    );
}

function CardLink({ href, children }: { href: string; children: string }) {
    return (
        <Button asChild variant="link" className="h-auto px-0">
            <Link href={href}>
                {children}
                <ArrowRight data-icon="inline-end" />
            </Link>
        </Button>
    );
}

Dashboard.layout = {
    breadcrumbs: [{ title: 'Dashboard' }],
};
