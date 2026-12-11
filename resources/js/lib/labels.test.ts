import { describe, expect, it } from 'vite-plus/test';

import { applicationStatuses, closedStatuses, label, responseTypes } from './labels';

describe('label', () => {
    it('uses the defined label', () => {
        expect(label(applicationStatuses, 'under_review')).toBe('Under review');
    });

    it('falls back to readable words for values the server adds later', () => {
        expect(label(applicationStatuses, 'phone_screen_booked')).toBe('Phone screen booked');
    });

    it('shows a dash for missing values', () => {
        expect(label(applicationStatuses, null)).toBe('—');
    });
});

describe('status labels', () => {
    it('names every closed status', () => {
        for (const status of closedStatuses) {
            expect(applicationStatuses[status]).toBeDefined();
        }
    });

    it('never describes silence or automation as a human response', () => {
        expect(responseTypes.automated).not.toMatch(/human/i);
        expect(responseTypes.unclassified).not.toMatch(/human/i);
    });
});
