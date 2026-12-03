import { Link, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect } from 'react';
import { toast } from 'sonner';

import { AppSidebar } from '@/components/app-sidebar';
import { Breadcrumbs } from '@/components/breadcrumbs';
import { Button } from '@/components/ui/button';
import { Separator } from '@/components/ui/separator';
import { SidebarInset, SidebarProvider, SidebarTrigger } from '@/components/ui/sidebar';
import { Toaster } from '@/components/ui/sonner';
import { TooltipProvider } from '@/components/ui/tooltip';
import type { Crumb } from '@/types';

interface Props {
    breadcrumbs?: Crumb[];
    children: ReactNode;
}

export default function AppLayout({ breadcrumbs = [], children }: Props) {
    const { sidebarOpen } = usePage().props;

    useFlashToasts();

    return (
        <TooltipProvider>
            <SidebarProvider defaultOpen={sidebarOpen}>
                <AppSidebar />
                <SidebarInset>
                    <ImpersonationBanner />
                    <header className="flex h-14 shrink-0 items-center gap-2 border-b px-4">
                        <SidebarTrigger className="-ml-1" />
                        <Separator
                            orientation="vertical"
                            className="mr-2 data-vertical:h-4 data-vertical:self-center"
                        />
                        <Breadcrumbs crumbs={breadcrumbs} />
                    </header>
                    <main className="flex flex-1 flex-col gap-6 p-4 md:p-6">{children}</main>
                </SidebarInset>
                <Toaster position="bottom-right" />
            </SidebarProvider>
        </TooltipProvider>
    );
}

function ImpersonationBanner() {
    const { auth } = usePage().props;

    if (!auth.impersonating || !auth.user) {
        return null;
    }

    return (
        <div className="flex flex-wrap items-center justify-center gap-x-4 gap-y-2 bg-amber-100 px-4 py-2 text-sm text-amber-950 dark:bg-amber-950 dark:text-amber-100">
            <span>
                You're impersonating <strong className="font-medium">{auth.user.name}</strong>.
            </span>
            <Button asChild size="sm" variant="outline" className="h-7 bg-transparent">
                <Link href="/impersonation" method="delete" as="button">
                    Stop impersonating
                </Link>
            </Button>
        </div>
    );
}

function useFlashToasts() {
    const { flash } = usePage();

    useEffect(() => {
        if (typeof flash.toast === 'string') {
            toast.success(flash.toast);
        }
    }, [flash]);
}
