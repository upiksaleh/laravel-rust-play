import type { ReactNode } from 'react';

import { cn } from '@/lib/utils';

interface Props {
    title: string;
    description?: ReactNode;
    size?: 'page' | 'section';
    children?: ReactNode;
}

export function Heading({ title, description, size = 'page', children }: Props) {
    const Title = size === 'page' ? 'h1' : 'h2';

    return (
        <header className="flex flex-wrap items-end justify-between gap-4">
            <div className="flex flex-col gap-1">
                <Title className={cn('font-semibold tracking-tight', size === 'page' ? 'text-2xl' : 'text-base')}>
                    {title}
                </Title>
                {description && <p className="text-sm text-muted-foreground">{description}</p>}
            </div>
            {children}
        </header>
    );
}
