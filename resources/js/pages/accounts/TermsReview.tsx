import { Form, Link, usePage } from '@inertiajs/react';

import { TermsAgreement } from '@/components/TermsAgreement';
import { Button } from '@/components/ui';
import AuthLayout from '@/layouts/AuthLayout';
import type { SharedProps } from '@/types';

interface Props {
    returnTo: string | null;
    /** Accounts' hand-off URL, carrying `returnTo` when there is one; the server checks it again. */
    continueTo: string;
    /** Whether the account has already accepted the versions in effect now. */
    current: boolean;
    /** The Terms version this account last accepted, or null if it never has. */
    previousVersion: string | null;
    /** The email address of the account signed in to Accounts, which accepting records for. */
    account: string;
    /** The ID of the account the App asked about, when it is the signed-in account; sent back so the server checks it. */
    boundTo: string | null;
    /** Whether the App asked about a different account from the one signed in to Accounts. */
    anotherAccount: boolean;
}

/** Asks an existing account to accept Terms that are new to it or have changed, without blocking export or deletion. */
export default function TermsReview({
    returnTo,
    continueTo,
    current,
    previousVersion,
    account,
    boundTo,
    anotherAccount,
}: Props) {
    const { links } = usePage<SharedProps>().props;

    return (
        <AuthLayout
            title={previousVersion ? 'Our terms have changed' : 'Please review our terms'}
            description={
                previousVersion
                    ? `You last accepted version ${previousVersion} of the Terms of Service. Please review the current Terms and Privacy Policy before you continue.`
                    : 'Your account hasn’t accepted the Terms of Service yet. Please review them and the Privacy Policy before you continue.'
            }
        >
            {anotherAccount ? (
                <div role="alert" className="text-sm">
                    <p className="font-semibold">You’re signed in to Accounts as a different account.</p>
                    <p className="mt-1">
                        The App asked you to review the terms for another CareerDocket account, but Accounts is signed
                        in as <strong>{account}</strong>, so nothing can be accepted here. Log out below, sign in with
                        the account you use in the App, and open the App again.
                    </p>
                </div>
            ) : current ? (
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
                            {returnTo && <input type="hidden" name="return" value={returnTo} />}
                            {boundTo && <input type="hidden" name="account" value={boundTo} />}
                            <p className="text-sm">
                                You’re accepting for <strong>{account}</strong>.
                            </p>
                            <TermsAgreement errors={errors} action="Accept and continue" />
                            <Button disabled={processing}>Accept and continue</Button>
                        </>
                    )}
                </Form>
            )}
            <div className="mt-6 border-t border-slate-200 pt-4 text-sm dark:border-slate-700">
                <h2 className="font-semibold">Not ready to accept?</h2>
                <p className="mt-1 text-slate-700 dark:text-slate-300">
                    You can still download all of your data or delete your account without accepting.
                </p>
                <ul className="mt-2 flex flex-col gap-1">
                    {links.account && (
                        <>
                            <li>
                                <a href={links.account.export} className="underline underline-offset-2">
                                    Download all of your data (JSON)
                                </a>
                            </li>
                            <li>
                                <Link href={links.account.data} className="underline underline-offset-2">
                                    Your data and account settings
                                </Link>
                            </li>
                        </>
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
