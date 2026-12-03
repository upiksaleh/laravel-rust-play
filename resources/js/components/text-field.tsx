import type { ComponentProps, ReactNode } from 'react';

import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';

type Props = ComponentProps<typeof Input> & {
    label: string;
    name: string;
    error?: string;
    description?: ReactNode;
    labelAction?: ReactNode;
};

export function TextField({ label, name, id = name, error, description, labelAction, ...props }: Props) {
    const invalid = error ? true : undefined;

    return (
        <Field data-invalid={invalid}>
            <div className="flex items-center justify-between gap-2">
                <FieldLabel htmlFor={id}>{label}</FieldLabel>
                {labelAction}
            </div>
            <Input id={id} name={name} aria-invalid={invalid} {...props} />
            {description && <FieldDescription>{description}</FieldDescription>}
            <FieldError>{error}</FieldError>
        </Field>
    );
}
