import { Form, Link, usePage } from '@inertiajs/react';

import { TermsAgreement } from '@/components/TermsAgreement';
import { Button } from '@/components/ui';
import AuthLayout from '@/layouts/AuthLayout';
import type { SharedProps } from '@/types';

interface Props {
    returnTo: string | null;
    /** The next page: the App destination or Accounts authorization. */
    continueTo: string;
    /** Whether the account has already accepted the versions in effect now. */
    current: boolean;
    /** The Terms version this account last accepted, or null if it never has. */
    previousVersion: string | null;
    /** The email address of the account signed in on this product. */
    account: string;
    /** The ID of the displayed account, sent back to bind acceptance to it. */
    boundTo: string | null;
    /** Whether the review was opened for a different account. */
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
                    ? `You last accepted version ${previousVersion} of the Terms of Service. Please review and accept the current Terms before you continue.`
                    : 'Your account hasn’t accepted the Terms of Service yet. Please review and accept them before you continue.'
            }
        >
            {anotherAccount ? (
                <div role="alert" className="text-sm">
                    <p className="font-semibold">You’re signed in as a different account.</p>
                    <p className="mt-1">
                        This review is for another CareerDocket account, but you’re signed in as{' '}
                        <strong>{account}</strong>. Nothing can be accepted here. Open CareerDocket again or log out and
                        sign in to the correct account.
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
                                <a href={links.account.data} className="underline underline-offset-2">
                                    Your data and account settings
                                </a>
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
