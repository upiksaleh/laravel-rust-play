const browsers: [RegExp, string][] = [
    [/Edg\//, 'Edge'],
    [/OPR\//, 'Opera'],
    [/Firefox\//, 'Firefox'],
    [/Chrome\//, 'Chrome'],
    [/Safari\//, 'Safari'],
];

const platforms: [RegExp, string][] = [
    [/iPhone|iPad/, 'iOS'],
    [/Android/, 'Android'],
    [/CrOS/, 'ChromeOS'],
    [/Macintosh/, 'macOS'],
    [/Windows/, 'Windows'],
    [/Linux/, 'Linux'],
];

export function describeUserAgent(userAgent: string | null) {
    if (!userAgent) {
        return 'Unknown device';
    }

    const browser = browsers.find(([pattern]) => pattern.test(userAgent))?.[1];
    const platform = platforms.find(([pattern]) => pattern.test(userAgent))?.[1];

    if (browser && platform) {
        return `${browser} on ${platform}`;
    }

    return browser ?? platform ?? 'Unknown device';
}

export function isMobileUserAgent(userAgent: string | null) {
    return userAgent !== null && /Mobi|iPhone|Android/.test(userAgent);
}
