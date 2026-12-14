import { describe, expect, it } from 'vite-plus/test';

import { formatTitle } from './title';

describe('formatTitle', () => {
    it('adds the application name to bare titles', () => {
        expect(formatTitle('Dashboard', 'CareerDocket')).toBe('Dashboard · CareerDocket');
    });

    it('leaves titles the server already formatted alone', () => {
        expect(formatTitle('Features · CareerDocket', 'CareerDocket')).toBe('Features · CareerDocket');
        expect(formatTitle('CareerDocket', 'CareerDocket')).toBe('CareerDocket');
    });

    it('recognizes HTML-encoded names in server titles', () => {
        expect(formatTitle('Features · Career &amp; Docket', 'Career & Docket')).toBe('Features · Career &amp; Docket');
        expect(formatTitle('Features · Docket&#039;s', "Docket's")).toBe('Features · Docket&#039;s');
        expect(formatTitle('Features · &quot;Docket&quot; &lt;3', '"Docket" <3')).toBe(
            'Features · &quot;Docket&quot; &lt;3',
        );
        expect(formatTitle('Dashboard', 'Career & Docket')).toBe('Dashboard · Career & Docket');
    });

    it('falls back when either part is missing', () => {
        expect(formatTitle('', 'CareerDocket')).toBe('CareerDocket');
        expect(formatTitle('Dashboard', '')).toBe('Dashboard');
    });
});
