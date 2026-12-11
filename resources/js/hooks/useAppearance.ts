import { useEffect } from 'react';

/** Applies the account's light, dark or system appearance to the document. */
export function useAppearance(appearance: string | undefined) {
    useEffect(() => {
        const media = window.matchMedia('(prefers-color-scheme: dark)');
        const apply = () => {
            const dark = appearance === 'dark' || (appearance !== 'light' && media.matches);
            document.documentElement.classList.toggle('dark', dark);
        };
        apply();
        media.addEventListener('change', apply);
        return () => media.removeEventListener('change', apply);
    }, [appearance]);
}
