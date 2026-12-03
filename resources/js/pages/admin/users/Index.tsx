import { Link, router } from '@inertiajs/react';
import { ArrowDown, ArrowUp, ChevronsUpDown, MoreHorizontal, Pencil, Plus, Search, Trash2, Users } from 'lucide-react';
import { useRef, useState } from 'react';

import { DeleteUserDialog } from '@/components/delete-user-dialog';
import { Heading } from '@/components/heading';
import { PaginationLinks } from '@/components/pagination-links';
import { UserAvatar } from '@/components/user-avatar';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useUser } from '@/hooks/use-user';
import { formatDate } from '@/lib/format';
import type { Paginator, Role, User } from '@/types';

type SortColumn = 'name' | 'email' | 'created_at';
type SortDirection = 'asc' | 'desc';

interface Filters {
    search: string | null;
    role: Role | null;
    sort: SortColumn | null;
    direction: SortDirection | null;
}

interface Props {
    users: Paginator<User>;
    filters: Filters;
}

export default function UsersIndex({ users, filters }: Props) {
    const currentUser = useUser();
    const [search, setSearch] = useState(filters.search ?? '');
    const [deleting, setDeleting] = useState<User | null>(null);
    const searchTimer = useRef<ReturnType<typeof setTimeout>>(undefined);

    const sort = filters.sort ?? 'created_at';
    const direction = filters.direction ?? 'desc';

    function applyFilters(changes: Partial<Filters>) {
        const query = Object.fromEntries(
            Object.entries({ ...filters, ...changes }).filter(([, value]) => value !== null && value !== ''),
        );

        router.get('/admin/users', query, { preserveState: true, preserveScroll: true, replace: true });
    }

    function updateSearch(value: string) {
        setSearch(value);
        clearTimeout(searchTimer.current);
        searchTimer.current = setTimeout(() => applyFilters({ search: value }), 300);
    }

    function sortBy(column: SortColumn) {
        applyFilters({ sort: column, direction: sort === column && direction === 'asc' ? 'desc' : 'asc' });
    }

    const filtered = Boolean(filters.search || filters.role);

    return (
        <>
            <Heading title="Users" description={`${users.total.toLocaleString()} total`}>
                <Button asChild>
                    <Link href="/admin/users/create">
                        <Plus data-icon="inline-start" />
                        New user
                    </Link>
                </Button>
            </Heading>

            <div className="flex flex-col gap-2 sm:flex-row">
                <div className="relative sm:max-w-xs sm:flex-1">
                    <Search className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
                    <Input
                        type="search"
                        value={search}
                        onChange={(event) => updateSearch(event.target.value)}
                        placeholder="Search name or email"
                        aria-label="Search users"
                        className="pl-8"
                    />
                </div>
                <Select
                    value={filters.role ?? 'all'}
                    onValueChange={(value) =>
                        applyFilters({ role: value === 'admin' || value === 'member' ? value : null })
                    }
                >
                    <SelectTrigger className="sm:w-40" aria-label="Filter by role">
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                        <SelectItem value="all">All roles</SelectItem>
                        <SelectItem value="admin">Administrators</SelectItem>
                        <SelectItem value="member">Members</SelectItem>
                    </SelectContent>
                </Select>
            </div>

            {users.data.length === 0 ? (
                <Empty className="border">
                    <EmptyHeader>
                        <EmptyMedia variant="icon">
                            <Users />
                        </EmptyMedia>
                        <EmptyTitle>{filtered ? 'No matching users' : 'No users yet'}</EmptyTitle>
                        <EmptyDescription>
                            {filtered ? 'Try a different search or role.' : 'Users appear here once they sign up.'}
                        </EmptyDescription>
                    </EmptyHeader>
                </Empty>
            ) : (
                <div className="overflow-hidden rounded-lg border">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <SortableHead
                                    column="name"
                                    label="Name"
                                    sort={sort}
                                    direction={direction}
                                    onSort={sortBy}
                                />
                                <SortableHead
                                    column="email"
                                    label="Email"
                                    sort={sort}
                                    direction={direction}
                                    onSort={sortBy}
                                    className="hidden md:table-cell"
                                />
                                <TableHead>Role</TableHead>
                                <TableHead className="hidden lg:table-cell">Status</TableHead>
                                <SortableHead
                                    column="created_at"
                                    label="Joined"
                                    sort={sort}
                                    direction={direction}
                                    onSort={sortBy}
                                    className="hidden sm:table-cell"
                                />
                                <TableHead className="w-12">
                                    <span className="sr-only">Actions</span>
                                </TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {users.data.map((user) => (
                                <TableRow key={user.id}>
                                    <TableCell>
                                        <div className="flex items-center gap-3">
                                            <UserAvatar user={user} size="sm" />
                                            <div className="grid leading-tight">
                                                <span className="font-medium">{user.name}</span>
                                                <span className="text-xs text-muted-foreground md:hidden">
                                                    {user.email}
                                                </span>
                                            </div>
                                        </div>
                                    </TableCell>
                                    <TableCell className="hidden text-muted-foreground md:table-cell">
                                        {user.email}
                                    </TableCell>
                                    <TableCell>
                                        <Badge
                                            variant={user.role === 'admin' ? 'default' : 'outline'}
                                            className="capitalize"
                                        >
                                            {user.role}
                                        </Badge>
                                    </TableCell>
                                    <TableCell className="hidden lg:table-cell">
                                        {user.suspended_at ? (
                                            <Badge variant="destructive">Suspended</Badge>
                                        ) : user.email_verified_at ? (
                                            <span className="text-muted-foreground">Verified</span>
                                        ) : (
                                            <Badge variant="destructive">Unverified</Badge>
                                        )}
                                    </TableCell>
                                    <TableCell className="hidden text-muted-foreground sm:table-cell">
                                        {formatDate(user.created_at)}
                                    </TableCell>
                                    <TableCell>
                                        <DropdownMenu>
                                            <DropdownMenuTrigger asChild>
                                                <Button
                                                    variant="ghost"
                                                    size="icon-sm"
                                                    aria-label={`Actions for ${user.name}`}
                                                >
                                                    <MoreHorizontal />
                                                </Button>
                                            </DropdownMenuTrigger>
                                            <DropdownMenuContent align="end">
                                                <DropdownMenuItem asChild>
                                                    <Link href={`/admin/users/${user.id}/edit`}>
                                                        <Pencil />
                                                        Edit
                                                    </Link>
                                                </DropdownMenuItem>
                                                {user.id !== currentUser.id && (
                                                    <>
                                                        <DropdownMenuSeparator />
                                                        <DropdownMenuItem
                                                            variant="destructive"
                                                            onSelect={() => setDeleting(user)}
                                                        >
                                                            <Trash2 />
                                                            Delete
                                                        </DropdownMenuItem>
                                                    </>
                                                )}
                                            </DropdownMenuContent>
                                        </DropdownMenu>
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </div>
            )}

            {users.total > 0 && (
                <div className="flex flex-col items-center justify-between gap-3 sm:flex-row">
                    <p className="text-sm text-muted-foreground">
                        Showing {users.from}–{users.to} of {users.total.toLocaleString()}
                    </p>
                    <PaginationLinks paginator={users} />
                </div>
            )}

            {deleting && (
                <DeleteUserDialog
                    user={deleting}
                    open
                    onOpenChange={(open) => {
                        if (!open) {
                            setDeleting(null);
                        }
                    }}
                />
            )}
        </>
    );
}

interface SortableHeadProps {
    column: SortColumn;
    label: string;
    sort: SortColumn;
    direction: SortDirection;
    onSort: (column: SortColumn) => void;
    className?: string;
}

function SortableHead({ column, label, sort, direction, onSort, className }: SortableHeadProps) {
    const active = sort === column;
    const Icon = !active ? ChevronsUpDown : direction === 'asc' ? ArrowUp : ArrowDown;

    return (
        <TableHead
            className={className}
            aria-sort={active ? (direction === 'asc' ? 'ascending' : 'descending') : 'none'}
        >
            <Button variant="ghost" size="sm" className="-ml-2.5" onClick={() => onSort(column)}>
                {label}
                <Icon data-icon="inline-end" className={active ? undefined : 'text-muted-foreground'} />
            </Button>
        </TableHead>
    );
}

UsersIndex.layout = {
    breadcrumbs: [{ title: 'Administration' }, { title: 'Users' }],
};
