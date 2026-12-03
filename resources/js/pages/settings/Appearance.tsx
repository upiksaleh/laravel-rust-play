import { Monitor, Moon, Sun } from 'lucide-react';

import { Heading } from '@/components/heading';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { isAppearance, useAppearance } from '@/hooks/use-appearance';

const options = [
    { value: 'light', label: 'Light', icon: Sun },
    { value: 'dark', label: 'Dark', icon: Moon },
    { value: 'system', label: 'System', icon: Monitor },
] as const;

export default function Appearance() {
    const { appearance, updateAppearance } = useAppearance();

    return (
        <section className="flex flex-col gap-6">
            <Heading
                size="section"
                title="Appearance"
                description="Choose how the interface looks on this device. System follows your operating system."
            />

            <ToggleGroup
                type="single"
                variant="outline"
                value={appearance}
                onValueChange={(value) => isAppearance(value) && updateAppearance(value)}
                className="w-fit"
            >
                {options.map((option) => (
                    <ToggleGroupItem key={option.value} value={option.value} className="gap-2 px-3">
                        <option.icon />
                        {option.label}
                    </ToggleGroupItem>
                ))}
            </ToggleGroup>
        </section>
    );
}

Appearance.layout = {
    breadcrumbs: [{ title: 'Settings', href: '/settings/profile' }, { title: 'Appearance' }],
};
