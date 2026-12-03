import { Form } from '@inertiajs/react';

import { TextField } from '@/components/text-field';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { Spinner } from '@/components/ui/spinner';

interface Props {
    token: string;
    email: string;
}

export default function ResetPassword({ token, email }: Props) {
    return (
        <Form action="/reset-password" method="post" resetOnError={['password', 'password_confirmation']}>
            {({ errors, processing }) => (
                <FieldGroup className="gap-5">
                    <input type="hidden" name="token" value={token} />
                    <TextField
                        label="Email"
                        name="email"
                        type="email"
                        autoComplete="username"
                        defaultValue={email}
                        readOnly
                        error={errors.email}
                    />
                    <TextField
                        label="New password"
                        name="password"
                        type="password"
                        autoComplete="new-password"
                        required
                        autoFocus
                        error={errors.password}
                    />
                    <TextField
                        label="Confirm password"
                        name="password_confirmation"
                        type="password"
                        autoComplete="new-password"
                        required
                        error={errors.password_confirmation}
                    />
                    <Button type="submit" disabled={processing}>
                        {processing && <Spinner />}
                        Reset password
                    </Button>
                </FieldGroup>
            )}
        </Form>
    );
}

ResetPassword.layout = {
    title: 'Choose a new password',
};
