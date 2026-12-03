import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Heading } from '@/components/heading';
import { Button } from '@/components/ui/button';
import { Separator } from '@/components/ui/separator';
import { cn } from '@/lib/utils';

export default function SettingsLayout({ children }: { children: ReactNode }) {
    const { url, props } = usePage();
    const path = url.split('?')[0];
    const sections = [
        { title: 'Profile', href: '/settings/profile' },
        { title: 'Password', href: '/settings/password' },
        ...(props.features.twoFactor ? [{ title: 'Two-factor', href: '/settings/two-factor' }] : []),
        { title: 'API tokens', href: '/settings/api-tokens' },
        { title: 'Sessions', href: '/settings/sessions' },
        { title: 'Activity', href: '/settings/activity' },
        { title: 'Appearance', href: '/settings/appearance' },
    ];

    return (
        <div className="flex flex-col gap-6">
            <Heading title="Settings" description="Manage your profile and account." />

            <div className="flex flex-col gap-6 lg:flex-row lg:gap-12">
                <nav aria-label="Settings" className="flex gap-1 overflow-x-auto lg:w-48 lg:shrink-0 lg:flex-col">
                    {sections.map((section) => (
                        <Button
                            key={section.href}
                            asChild
                            variant="ghost"
                            size="sm"
                            className={cn('justify-start', path === section.href && 'bg-muted')}
                        >
                            <Link
                                href={section.href}
                                prefetch
                                aria-current={path === section.href ? 'page' : undefined}
                            >
                                {section.title}
                            </Link>
                        </Button>
                    ))}
                </nav>

                <Separator className="lg:hidden" />

                <div className="flex max-w-2xl flex-1 flex-col gap-10">{children}</div>
            </div>
        </div>
    );
}
