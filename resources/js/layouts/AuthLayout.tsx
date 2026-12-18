import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Brand } from '@/components/Brand';
import { LegalLinks } from '@/components/LegalLinks';
import { Toast } from '@/components/Toast';
import { useAppearance } from '@/hooks/useAppearance';
import type { SharedProps } from '@/types';

/** Accounts' sign-in, registration and recovery pages. */
export default function AuthLayout({
    title,
    description,
    children,
}: {
    title: string;
    description?: string;
    children: ReactNode;
}) {
    const { props } = usePage<SharedProps>();
    useAppearance(props.auth.preferences?.appearance);

    return (
        <>
            <Head title={title} />
            <main className="flex min-h-screen items-center justify-center px-4 py-12">
                <div className="w-full max-w-md">
                    <div className="mb-8 text-center">
                        <Brand href={props.links.website} />
                    </div>
                    <div className="rounded-lg border border-slate-200 bg-white p-6 shadow-sm dark:border-slate-800 dark:bg-slate-900">
                        <h1 className="text-xl font-semibold">{title}</h1>
                        {description && (
                            <p className="mt-1 text-sm text-slate-600 dark:text-slate-400">{description}</p>
                        )}
                        {props.status && (
                            <output className="mt-4 block rounded-md bg-brand-50 px-3 py-2 text-sm text-brand-800">
                                {props.status}
                            </output>
                        )}
                        <div className="mt-6">{children}</div>
                    </div>
                    <LegalLinks className="mt-6 flex justify-center" />
                </div>
            </main>
            <Toast />
        </>
    );
}
