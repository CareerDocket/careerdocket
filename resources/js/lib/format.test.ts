import { describe, expect, it } from 'vite-plus/test';

import { days, formatDate, percent, toLocalInput } from './format';

describe('formatDate', () => {
    it('keeps a calendar date on the same day in every timezone', () => {
        const formatted = formatDate('2027-01-05');

        expect(formatted).toMatch(/5/);
        expect(formatted).toMatch(/2027/);
    });

    it('shows a dash for a missing date', () => {
        expect(formatDate(null)).toBe('—');
    });
});

describe('toLocalInput', () => {
    it("converts an instant to the user's wall-clock time", () => {
        expect(toLocalInput('2026-12-01T05:30:00Z', 'America/Chicago')).toBe('2026-11-30T23:30');
        expect(toLocalInput('2026-12-01T05:30:00Z', 'UTC')).toBe('2026-12-01T05:30');
    });
});

describe('percent', () => {
    it('reports a missing rate as not applicable rather than zero', () => {
        expect(percent(null)).toBe('n/a');
        expect(percent(0)).toBe('0%');
    });
});

describe('days', () => {
    it('pluralizes', () => {
        expect(days(1)).toBe('1 day');
        expect(days(2.5)).toBe('2.5 days');
        expect(days(null)).toBe('—');
    });
});
