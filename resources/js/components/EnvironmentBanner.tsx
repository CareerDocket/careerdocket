import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { environmentBannerTitle } from '@/lib/environment';
import type { SharedProps } from '@/types';

/**
 * Tells people they're on a testing deployment. The title says so in words, so the warning never depends on color.
 */
export function EnvironmentBanner() {
    const { environment } = usePage<SharedProps>().props;
    const title = environmentBannerTitle(environment);

    if (!title) {
        return null;
    }

    return (
        <aside
            aria-label="Testing environment"
            className="border-b-2 border-amber-500 bg-amber-50 px-4 py-2 text-sm text-amber-950 dark:border-amber-400 dark:bg-amber-950 dark:text-amber-50"
        >
            <p className="mx-auto max-w-6xl">
                <strong className="font-semibold">{title}</strong>{' '}
                <span>
                    You are using a testing environment. Please use fictional data only. Records may be reset without
                    notice.
                </span>
            </p>
        </aside>
    );
}

/** The default layout for every page in every product, so the banner can't be left out of one. */
export function EnvironmentLayout({ children }: { children: ReactNode }) {
    return (
        <>
            <EnvironmentBanner />
            {children}
        </>
    );
}
