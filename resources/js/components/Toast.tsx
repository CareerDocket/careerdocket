import { usePage } from '@inertiajs/react';

import type { SharedProps } from '@/types';

/** Announces flash messages through a polite live region. */
export function Toast() {
    const page = usePage<SharedProps>();
    const toast = (page.flash as Record<string, unknown> | undefined)?.toast;
    const message = typeof toast === 'string' ? toast : page.props.status;

    return (
        <output aria-live="polite" className="fixed right-4 bottom-4 z-50 block max-w-sm">
            {message && (
                <p className="rounded-md bg-slate-900 px-4 py-3 text-sm text-white shadow-lg dark:bg-white dark:text-slate-900">
                    {message}
                </p>
            )}
        </output>
    );
}
