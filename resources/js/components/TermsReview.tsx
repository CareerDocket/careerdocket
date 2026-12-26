import { Form, Link, usePage } from '@inertiajs/react';

import { TermsAgreement } from '@/components/TermsAgreement';
import { Button } from '@/components/ui';
import AuthLayout from '@/layouts/AuthLayout';
import type { SharedProps } from '@/types';

interface Props {
    /** The App dashboard, directly or through the Accounts hand-off. */
    continueTo: string;
    /** Whether the account has already accepted the Terms in effect now. */
    current: boolean;
    /** The Terms version this account last accepted, or null if it never has. */
    previousVersion: string | null;
    /** The signed-in account's ID, sent back so a form left open for another account is refused. */
    account: string;
}

/** Asks an existing account to accept Terms that are new to it or have changed, without blocking export or deletion. */
export default function TermsReview({ continueTo, current, previousVersion, account }: Props) {
    const { links } = usePage<SharedProps>().props;

    return (
        <AuthLayout
            title={previousVersion ? 'Our terms have changed' : 'Please review our terms'}
            description={
                previousVersion
                    ? `You last accepted version ${previousVersion} of the Terms of Service. Please review and accept the current Terms before you continue.`
                    : 'Your account hasn’t accepted the Terms of Service yet. Please review and accept them before you continue.'
            }
        >
            {current ? (
                <p className="text-sm">
                    You’ve already accepted the current Terms.{' '}
                    <a href={continueTo} className="underline underline-offset-2">
                        Continue to CareerDocket
                    </a>
                </p>
            ) : (
                <Form action="/terms-acceptances" method="post" className="flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <input type="hidden" name="account" value={account} />
                            {errors.account && (
                                <p role="alert" className="text-sm text-red-700 dark:text-red-400">
                                    {errors.account}
                                </p>
                            )}
                            <TermsAgreement errors={errors} action="Accept and continue" />
                            <Button disabled={processing}>Accept and continue</Button>
                        </>
                    )}
                </Form>
            )}
            <div className="mt-6 border-t border-slate-200 pt-4 text-sm dark:border-slate-700">
                <h2 className="font-semibold">Not ready to accept?</h2>
                <p className="mt-1 text-slate-700 dark:text-slate-300">
                    In Accounts settings, under “Your data and account”, you can download your data or delete your
                    account without accepting.
                </p>
                <ul className="mt-2 flex flex-col gap-1">
                    {links.account && (
                        <li>
                            <a href={links.account.profile} className="underline underline-offset-2">
                                Open Accounts settings
                            </a>
                        </li>
                    )}
                    {links.logout && (
                        <li>
                            <Link
                                href={links.logout}
                                method="post"
                                as="button"
                                className="underline underline-offset-2"
                            >
                                Log out
                            </Link>
                        </li>
                    )}
                </ul>
            </div>
        </AuthLayout>
    );
}
