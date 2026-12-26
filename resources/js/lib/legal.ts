import { environmentBannerTitle } from '@/lib/environment';
import { formatDate } from '@/lib/format';
import type { Deployment, LegalDocument } from '@/types';

/** When a document takes effect, in words. A draft is never described as being in effect. */
export function effectiveDateLabel(document: LegalDocument): string {
    if (document.status === 'draft') {
        return 'Not yet in effect (draft)';
    }
    return document.effective_on ? formatDate(document.effective_on) : 'Not specified';
}

/** Testing deployments get a notice that production commitments don't apply, alongside the environment banner. */
export function isTestingDeployment(environment: Deployment | undefined): boolean {
    return environmentBannerTitle(environment) !== null;
}
