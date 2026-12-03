import { Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { FieldSeparator } from '@/components/ui/field';

const names: Record<string, string> = {
    github: 'GitHub',
    google: 'Google',
    microsoft: 'Microsoft',
};

export function SocialLoginButtons({ providers }: { providers: string[] }) {
    if (providers.length === 0) {
        return null;
    }

    return (
        <>
            <FieldSeparator className="*:data-[slot=field-separator-content]:bg-card">Or continue with</FieldSeparator>
            <div className="flex flex-col gap-2">
                {providers.map((provider) => (
                    <Button key={provider} variant="outline" asChild>
                        <Link href={`/auth/${provider}/redirect`}>{names[provider] ?? provider}</Link>
                    </Button>
                ))}
            </div>
        </>
    );
}
