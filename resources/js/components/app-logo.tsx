import { usePage } from '@inertiajs/react';
import { Boxes } from 'lucide-react';

export function AppLogoIcon() {
    return (
        <div className="flex size-8 shrink-0 items-center justify-center rounded-md bg-primary text-primary-foreground">
            <Boxes className="size-4" />
        </div>
    );
}

export function AppLogo() {
    const { name } = usePage().props;

    return (
        <>
            <AppLogoIcon />
            <span className="truncate font-semibold">{name}</span>
        </>
    );
}
