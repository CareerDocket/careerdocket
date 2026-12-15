import { Link } from '@inertiajs/react';

/**
 * The CareerDocket wordmark. `href` is usually on another product, so it's a full page load; pass `sameProduct` when
 * it points within the current product to navigate with Inertia instead.
 */
export function Brand({ href, suffix, sameProduct = false }: { href: string; suffix?: string; sameProduct?: boolean }) {
    const content = (
        <>
            Career<span className="text-brand-700 dark:text-brand-100">Docket</span>
            {suffix && <span className="ml-2 text-sm font-normal text-slate-600 dark:text-slate-400">{suffix}</span>}
        </>
    );
    const className = 'text-lg font-semibold tracking-tight';

    return sameProduct ? (
        <Link href={href} className={className}>
            {content}
        </Link>
    ) : (
        <a href={href} className={className}>
            {content}
        </a>
    );
}

export function SkipLink() {
    return (
        <a
            href="#main"
            className="sr-only z-50 rounded bg-white px-3 py-2 text-slate-900 focus:not-sr-only focus:fixed focus:top-2 focus:left-2"
        >
            Skip to main content
        </a>
    );
}
