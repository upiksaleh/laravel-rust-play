import { Form } from '@inertiajs/react';

import { SocialLoginButtons } from '@/components/social-login-buttons';
import { TextField } from '@/components/text-field';
import { TextLink } from '@/components/text-link';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { Spinner } from '@/components/ui/spinner';

export default function Register({ socialProviders }: { socialProviders: string[] }) {
    return (
        <Form action="/register" method="post" resetOnError={['password', 'password_confirmation']}>
            {({ errors, processing }) => (
                <FieldGroup className="gap-5">
                    <TextField label="Name" name="name" autoComplete="name" required autoFocus error={errors.name} />
                    <TextField
                        label="Email"
                        name="email"
                        type="email"
                        autoComplete="email"
                        required
                        error={errors.email}
                    />
                    <TextField
                        label="Password"
                        name="password"
                        type="password"
                        autoComplete="new-password"
                        required
                        error={errors.password}
                        description="At least 8 characters."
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
                        Create account
                    </Button>
                    <SocialLoginButtons providers={socialProviders} />
                    <p className="text-center text-sm text-muted-foreground">
                        Already have an account? <TextLink href="/login">Log in</TextLink>
                    </p>
                </FieldGroup>
            )}
        </Form>
    );
}

Register.layout = {
    title: 'Create an account',
    description: 'Enter your details below to get started.',
};
