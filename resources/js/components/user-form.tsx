import { Form, Link } from '@inertiajs/react';

import { TextField } from '@/components/text-field';
import { Button } from '@/components/ui/button';
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldSeparator } from '@/components/ui/field';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Spinner } from '@/components/ui/spinner';
import type { User } from '@/types';

interface Props {
    user?: User;
}

export function UserForm({ user }: Props) {
    const editing = user !== undefined;

    return (
        <Form
            action={editing ? `/admin/users/${user.id}` : '/admin/users'}
            method={editing ? 'put' : 'post'}
            resetOnError={['password', 'password_confirmation']}
        >
            {({ errors, processing }) => (
                <FieldGroup className="gap-5">
                    <TextField label="Name" name="name" defaultValue={user?.name} required error={errors.name} />
                    <TextField
                        label="Email"
                        name="email"
                        type="email"
                        defaultValue={user?.email}
                        required
                        error={errors.email}
                        description={editing ? 'Changing the email address marks it as unverified.' : undefined}
                    />
                    <Field data-invalid={errors.role ? true : undefined}>
                        <FieldLabel htmlFor="role">Role</FieldLabel>
                        <Select name="role" defaultValue={user?.role ?? 'member'}>
                            <SelectTrigger id="role" className="w-full" aria-invalid={errors.role ? true : undefined}>
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectItem value="member">Member</SelectItem>
                                <SelectItem value="admin">Administrator</SelectItem>
                            </SelectContent>
                        </Select>
                        <FieldDescription>Administrators can manage every user.</FieldDescription>
                        <FieldError>{errors.role}</FieldError>
                    </Field>

                    <FieldSeparator />

                    <TextField
                        label={editing ? 'New password' : 'Password'}
                        name="password"
                        type="password"
                        autoComplete="new-password"
                        required={!editing}
                        error={errors.password}
                        description={editing ? 'Leave blank to keep the current password.' : 'At least 8 characters.'}
                    />
                    <TextField
                        label="Confirm password"
                        name="password_confirmation"
                        type="password"
                        autoComplete="new-password"
                        required={!editing}
                        error={errors.password_confirmation}
                    />

                    <div className="flex gap-2">
                        <Button type="submit" disabled={processing}>
                            {processing && <Spinner />}
                            {editing ? 'Save changes' : 'Create user'}
                        </Button>
                        <Button asChild variant="ghost">
                            <Link href="/admin/users">Cancel</Link>
                        </Button>
                    </div>
                </FieldGroup>
            )}
        </Form>
    );
}
