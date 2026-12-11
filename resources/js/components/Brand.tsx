/** The CareerDocket wordmark. Pass `href` for a link to another product (a full page load). */
export function Brand({ href, suffix }: { href: string; suffix?: string }) {
    return (
        <a href={href} className="text-lg font-semibold tracking-tight">
            Career<span className="text-brand-700 dark:text-brand-100">Docket</span>
            {suffix && <span className="ml-2 text-sm font-normal text-slate-600 dark:text-slate-400">{suffix}</span>}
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
