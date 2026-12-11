import { useState } from 'react';

interface Row {
    label: string;
    value: number;
}

/**
 * A single-series horizontal bar chart with a hover/focus tooltip and a table alternative.
 * One hue only: identity comes from the row labels, never from color...
 */
export function BarChart({ title, rows, unit = '' }: { title: string; rows: Row[]; unit?: string }) {
    const [active, setActive] = useState<number | null>(null);
    const max = Math.max(1, ...rows.map((row) => row.value));

    if (rows.length === 0) {
        return <p className="text-sm text-slate-600 dark:text-slate-400">No data recorded for this period yet.</p>;
    }

    return (
        <figure>
            <figcaption className="sr-only">{title}</figcaption>
            <ul className="flex flex-col gap-2" aria-hidden="true">
                {rows.map((row, index) => (
                    <li
                        key={row.label}
                        className="relative grid grid-cols-[minmax(6rem,12rem)_1fr_auto] items-center gap-3 text-sm"
                        onMouseEnter={() => setActive(index)}
                        onMouseLeave={() => setActive(null)}
                    >
                        <span className="truncate text-slate-700 dark:text-slate-300">{row.label}</span>
                        <span className="h-3 rounded-sm bg-slate-100 dark:bg-slate-800">
                            <span
                                className="block h-3 rounded-r-[4px] bg-brand-600 dark:bg-brand-100"
                                style={{ width: `${(row.value / max) * 100}%`, minWidth: row.value > 0 ? '2px' : 0 }}
                            />
                        </span>
                        <span className="tabular-nums text-slate-800 dark:text-slate-200">{row.value}</span>
                        {active === index && (
                            <span className="pointer-events-none absolute -top-8 left-1/3 z-10 rounded bg-slate-900 px-2 py-1 text-xs text-white shadow dark:bg-white dark:text-slate-900">
                                {row.label}: {row.value}
                                {unit}
                            </span>
                        )}
                    </li>
                ))}
            </ul>
            <details className="mt-3 text-sm">
                <summary className="cursor-pointer text-slate-700 dark:text-slate-300">Show as a table</summary>
                <table className="mt-2 w-full text-left">
                    <caption className="sr-only">{title}</caption>
                    <thead>
                        <tr>
                            <th scope="col" className="py-1 pr-4">
                                Category
                            </th>
                            <th scope="col" className="py-1">
                                Value
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        {rows.map((row) => (
                            <tr key={row.label}>
                                <td className="py-1 pr-4">{row.label}</td>
                                <td className="py-1 tabular-nums">
                                    {row.value}
                                    {unit}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </details>
            <table className="sr-only">
                <caption>{title}</caption>
                <tbody>
                    {rows.map((row) => (
                        <tr key={row.label}>
                            <th scope="row">{row.label}</th>
                            <td>{row.value}</td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </figure>
    );
}
