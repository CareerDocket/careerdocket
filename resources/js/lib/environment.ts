import type { Deployment } from '@/types';

const titles: Partial<Record<Deployment, string>> = {
    beta: 'CareerDocket Beta',
    staging: 'CareerDocket Staging',
    demo: 'CareerDocket Demo',
};

/** The banner title for a testing deployment, or null where no banner belongs (production and local development). */
export function environmentBannerTitle(environment: Deployment | undefined): string | null {
    return (environment && titles[environment]) ?? null;
}
