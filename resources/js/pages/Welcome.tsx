import { Head, Link } from '@inertiajs/react';

export default function Welcome() {
    return (
        <>
            <Head title="Track every application" />
            <main className="mx-auto flex min-h-screen max-w-4xl flex-col justify-center gap-8 px-6 py-16">
                <p className="text-xl font-semibold tracking-tight">
                    Career<span className="text-brand-700 dark:text-brand-100">Docket</span>
                </p>
                <h1 className="text-4xl font-semibold tracking-tight sm:text-5xl">
                    Every application. Every response. Every opportunity.
                </h1>
                <p className="max-w-2xl text-lg text-slate-700 dark:text-slate-300">
                    An open-source, privacy-first job search tracker. Record your applications and employer
                    communications, see which employers actually respond, document the barriers you meet, and produce
                    clear reports for yourself or the people helping you.
                </p>
                <ul className="grid gap-3 text-sm text-slate-700 sm:grid-cols-3 dark:text-slate-300">
                    <li className="rounded-lg border border-slate-200 p-4 dark:border-slate-800">
                        Human responses counted separately from automated acknowledgments.
                    </li>
                    <li className="rounded-lg border border-slate-200 p-4 dark:border-slate-800">
                        Barriers and unsuitable referrals documented, not lost.
                    </li>
                    <li className="rounded-lg border border-slate-200 p-4 dark:border-slate-800">
                        Your records stay yours: no ads, no tracking, full export and deletion.
                    </li>
                </ul>
                <div className="flex flex-wrap gap-3">
                    <Link
                        href="/register"
                        className="rounded-md bg-brand-700 px-4 py-2 font-medium text-white hover:bg-brand-800"
                    >
                        Create an account
                    </Link>
                    <Link
                        href="/login"
                        className="rounded-md border border-slate-300 px-4 py-2 font-medium dark:border-slate-600"
                    >
                        Log in
                    </Link>
                </div>
            </main>
        </>
    );
}
