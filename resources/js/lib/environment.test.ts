import { describe, expect, it } from 'vite-plus/test';

import { environmentBannerTitle } from './environment';

describe('environmentBannerTitle', () => {
    it('names testing deployments', () => {
        expect(environmentBannerTitle('beta')).toBe('CareerDocket Beta');
        expect(environmentBannerTitle('staging')).toBe('CareerDocket Staging');
        expect(environmentBannerTitle('demo')).toBe('CareerDocket Demo');
    });

    it('shows nothing in production, locally, or when the prop is missing', () => {
        expect(environmentBannerTitle('production')).toBeNull();
        expect(environmentBannerTitle('local')).toBeNull();
        expect(environmentBannerTitle(undefined)).toBeNull();
    });
});
