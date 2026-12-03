import { Form } from '@inertiajs/react';

import { SocialLoginButtons } from '@/components/social-login-buttons';
import { TextField } from '@/components/text-field';
import { TextLink } from '@/components/text-link';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Spinner } from '@/components/ui/spinner';

export default function Login({ socialProviders }: { socialProviders: string[] }) {
    return (
        <Form action="/login" method="post" resetOnSuccess={['password']}>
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
                    <TextField
                        label="Password"
                        name="password"
                        type="password"
                        autoComplete="current-password"
                        required
                        error={errors.password}
                        labelAction={
                            <TextLink href="/forgot-password" className="text-sm">
                                Forgot password?
                            </TextLink>
                        }
                    />
                    <Field orientation="horizontal">
                        <Checkbox id="remember" name="remember" value="1" />
                        <FieldLabel htmlFor="remember" className="font-normal">
                            Remember me
                        </FieldLabel>
                    </Field>
                    <Button type="submit" disabled={processing}>
                        {processing && <Spinner />}
                        Log in
                    </Button>
                    <SocialLoginButtons providers={socialProviders} />
                    <p className="text-center text-sm text-muted-foreground">
                        Don't have an account? <TextLink href="/register">Sign up</TextLink>
                    </p>
                </FieldGroup>
            )}
        </Form>
    );
}

Login.layout = {
    title: 'Log in to your account',
    description: 'Enter your email and password to continue.',
};
