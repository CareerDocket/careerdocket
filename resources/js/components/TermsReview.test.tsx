import { renderToStaticMarkup } from 'react-dom/server';
import type { ReactNode } from 'react';
import { describe, expect, it, vi } from 'vite-plus/test';

import Account from '@/pages/accounts/settings/Account';

import TermsReview from './TermsReview';

vi.mock('@inertiajs/react', () => ({
    usePage: () => ({
        props: {
            auth: { user: { email: 'accounts-user@example.test' }, preferences: { timezone: 'UTC' } },
            links: {
                account: {
                    data: 'https://accounts.example.test/settings/account',
                    export: 'https://accounts.example.test/settings/export',
                },
                applicationsCsv: 'https://app.example.test/applications/export?format=csv',
                applicationsXlsx: 'https://app.example.test/applications/export?format=xlsx',
                terms: 'https://example.test/terms',
                privacy: 'https://example.test/privacy',
                security: 'https://example.test/security',
            },
        },
    }),
    Form: () => null,
    Link: () => null,
    router: {},
}));

vi.mock('@/layouts/AuthLayout', () => ({
    default: ({ children }: { children: ReactNode }) => <>{children}</>,
}));

vi.mock('@/layouts/AccountsLayout', () => ({
    default: ({ children }: { children: ReactNode }) => <>{children}</>,
}));

describe('data rights from Terms review', () => {
    it('opens account settings for confirmation instead of downloading from a different product session', () => {
        const html = renderToStaticMarkup(
            <TermsReview
                returnTo={null}
                continueTo="/dashboard"
                current={false}
                previousVersion={null}
                account="app-user@example.test"
                boundTo="app-user"
                anotherAccount={false}
            />,
        );

        expect(html).toContain('href="https://accounts.example.test/settings/account"');
        expect(html).toContain('Accounts has its own sign-in');
        expect(html).not.toContain('/settings/export');
    });

    it('identifies the signed-in Accounts user before offering a data export', () => {
        const html = renderToStaticMarkup(<Account termsAcceptance={null} />);

        expect(html).toContain('accounts-user@example.test');
        expect(html).toContain('href="/settings/export"');
        expect(html.indexOf('accounts-user@example.test')).toBeLessThan(html.indexOf('href="/settings/export"'));
    });

    it('does not initiate spreadsheet downloads from Accounts', () => {
        const html = renderToStaticMarkup(<Account termsAcceptance={null} />);

        expect(html).toContain('href="/settings/export"');
        expect(html).not.toContain('/applications/export');
    });
});
