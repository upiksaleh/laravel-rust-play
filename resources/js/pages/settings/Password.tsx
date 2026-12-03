import { Form, usePage } from '@inertiajs/react';

import { Heading } from '@/components/heading';
import { TextField } from '@/components/text-field';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { Spinner } from '@/components/ui/spinner';

export default function Password() {
    const { hasPassword } = usePage().props.auth;

    return (
        <section className="flex flex-col gap-6">
            {hasPassword ? (
                <Heading
                    size="section"
                    title="Password"
                    description="Use a long, unique password. Changing it logs you out everywhere else."
                />
            ) : (
                <Heading
                    size="section"
                    title="Set a password"
                    description="You signed up with another account. Set a password to also log in with your email."
                />
            )}

            <Form
                action="/settings/password"
                method={hasPassword ? 'put' : 'post'}
                options={{ preserveScroll: true }}
                resetOnSuccess
                resetOnError
            >
                {({ errors, processing }) => (
                    <FieldGroup className="gap-5">
                        {hasPassword && (
                            <TextField
                                label="Current password"
                                name="current_password"
                                type="password"
                                autoComplete="current-password"
                                required
                                error={errors.current_password}
                            />
                        )}
                        <TextField
                            label="New password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password}
                        />
                        <TextField
                            label="Confirm new password"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password_confirmation}
                        />
                        <div>
                            <Button type="submit" disabled={processing}>
                                {processing && <Spinner />}
                                {hasPassword ? 'Update password' : 'Set password'}
                            </Button>
                        </div>
                    </FieldGroup>
                )}
            </Form>
        </section>
    );
}

Password.layout = {
    breadcrumbs: [{ title: 'Settings', href: '/settings/profile' }, { title: 'Password' }],
};
