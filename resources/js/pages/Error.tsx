import { Head, Link } from '@inertiajs/react';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <>
            <Head title={`Error ${error.status}`} />
            <main className="flex min-h-screen flex-col items-center justify-center gap-4 px-6 text-center">
                <h1 className="text-lg font-semibold">
                    {error.status === 404 ? 'We couldn’t find that page' : `Error ${error.status}`}
                </h1>
                <p className="text-sm text-slate-600 dark:text-slate-400">{error.message}</p>
                <Link href="/dashboard" className="text-sm underline">
                    Go to your dashboard
                </Link>
            </main>
        </>
    );
}
