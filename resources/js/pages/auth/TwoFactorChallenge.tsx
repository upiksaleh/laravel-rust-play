import { Form } from '@inertiajs/react';
import { useState } from 'react';

import { TextField } from '@/components/text-field';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { Spinner } from '@/components/ui/spinner';

export default function TwoFactorChallenge() {
    const [usingRecoveryCode, setUsingRecoveryCode] = useState(false);

    return (
        <Form
            key={usingRecoveryCode ? 'recovery-code' : 'code'}
            action="/two-factor-challenge"
            method="post"
            resetOnError
        >
            {({ errors, processing }) => (
                <FieldGroup className="gap-5">
                    {usingRecoveryCode ? (
                        <TextField
                            label="Recovery code"
                            name="recovery_code"
                            autoComplete="off"
                            required
                            autoFocus
                            error={errors.recovery_code}
                        />
                    ) : (
                        <TextField
                            label="Authentication code"
                            name="code"
                            inputMode="numeric"
                            autoComplete="one-time-code"
                            pattern="[0-9]{6}"
                            maxLength={6}
                            required
                            autoFocus
                            error={errors.code}
                        />
                    )}
                    <Button type="submit" disabled={processing}>
                        {processing && <Spinner />}
                        Continue
                    </Button>
                    <p className="text-center text-sm text-muted-foreground">
                        <button
                            type="button"
                            onClick={() => setUsingRecoveryCode(!usingRecoveryCode)}
                            className="text-foreground underline decoration-muted-foreground/40 underline-offset-4 transition-colors hover:decoration-foreground"
                        >
                            {usingRecoveryCode ? 'Use your authenticator app instead' : 'Use a recovery code instead'}
                        </button>
                    </p>
                </FieldGroup>
            )}
        </Form>
    );
}

TwoFactorChallenge.layout = {
    title: 'Two-factor authentication',
    description: 'Enter the code from your authenticator app, or one of your recovery codes.',
};
