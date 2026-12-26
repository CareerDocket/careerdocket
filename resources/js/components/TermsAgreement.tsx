import { usePage } from '@inertiajs/react';

import { Checkbox } from '@/components/ui';
import { isTestingDeployment } from '@/lib/legal';
import type { SharedProps } from '@/types';

/**
 * The required, unchecked Terms checkbox with the versions the user is shown. The server rejects versions that are no
 * longer current. Acknowledging the Privacy Policy is not consent to anything optional, and nothing optional is bundled
 * here.
 */
export function TermsAgreement({ errors, action }: { errors: Record<string, string>; action: string }) {
    const { legal, links, environment } = usePage<SharedProps>().props;
    const versionError = errors.terms_version ?? errors.privacy_policy_version;

    return (
        <div className="flex flex-col gap-3 rounded-md border border-slate-200 p-4 dark:border-slate-700">
            <input type="hidden" name="terms_version" value={legal.terms.version} />
            <input type="hidden" name="privacy_policy_version" value={legal.privacy.version} />
            <p className="text-sm text-slate-700 dark:text-slate-300">
                Please read the{' '}
                <a href={links.terms} target="_blank" rel="noopener" className="underline underline-offset-2">
                    Terms of Service<span className="sr-only"> (opens in a new tab)</span>
                </a>{' '}
                and the{' '}
                <a href={links.privacy} target="_blank" rel="noopener" className="underline underline-offset-2">
                    Privacy Policy<span className="sr-only"> (opens in a new tab)</span>
                </a>
                .
            </p>
            {isTestingDeployment(environment) && (
                <p className="text-sm text-amber-950 dark:text-amber-50">
                    <strong>Testing environment:</strong> enter fictional records only, and no confidential employment
                    information. Accounts and records may be deleted without notice, and the production service’s
                    availability and retention commitments don’t apply here.
                </p>
            )}
            <Checkbox
                label={`I agree to the Terms of Service (version ${legal.terms.version}).`}
                name="terms"
                required
                error={errors.terms}
            />
            <p className="text-xs text-slate-600 dark:text-slate-400">
                By selecting “{action}”, you acknowledge that your information is handled as described in the Privacy
                Policy (version {legal.privacy.version}). This doesn’t sign you up for reminder emails or any other
                email.
            </p>
            {versionError && (
                <p role="alert" className="text-sm text-red-700 dark:text-red-400">
                    {versionError}
                </p>
            )}
        </div>
    );
}
