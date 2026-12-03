import type { ComponentProps } from 'react';

import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import { initials } from '@/lib/format';
import type { User } from '@/types';

type Props = ComponentProps<typeof Avatar> & {
    user: Pick<User, 'name' | 'avatar_url'>;
};

export function UserAvatar({ user, ...props }: Props) {
    return (
        <Avatar {...props}>
            {user.avatar_url && <AvatarImage src={user.avatar_url} alt={user.name} />}
            <AvatarFallback className="text-xs font-medium">{initials(user.name)}</AvatarFallback>
        </Avatar>
    );
}
