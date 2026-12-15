import { describe, expect, it } from 'vite-plus/test';

import type { LegalDocument } from '@/types';

import { effectiveDateLabel, isTestingDeployment } from './legal';

const document = (overrides: Partial<LegalDocument>): LegalDocument => ({
    title: 'Terms of Service',
    path: '/terms',
    version: '2026-12-14',
    status: 'approved',
    effective_on: '2027-01-15',
    updated_on: '2026-12-14',
    ...overrides,
});

describe('effectiveDateLabel', () => {
    it('never describes a draft as in effect, even with a date', () => {
        expect(effectiveDateLabel(document({ status: 'draft', effective_on: '2027-01-15' }))).toBe(
            'Not yet in effect (draft)',
        );
    });

    it('shows an approved document’s effective date without shifting it across timezones', () => {
        expect(effectiveDateLabel(document({}))).toContain('15');
        expect(effectiveDateLabel(document({}))).toContain('2027');
    });

    it('doesn’t invent a date an approved document lacks', () => {
        expect(effectiveDateLabel(document({ effective_on: null }))).toBe('Not specified');
    });
});

describe('isTestingDeployment', () => {
    it('matches the deployments that show the testing banner', () => {
        expect(isTestingDeployment('beta')).toBe(true);
        expect(isTestingDeployment('staging')).toBe(true);
        expect(isTestingDeployment('demo')).toBe(true);
        expect(isTestingDeployment('production')).toBe(false);
        expect(isTestingDeployment('local')).toBe(false);
    });
});
