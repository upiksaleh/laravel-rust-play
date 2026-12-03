import { Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <div className="flex min-h-svh flex-col items-center justify-center gap-6 px-6 text-center">
            <div className="flex items-center gap-4">
                <span className="border-r pr-4 text-lg font-medium tabular-nums">{error.status}</span>
                <p className="text-sm text-muted-foreground">{error.message}</p>
            </div>
            <Button asChild variant="outline" size="sm">
                <Link href="/">Go home</Link>
            </Button>
        </div>
    );
}
