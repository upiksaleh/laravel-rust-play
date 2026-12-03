import { Form, router, usePage } from '@inertiajs/react';
import { KeyRound } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';

import { Heading } from '@/components/heading';
import { TextField } from '@/components/text-field';
import {
    AlertDialog,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Spinner } from '@/components/ui/spinner';
import { formatDate } from '@/lib/format';

interface ApiToken {
    id: number;
    name: string;
    last_used_at: string | null;
    expires_at: string | null;
    created_at: string;
}

const expirations = [
    { value: 'seven_days', label: '7 days' },
    { value: 'thirty_days', label: '30 days' },
    { value: 'ninety_days', label: '90 days' },
    { value: 'one_year', label: '1 year' },
    { value: 'never', label: 'No expiration' },
];

export default function ApiTokens({ tokens }: { tokens: ApiToken[] }) {
    const { flash } = usePage();

    return (
        <>
            <section className="flex flex-col gap-6">
                <Heading
                    size="section"
                    title="API tokens"
                    description="Tokens let scripts and other apps call the API as you. Treat them like passwords."
                />

                <Form action="/settings/api-tokens" method="post" options={{ preserveScroll: true }} resetOnSuccess>
                    {({ errors, processing }) => (
                        <FieldGroup className="gap-5">
                            <TextField
                                label="Name"
                                name="name"
                                placeholder="Deploy script"
                                maxLength={255}
                                required
                                error={errors.name}
                            />
                            <Field data-invalid={errors.expiration ? true : undefined}>
                                <FieldLabel htmlFor="expiration">Expiration</FieldLabel>
                                <Select name="expiration" defaultValue="thirty_days">
                                    <SelectTrigger
                                        id="expiration"
                                        className="w-full sm:w-48"
                                        aria-invalid={errors.expiration ? true : undefined}
                                    >
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        {expirations.map((expiration) => (
                                            <SelectItem key={expiration.value} value={expiration.value}>
                                                {expiration.label}
                                            </SelectItem>
                                        ))}
                                    </SelectContent>
                                </Select>
                                <FieldError>{errors.expiration}</FieldError>
                            </Field>
                            <div>
                                <Button type="submit" disabled={processing}>
                                    {processing && <Spinner />}
                                    Create token
                                </Button>
                            </div>
                        </FieldGroup>
                    )}
                </Form>
            </section>

            {typeof flash.apiToken === 'string' && <NewToken token={flash.apiToken} />}

            <section className="flex flex-col gap-4">
                <Heading size="section" title="Your tokens" />

                {tokens.length === 0 ? (
                    <Empty className="border">
                        <EmptyHeader>
                            <EmptyMedia variant="icon">
                                <KeyRound />
                            </EmptyMedia>
                            <EmptyTitle>No API tokens</EmptyTitle>
                            <EmptyDescription>Tokens you create appear here.</EmptyDescription>
                        </EmptyHeader>
                    </Empty>
                ) : (
                    <ul className="divide-y rounded-lg border">
                        {tokens.map((token) => (
                            <TokenRow key={token.id} token={token} />
                        ))}
                    </ul>
                )}
            </section>
        </>
    );
}

function NewToken({ token }: { token: string }) {
    const copy = async () => {
        await navigator.clipboard.writeText(token);
        toast.success('Token copied.');
    };

    return (
        <section className="flex flex-col gap-4 rounded-lg border p-4">
            <Heading size="section" title="Your new token" description="Copy it now. It won't be shown again." />
            <code className="rounded bg-muted px-2 py-1.5 font-mono text-sm break-all">{token}</code>
            <p className="text-sm text-muted-foreground">
                Send it in the <code className="font-mono">Authorization: Bearer</code> header, for example to{' '}
                <code className="font-mono">/api/user</code>.
            </p>
            <div>
                <Button variant="outline" onClick={copy}>
                    Copy token
                </Button>
            </div>
        </section>
    );
}

function TokenRow({ token }: { token: ApiToken }) {
    const expired = token.expires_at !== null && new Date(token.expires_at) <= new Date();

    return (
        <li className="flex flex-wrap items-center justify-between gap-4 p-4">
            <div className="flex min-w-0 flex-col gap-1">
                <div className="flex items-center gap-2">
                    <span className="truncate font-medium">{token.name}</span>
                    {expired && <Badge variant="secondary">Expired</Badge>}
                </div>
                <p className="text-sm text-muted-foreground">
                    Created {formatDate(token.created_at)} ·{' '}
                    {token.last_used_at ? `Last used ${formatDate(token.last_used_at)}` : 'Never used'} ·{' '}
                    {token.expires_at
                        ? `${expired ? 'Expired' : 'Expires'} ${formatDate(token.expires_at)}`
                        : 'No expiration'}
                </p>
            </div>
            <DeleteTokenDialog token={token} />
        </li>
    );
}

function DeleteTokenDialog({ token }: { token: ApiToken }) {
    const [open, setOpen] = useState(false);
    const [processing, setProcessing] = useState(false);

    function destroy() {
        router.delete(`/settings/api-tokens/${token.id}`, {
            preserveScroll: true,
            onStart: () => setProcessing(true),
            onFinish: () => setProcessing(false),
            onSuccess: () => setOpen(false),
        });
    }

    return (
        <AlertDialog open={open} onOpenChange={setOpen}>
            <AlertDialogTrigger asChild>
                <Button variant="outline" size="sm">
                    Delete
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>Delete {token.name}?</AlertDialogTitle>
                    <AlertDialogDescription>
                        Anything using this token loses access right away. This can't be undone.
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>Cancel</AlertDialogCancel>
                    <Button variant="destructive" onClick={destroy} disabled={processing}>
                        {processing && <Spinner />}
                        Delete token
                    </Button>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}

ApiTokens.layout = {
    breadcrumbs: [{ title: 'Settings', href: '/settings/profile' }, { title: 'API tokens' }],
};
