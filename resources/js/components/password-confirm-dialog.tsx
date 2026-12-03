import { Form } from '@inertiajs/react';
import { type ReactNode, useState } from 'react';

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
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';

interface Props {
    trigger: ReactNode;
    title: string;
    description: string;
    action: string;
    method: 'post' | 'put' | 'patch' | 'delete';
    confirmLabel: string;
    destructive?: boolean;
}

export function PasswordConfirmDialog({
    trigger,
    title,
    description,
    action,
    method,
    confirmLabel,
    destructive,
}: Props) {
    const [open, setOpen] = useState(false);

    return (
        <AlertDialog open={open} onOpenChange={setOpen}>
            <AlertDialogTrigger asChild>{trigger}</AlertDialogTrigger>
            <AlertDialogContent>
                <Form
                    action={action}
                    method={method}
                    options={{ preserveScroll: true }}
                    resetOnError
                    resetOnSuccess
                    onSuccess={() => setOpen(false)}
                    className="flex flex-col gap-6"
                >
                    {({ errors, processing }) => (
                        <>
                            <AlertDialogHeader>
                                <AlertDialogTitle>{title}</AlertDialogTitle>
                                <AlertDialogDescription>{description}</AlertDialogDescription>
                            </AlertDialogHeader>

                            <TextField
                                label="Password"
                                name="password"
                                id={`${action}-password`}
                                type="password"
                                autoComplete="current-password"
                                required
                                autoFocus
                                error={errors.password}
                            />

                            <AlertDialogFooter>
                                <AlertDialogCancel type="button">Cancel</AlertDialogCancel>
                                <Button
                                    type="submit"
                                    variant={destructive ? 'destructive' : 'default'}
                                    disabled={processing}
                                >
                                    {processing && <Spinner />}
                                    {confirmLabel}
                                </Button>
                            </AlertDialogFooter>
                        </>
                    )}
                </Form>
            </AlertDialogContent>
        </AlertDialog>
    );
}
