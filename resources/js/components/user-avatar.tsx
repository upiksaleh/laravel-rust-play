import type { ComponentProps } from 'react';

import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { initials } from '@/lib/format';
import type { User } from '@/types';

type Props = ComponentProps<typeof Avatar> & {
    user: Pick<User, 'name'>;
};

export function UserAvatar({ user, ...props }: Props) {
    return (
        <Avatar {...props}>
            <AvatarFallback className="text-xs font-medium">{initials(user.name)}</AvatarFallback>
        </Avatar>
    );
}
