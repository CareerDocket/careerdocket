import { usePage } from '@inertiajs/react';

import type { SharedProps } from '@/types';

export function useClock(): { now: string; today: string } {
    return usePage<SharedProps>().props.clock;
}

export function useTimezone(): string {
    return usePage<SharedProps>().props.auth.preferences?.timezone ?? 'UTC';
}

/** Formats a calendar date (YYYY-MM-DD) without shifting it across timezones. */
export function formatDate(value: string | null | undefined): string {
    if (!value) return '—';
    const [year, month, day] = value.split('-').map(Number);
    return new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeZone: 'UTC' }).format(
        new Date(Date.UTC(year, month - 1, day)),
    );
}

export function formatDateTime(value: string | null | undefined, timezone: string): string {
    if (!value) return '—';
    try {
        return new Intl.DateTimeFormat(undefined, {
            dateStyle: 'medium',
            timeStyle: 'short',
            timeZone: timezone,
        }).format(new Date(value));
    } catch {
        return new Date(value).toISOString();
    }
}

/** The `YYYY-MM-DDTHH:mm` value a datetime-local input expects, in the given timezone. */
export function toLocalInput(value: string, timezone: string): string {
    const date = new Date(value);
    const parts = Object.fromEntries(
        new Intl.DateTimeFormat('en-CA', {
            timeZone: timezone,
            year: 'numeric',
            month: '2-digit',
            day: '2-digit',
            hour: '2-digit',
            minute: '2-digit',
            hourCycle: 'h23',
        })
            .formatToParts(date)
            .map((part) => [part.type, part.value]),
    );
    return `${parts.year}-${parts.month}-${parts.day}T${parts.hour}:${parts.minute}`;
}

export function percent(value: number | null): string {
    return value === null ? 'n/a' : `${value}%`;
}

export function days(value: number | null | undefined): string {
    if (value === null || value === undefined) return '—';
    return `${value} ${value === 1 ? 'day' : 'days'}`;
}

export function money(amount: string | null, currency: string | null): string {
    if (!amount) return '';
    try {
        return new Intl.NumberFormat(undefined, {
            style: 'currency',
            currency: currency ?? 'USD',
            maximumFractionDigits: 2,
        }).format(Number(amount));
    } catch {
        return `${amount} ${currency ?? ''}`.trim();
    }
}
