import { Link } from '@inertiajs/react';
import { ChevronLeft, ChevronRight } from 'lucide-react';
import type { ReactNode } from 'react';

import { Button } from '@/components/ui/button';
import { Pagination, PaginationContent, PaginationEllipsis, PaginationItem } from '@/components/ui/pagination';
import type { Paginator } from '@/types';

export function PaginationLinks<T>({ paginator }: { paginator: Paginator<T> }) {
    if (paginator.last_page <= 1) {
        return null;
    }

    const pages = paginator.links.slice(1, -1);

    return (
        <Pagination className="mx-0 w-auto">
            <PaginationContent>
                <PaginationItem>
                    <PageButton href={paginator.prev_page_url} label="Previous page">
                        <ChevronLeft />
                    </PageButton>
                </PaginationItem>
                {pages.map((link, index) => (
                    <PaginationItem key={`${index}-${link.label}`} className="hidden sm:block">
                        {link.url ? (
                            <Button asChild size="icon" variant={link.active ? 'outline' : 'ghost'}>
                                <Link
                                    href={link.url}
                                    preserveScroll
                                    preserveState
                                    aria-current={link.active ? 'page' : undefined}
                                >
                                    {link.label}
                                </Link>
                            </Button>
                        ) : (
                            <PaginationEllipsis />
                        )}
                    </PaginationItem>
                ))}
                <PaginationItem>
                    <PageButton href={paginator.next_page_url} label="Next page">
                        <ChevronRight />
                    </PageButton>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    );
}

function PageButton({ href, label, children }: { href: string | null; label: string; children: ReactNode }) {
    if (!href) {
        return (
            <Button size="icon" variant="ghost" disabled aria-label={label}>
                {children}
            </Button>
        );
    }

    return (
        <Button asChild size="icon" variant="ghost">
            <Link href={href} preserveScroll preserveState aria-label={label}>
                {children}
            </Link>
        </Button>
    );
}
