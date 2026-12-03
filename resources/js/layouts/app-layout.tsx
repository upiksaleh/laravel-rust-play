import { usePage } from '@inertiajs/react';
import { type ReactNode, useEffect } from 'react';
import { toast } from 'sonner';

import { AppSidebar } from '@/components/app-sidebar';
import { Breadcrumbs } from '@/components/breadcrumbs';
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

function useFlashToasts() {
    const { flash } = usePage();

    useEffect(() => {
        if (typeof flash.toast === 'string') {
            toast.success(flash.toast);
        }
    }, [flash]);
}
