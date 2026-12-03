import { Form } from '@inertiajs/react';

import { TextField } from '@/components/text-field';
import { TextLink } from '@/components/text-link';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { Spinner } from '@/components/ui/spinner';

export default function ForgotPassword() {
    return (
        <Form action="/forgot-password" method="post">
            {({ errors, processing }) => (
                <FieldGroup className="gap-5">
                    <TextField
                        label="Email"
                        name="email"
                        type="email"
                        autoComplete="email"
                        required
                        autoFocus
                        error={errors.email}
                    />
                    <Button type="submit" disabled={processing}>
                        {processing && <Spinner />}
                        Email reset link
                    </Button>
                    <p className="text-center text-sm text-muted-foreground">
                        Remembered it? <TextLink href="/login">Back to log in</TextLink>
                    </p>
                </FieldGroup>
            )}
        </Form>
    );
}

ForgotPassword.layout = {
    title: 'Forgot your password?',
    description: "Enter your email and we'll send you a link to choose a new one.",
};
