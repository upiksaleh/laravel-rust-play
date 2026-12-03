import { Form, usePage } from '@inertiajs/react';
import { toast } from 'sonner';

import { Heading } from '@/components/heading';
import { PasswordConfirmDialog } from '@/components/password-confirm-dialog';
import { TextField } from '@/components/text-field';
import { TextLink } from '@/components/text-link';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { Spinner } from '@/components/ui/spinner';

interface Setup {
    secret: string;
    qrCodeSvg: string;
}

interface Props {
    enabled: boolean;
    setup: Setup | null;
    recoveryCodesLeft: number;
}

export default function TwoFactor({ enabled, setup, recoveryCodesLeft }: Props) {
    const { props, flash } = usePage();

    return (
        <>
            <section className="flex flex-col gap-6">
                <Heading
                    size="section"
                    title="Two-factor authentication"
                    description="Ask for a code from an authenticator app each time you log in."
                >
                    {enabled && <Badge variant="secondary">On</Badge>}
                </Heading>

                {!props.auth.hasPassword ? (
                    <p className="text-sm text-muted-foreground">
                        <TextLink href="/settings/password">Set a password</TextLink> before you manage two-factor
                        authentication.
                    </p>
                ) : enabled ? (
                    <EnabledActions recoveryCodesLeft={recoveryCodesLeft} />
                ) : setup ? (
                    <SetupSteps setup={setup} />
                ) : (
                    <div>
                        <PasswordConfirmDialog
                            trigger={<Button>Turn on</Button>}
                            title="Turn on two-factor authentication?"
                            description="Enter your password to continue."
                            action="/settings/two-factor"
                            method="post"
                            confirmLabel="Continue"
                        />
                    </div>
                )}
            </section>

            {Array.isArray(flash.recoveryCodes) && <RecoveryCodes codes={flash.recoveryCodes} />}
        </>
    );
}

function SetupSteps({ setup }: { setup: Setup }) {
    return (
        <div className="flex flex-col gap-6">
            <p className="text-sm text-muted-foreground">
                Scan this QR code with your authenticator app, or enter the setup key by hand. Then type the 6-digit
                code the app shows.
            </p>
            <img
                src={`data:image/svg+xml;utf8,${encodeURIComponent(setup.qrCodeSvg)}`}
                alt="QR code for your authenticator app"
                className="size-48 rounded-lg border bg-white p-2"
            />
            <p className="text-sm">
                Setup key: <code className="rounded bg-muted px-1.5 py-0.5 font-mono break-all">{setup.secret}</code>
            </p>
            <Form
                action="/settings/two-factor/confirmation"
                method="post"
                options={{ preserveScroll: true }}
                resetOnError
            >
                {({ errors, processing }) => (
                    <FieldGroup className="gap-5">
                        <TextField
                            label="Code"
                            name="code"
                            inputMode="numeric"
                            autoComplete="one-time-code"
                            pattern="[0-9]{6}"
                            maxLength={6}
                            required
                            error={errors.code}
                        />
                        <div>
                            <Button type="submit" disabled={processing}>
                                {processing && <Spinner />}
                                Confirm
                            </Button>
                        </div>
                    </FieldGroup>
                )}
            </Form>
        </div>
    );
}

function EnabledActions({ recoveryCodesLeft }: { recoveryCodesLeft: number }) {
    return (
        <div className="flex flex-col gap-4">
            <p className="text-sm text-muted-foreground">
                {recoveryCodesLeft === 1 ? '1 recovery code left.' : `${recoveryCodesLeft} recovery codes left.`}
            </p>
            <div className="flex flex-wrap gap-2">
                <PasswordConfirmDialog
                    trigger={<Button variant="outline">New recovery codes</Button>}
                    title="Make new recovery codes?"
                    description="Your current recovery codes stop working. Enter your password to continue."
                    action="/settings/two-factor/recovery-codes"
                    method="post"
                    confirmLabel="Make new codes"
                />
                <PasswordConfirmDialog
                    trigger={<Button variant="destructive">Turn off</Button>}
                    title="Turn off two-factor authentication?"
                    description="Logging in will only need your password. Enter your password to confirm."
                    action="/settings/two-factor"
                    method="delete"
                    confirmLabel="Turn off"
                    destructive
                />
            </div>
        </div>
    );
}

function RecoveryCodes({ codes }: { codes: string[] }) {
    const copy = async () => {
        await navigator.clipboard.writeText(codes.join('\n'));
        toast.success('Recovery codes copied.');
    };

    return (
        <section className="flex flex-col gap-4 rounded-lg border p-4">
            <Heading
                size="section"
                title="Recovery codes"
                description="Save these somewhere safe. Each one logs you in once if you lose your device. They won't be shown again."
            />
            <ul className="grid grid-cols-1 gap-2 font-mono text-sm sm:grid-cols-2">
                {codes.map((code) => (
                    <li key={code}>{code}</li>
                ))}
            </ul>
            <div>
                <Button variant="outline" onClick={copy}>
                    Copy codes
                </Button>
            </div>
        </section>
    );
}

TwoFactor.layout = {
    breadcrumbs: [{ title: 'Settings', href: '/settings/profile' }, { title: 'Two-factor authentication' }],
};
