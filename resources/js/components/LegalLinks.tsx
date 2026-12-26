import { usePage } from '@inertiajs/react';

import type { SharedProps } from '@/types';

/** The legal pages, which live on the Website: full page loads from every other product. */
export function LegalLinks({ className = '' }: { className?: string }) {
    const { links } = usePage<SharedProps>().props;

    return (
        <nav aria-label="Legal" className={className}>
            <ul className="flex flex-wrap gap-x-4 gap-y-1 text-xs text-slate-600 dark:text-slate-400">
                <li>
                    <a href={links.privacy} className="underline underline-offset-2">
                        Privacy Policy
                    </a>
                </li>
                <li>
                    <a href={links.terms} className="underline underline-offset-2">
                        Terms of Service
                    </a>
                </li>
                <li>
                    <a href={links.security} className="underline underline-offset-2">
                        Security
                    </a>
                </li>
            </ul>
        </nav>
    );
}
