import { Head, usePage } from '@inertiajs/react';

import type { SharedProps } from '@/types';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    const { links } = usePage<SharedProps>().props;

    return (
        <>
            <Head title={`Error ${error.status}`} />
            <main className="flex min-h-screen flex-col items-center justify-center gap-4 px-6 text-center">
                <h1 className="text-lg font-semibold">
                    {error.status === 404 ? 'We couldn’t find that page' : `Error ${error.status}`}
                </h1>
                <p className="text-sm text-slate-600 dark:text-slate-400">{error.message}</p>
                {/* A full page load, since the dashboard may be on another product's host... */}
                <a href={links?.dashboard ?? links?.website ?? '/'} className="text-sm underline">
                    {links?.dashboard ? 'Go to your dashboard' : 'Go to the CareerDocket home page'}
                </a>
            </main>
        </>
    );
}
