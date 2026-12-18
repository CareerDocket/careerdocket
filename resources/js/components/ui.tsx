import { Link, router } from '@inertiajs/react';
import type {
    ButtonHTMLAttributes,
    InputHTMLAttributes,
    ReactNode,
    SelectHTMLAttributes,
    TextareaHTMLAttributes,
} from 'react';
import { useId } from 'react';

import type { Choice, PaginationLink } from '@/types';

const buttonStyles = {
    primary: 'bg-brand-700 text-white hover:bg-brand-800 dark:bg-brand-600 dark:hover:bg-brand-700 disabled:opacity-60',
    secondary:
        'border border-slate-300 bg-white text-slate-800 hover:bg-slate-100 dark:border-slate-600 dark:bg-slate-900 dark:text-slate-100 dark:hover:bg-slate-800',
    danger: 'bg-red-700 text-white hover:bg-red-800 disabled:opacity-60',
};

type Variant = keyof typeof buttonStyles;

const base = 'inline-flex items-center justify-center gap-2 rounded-md px-3.5 py-2 text-sm font-medium';

export function Button({
    variant = 'primary',
    className = '',
    ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: Variant }) {
    return <button type="submit" {...props} className={`${base} ${buttonStyles[variant]} ${className}`} />;
}

export function LinkButton({
    href,
    variant = 'secondary',
    children,
}: {
    href: string;
    variant?: Variant;
    children: ReactNode;
}) {
    return (
        <Link href={href} className={`${base} ${buttonStyles[variant]}`}>
            {children}
        </Link>
    );
}

export function TextLink({ href, children }: { href: string; children: ReactNode }) {
    return (
        <Link
            href={href}
            className="font-medium text-brand-700 underline underline-offset-2 hover:text-brand-800 dark:text-brand-100"
        >
            {children}
        </Link>
    );
}

/** Deletes a record after the user confirms. */
export function DeleteButton({ href, label = 'Delete', confirm }: { href: string; label?: string; confirm: string }) {
    return (
        <Button
            type="button"
            variant="danger"
            onClick={() => {
                if (window.confirm(confirm)) router.delete(href);
            }}
        >
            {label}
        </Button>
    );
}

const control =
    'block w-full rounded-md border border-slate-300 bg-white px-3 py-2 text-sm text-slate-900 shadow-xs aria-[invalid=true]:border-red-600 dark:border-slate-600 dark:bg-slate-900 dark:text-slate-100';

interface FieldProps {
    label: string;
    error?: string;
    hint?: string;
    required?: boolean;
    children: (props: { id: string; 'aria-invalid': boolean; 'aria-describedby'?: string }) => ReactNode;
}

/** A labeled form control with its hint and validation message announced to screen readers. */
export function Field({ label, error, hint, required, children }: FieldProps) {
    const id = useId();
    const described = [hint ? `${id}-hint` : null, error ? `${id}-error` : null].filter(Boolean).join(' ') || undefined;

    return (
        <div className="flex flex-col gap-1.5">
            <label htmlFor={id} className="text-sm font-medium text-slate-800 dark:text-slate-200">
                {label}
                {required && (
                    <span className="text-red-700 dark:text-red-400" aria-hidden="true">
                        {' '}
                        *
                    </span>
                )}
            </label>
            {hint && (
                <p id={`${id}-hint`} className="text-xs text-slate-600 dark:text-slate-400">
                    {hint}
                </p>
            )}
            {children({ id, 'aria-invalid': Boolean(error), 'aria-describedby': described })}
            {error && (
                <p id={`${id}-error`} className="text-sm text-red-700 dark:text-red-400">
                    {error}
                </p>
            )}
        </div>
    );
}

type Common = { label: string; error?: string; hint?: string };

export function TextField({ label, error, hint, ...props }: Common & InputHTMLAttributes<HTMLInputElement>) {
    return (
        <Field label={label} error={error} hint={hint} required={props.required}>
            {(a11y) => <input type="text" {...props} {...a11y} className={control} />}
        </Field>
    );
}

export function TextArea({ label, error, hint, ...props }: Common & TextareaHTMLAttributes<HTMLTextAreaElement>) {
    return (
        <Field label={label} error={error} hint={hint} required={props.required}>
            {(a11y) => <textarea rows={4} {...props} {...a11y} className={control} />}
        </Field>
    );
}

export function SelectField({
    label,
    error,
    hint,
    options,
    placeholder,
    ...props
}: Common &
    SelectHTMLAttributes<HTMLSelectElement> & { options: Record<string, string> | Choice[]; placeholder?: string }) {
    const entries = Array.isArray(options) ? options.map((o) => [String(o.id), o.label]) : Object.entries(options);

    return (
        <Field label={label} error={error} hint={hint} required={props.required}>
            {(a11y) => (
                <select {...props} {...a11y} className={control}>
                    {placeholder !== undefined && <option value="">{placeholder}</option>}
                    {entries.map(([value, text]) => (
                        <option key={value} value={value}>
                            {text}
                        </option>
                    ))}
                </select>
            )}
        </Field>
    );
}

/** A checkbox whose hint and validation message are announced with it. It is never pre-checked unless asked. */
export function Checkbox({
    label,
    hint,
    error,
    ...props
}: { label: string; hint?: string; error?: string } & InputHTMLAttributes<HTMLInputElement>) {
    const id = useId();

    return (
        <div className="flex flex-col gap-1">
            <div className="flex items-start gap-2">
                <input
                    id={id}
                    type="checkbox"
                    value="1"
                    aria-invalid={error ? true : undefined}
                    aria-describedby={error ? `${id}-error` : undefined}
                    {...props}
                    className="mt-0.5 size-4 rounded border-slate-400 accent-brand-700"
                />
                <label htmlFor={id} className="text-sm text-slate-800 dark:text-slate-200">
                    {label}
                    {hint && <span className="block text-xs text-slate-600 dark:text-slate-400">{hint}</span>}
                </label>
            </div>
            {error && (
                <p id={`${id}-error`} className="text-sm text-red-700 dark:text-red-400">
                    {error}
                </p>
            )}
        </div>
    );
}

export function Card({ title, actions, children }: { title?: string; actions?: ReactNode; children: ReactNode }) {
    return (
        <section className="rounded-lg border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-slate-900">
            {(title || actions) && (
                <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
                    {title && <h2 className="text-base font-semibold">{title}</h2>}
                    {actions && <div className="flex flex-wrap gap-2">{actions}</div>}
                </div>
            )}
            {children}
        </section>
    );
}

export function PageHeader({
    title,
    description,
    actions,
}: {
    title: string;
    description?: string;
    actions?: ReactNode;
}) {
    return (
        <div className="mb-6 flex flex-wrap items-start justify-between gap-4">
            <div>
                <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
                {description && (
                    <p className="mt-1 max-w-3xl text-sm text-slate-600 dark:text-slate-400">{description}</p>
                )}
            </div>
            {actions && <div className="flex flex-wrap gap-2">{actions}</div>}
        </div>
    );
}

export function EmptyState({ title, children, action }: { title: string; children?: ReactNode; action?: ReactNode }) {
    return (
        <div className="rounded-lg border border-dashed border-slate-300 p-8 text-center dark:border-slate-700">
            <h2 className="font-semibold">{title}</h2>
            {children && (
                <div className="mx-auto mt-2 max-w-xl text-sm text-slate-600 dark:text-slate-400">{children}</div>
            )}
            {action && <div className="mt-4">{action}</div>}
        </div>
    );
}

/** A status label in text, with color only as reinforcement. */
export function Badge({
    children,
    tone = 'neutral',
}: {
    children: ReactNode;
    tone?: 'neutral' | 'good' | 'warning' | 'closed';
}) {
    const tones = {
        neutral: 'bg-slate-100 text-slate-800 ring-slate-300 dark:bg-slate-800 dark:text-slate-100 dark:ring-slate-600',
        good: 'bg-emerald-50 text-emerald-900 ring-emerald-300 dark:bg-emerald-950 dark:text-emerald-100 dark:ring-emerald-800',
        warning: 'bg-amber-50 text-amber-900 ring-amber-300 dark:bg-amber-950 dark:text-amber-100 dark:ring-amber-800',
        closed: 'bg-white text-slate-700 ring-slate-300 dark:bg-slate-900 dark:text-slate-300 dark:ring-slate-600',
    };
    return (
        <span
            className={`inline-flex items-center rounded-full px-2 py-0.5 text-xs font-medium ring-1 ring-inset ${tones[tone]}`}
        >
            {children}
        </span>
    );
}

export function Pagination({ links }: { links: PaginationLink[] }) {
    if (links.length <= 3) return null;

    return (
        <nav aria-label="Pagination" className="mt-4 flex flex-wrap gap-1">
            {links.map((link, index) => {
                const text = link.label.replace('&laquo;', '«').replace('&raquo;', '»');
                return link.url ? (
                    <Link
                        key={index}
                        href={link.url}
                        aria-current={link.active ? 'page' : undefined}
                        className={`rounded-md px-3 py-1.5 text-sm ${link.active ? 'bg-brand-700 text-white' : 'border border-slate-300 dark:border-slate-700'}`}
                    >
                        {text}
                    </Link>
                ) : (
                    <span key={index} className="px-3 py-1.5 text-sm text-slate-500">
                        {text}
                    </span>
                );
            })}
        </nav>
    );
}

export function Table({ caption, headers, children }: { caption: string; headers: string[]; children: ReactNode }) {
    return (
        <div className="overflow-x-auto">
            <table className="w-full border-collapse text-left text-sm">
                <caption className="sr-only">{caption}</caption>
                <thead>
                    <tr className="border-b border-slate-200 dark:border-slate-700">
                        {headers.map((header) => (
                            <th
                                key={header}
                                scope="col"
                                className="px-3 py-2 font-semibold text-slate-700 dark:text-slate-300"
                            >
                                {header}
                            </th>
                        ))}
                    </tr>
                </thead>
                <tbody className="divide-y divide-slate-100 dark:divide-slate-800">{children}</tbody>
            </table>
        </div>
    );
}

export function Cell({ children, className = '' }: { children: ReactNode; className?: string }) {
    return <td className={`px-3 py-2 align-top ${className}`}>{children}</td>;
}

export function DescriptionList({ items }: { items: [string, ReactNode][] }) {
    return (
        <dl className="grid gap-x-6 gap-y-3 sm:grid-cols-2">
            {items.map(([term, value]) => (
                <div key={term}>
                    <dt className="text-xs font-medium tracking-wide text-slate-600 uppercase dark:text-slate-400">
                        {term}
                    </dt>
                    <dd className="mt-0.5 text-sm whitespace-pre-line">{value || '—'}</dd>
                </div>
            ))}
        </dl>
    );
}

export function Stat({ label, value, detail }: { label: string; value: ReactNode; detail?: ReactNode }) {
    return (
        <div className="rounded-lg border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-slate-900">
            <p className="text-sm text-slate-600 dark:text-slate-400">{label}</p>
            <p className="mt-1 text-2xl font-semibold tabular-nums">{value}</p>
            {detail && <p className="mt-1 text-xs text-slate-600 dark:text-slate-400">{detail}</p>}
        </div>
    );
}
