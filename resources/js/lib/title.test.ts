import { describe, expect, it } from 'vite-plus/test';

import { formatTitle } from './title';

describe('formatTitle', () => {
    it('adds the product name to bare titles', () => {
        expect(formatTitle('Dashboard')).toBe('Dashboard · CareerDocket');
    });

    it('leaves titles the server already formatted alone', () => {
        expect(formatTitle('Features · CareerDocket')).toBe('Features · CareerDocket');
        expect(formatTitle('CareerDocket')).toBe('CareerDocket');
    });

    it('uses the product name alone when there is no title', () => {
        expect(formatTitle('')).toBe('CareerDocket');
    });
});
