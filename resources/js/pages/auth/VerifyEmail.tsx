import { Form, Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';

export default function VerifyEmail({ email }: { email: string }) {
    return (
        <div className="flex flex-col gap-6">
            <p className="text-center text-sm text-muted-foreground">
                We sent a verification link to <span className="font-medium text-foreground">{email}</span>. Open it to
                finish setting up your account.
            </p>
            <Form action="/verify-email" method="post">
                {({ processing }) => (
                    <Button type="submit" variant="secondary" className="w-full" disabled={processing}>
                        {processing && <Spinner />}
                        Resend verification email
                    </Button>
                )}
            </Form>
            <Button asChild variant="link" className="self-center">
                <Link href="/logout" method="post" as="button">
                    Log out
                </Link>
            </Button>
        </div>
    );
}

VerifyEmail.layout = {
    title: 'Verify your email',
};
