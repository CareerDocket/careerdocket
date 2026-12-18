import { renderToStaticMarkup } from 'react-dom/server';
import type { ReactNode } from 'react';
import { describe, expect, it, vi } from 'vite-plus/test';

import Account from '@/pages/accounts/settings/Account';

import TermsReview from './TermsReview';

vi.mock('@inertiajs/react', () => ({
    usePage: () => ({
        props: {
            auth: { user: null, preferences: { timezone: 'UTC' } },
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
    it('links to account settings instead of starting a download', () => {
        const html = renderToStaticMarkup(
            <TermsReview continueTo="/dashboard" current={false} previousVersion={null} account="app-user" />,
        );

        expect(html).toContain('href="https://accounts.example.test/settings/account"');
        expect(html).not.toContain('/settings/export');
        expect(html).not.toContain('/applications/export');
    });

    it('offers only a link to continue once the current Terms are accepted', () => {
        const html = renderToStaticMarkup(
            <TermsReview continueTo="/dashboard" current previousVersion="2026-12-15" account="app-user" />,
        );

        expect(html).toContain('href="/dashboard"');
        expect(html).not.toContain('/settings/export');
    });

    it('offers the JSON export in Accounts but no spreadsheet downloads', () => {
        const html = renderToStaticMarkup(<Account termsAcceptance={null} />);

        expect(html).toContain('href="/settings/export"');
        expect(html).not.toContain('/applications/export');
    });
});
