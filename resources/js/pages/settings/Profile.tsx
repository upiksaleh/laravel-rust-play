import { Form, Link, router, usePage } from '@inertiajs/react';

import { Heading } from '@/components/heading';
import { PasswordConfirmDialog } from '@/components/password-confirm-dialog';
import { TextField } from '@/components/text-field';
import { TextLink } from '@/components/text-link';
import { Button } from '@/components/ui/button';
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import { UserAvatar } from '@/components/user-avatar';
import { useUser } from '@/hooks/use-user';

export default function Profile() {
    const user = useUser();
    const { status, auth } = usePage().props;

    return (
        <>
            <section className="flex flex-col gap-6">
                <Heading size="section" title="Avatar" description="Shown next to your name across the app." />

                <div className="flex items-start gap-4">
                    <UserAvatar user={user} className="size-16" />

                    <Form
                        action="/settings/avatar"
                        method="put"
                        options={{ preserveScroll: true }}
                        resetOnSuccess
                        className="flex-1"
                    >
                        {({ errors, processing, submit }) => (
                            <Field data-invalid={errors.avatar ? true : undefined}>
                                <FieldLabel htmlFor="avatar">Upload a new avatar</FieldLabel>
                                <Input
                                    id="avatar"
                                    name="avatar"
                                    type="file"
                                    accept="image/jpeg,image/png,image/gif,image/bmp,image/webp"
                                    disabled={processing}
                                    aria-invalid={errors.avatar ? true : undefined}
                                    onChange={() => submit()}
                                />
                                <FieldDescription>JPEG, PNG, GIF, BMP, or WebP, up to 2 MB.</FieldDescription>
                                <FieldError>{errors.avatar}</FieldError>
                            </Field>
                        )}
                    </Form>
                </div>

                {user.avatar_url && (
                    <div>
                        <Button
                            variant="outline"
                            onClick={() => router.delete('/settings/avatar', { preserveScroll: true })}
                        >
                            Remove avatar
                        </Button>
                    </div>
                )}
            </section>

            <section className="flex flex-col gap-6">
                <Heading size="section" title="Profile" description="Update your name and email address." />

                <Form action="/settings/profile" method="patch" options={{ preserveScroll: true }}>
                    {({ errors, processing }) => (
                        <FieldGroup className="gap-5">
                            <TextField
                                label="Name"
                                name="name"
                                defaultValue={user.name}
                                autoComplete="name"
                                required
                                error={errors.name}
                            />
                            <TextField
                                label="Email"
                                name="email"
                                type="email"
                                defaultValue={user.email}
                                autoComplete="username"
                                required
                                error={errors.email}
                                description="Changing your email address asks you to verify the new one."
                            />
                            <div>
                                <Button type="submit" disabled={processing}>
                                    {processing && <Spinner />}
                                    Save
                                </Button>
                            </div>
                        </FieldGroup>
                    )}
                </Form>

                {!user.email_verified_at && (
                    <p className="text-sm text-muted-foreground">
                        Your email address isn't verified.{' '}
                        <Link
                            href="/verify-email"
                            method="post"
                            as="button"
                            preserveScroll
                            className="text-foreground underline underline-offset-4"
                        >
                            Send a new verification link.
                        </Link>
                        {status && <span className="mt-2 block text-foreground">{status}</span>}
                    </p>
                )}
            </section>

            <section className="flex flex-col gap-4 rounded-lg border border-destructive/30 p-4">
                <Heading
                    size="section"
                    title="Delete account"
                    description="This permanently removes your account and everything tied to it."
                />
                {auth.hasPassword ? (
                    <div>
                        <PasswordConfirmDialog
                            trigger={<Button variant="destructive">Delete account</Button>}
                            title="Delete your account?"
                            description="This can't be undone. Enter your password to confirm."
                            action="/settings/profile"
                            method="delete"
                            confirmLabel="Delete account"
                            destructive
                        />
                    </div>
                ) : (
                    <p className="text-sm text-muted-foreground">
                        <TextLink href="/settings/password">Set a password</TextLink> before you delete your account.
                    </p>
                )}
            </section>
        </>
    );
}

Profile.layout = {
    breadcrumbs: [{ title: 'Settings', href: '/settings/profile' }, { title: 'Profile' }],
};
