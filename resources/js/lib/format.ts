const dateFormat = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium' });

export function formatDate(timestamp: string) {
    return dateFormat.format(new Date(timestamp));
}

export function initials(name: string) {
    const words = name.trim().split(/\s+/).filter(Boolean);
    const first = words.at(0)?.at(0) ?? '';
    const last = words.length > 1 ? (words.at(-1)?.at(0) ?? '') : '';

    return (first + last).toUpperCase();
}
