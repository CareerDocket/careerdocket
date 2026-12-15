/** The project's public repository. Hosts of CareerDocket itself always come from shared props, never from here. */
export const REPOSITORY = 'https://github.com/CareerDocket/careerdocket';

/** A file on the stable `main` branch of the repository. */
export function repositoryFile(path: string): string {
    return `${REPOSITORY}/blob/main/${path}`;
}

export const ISSUES = `${REPOSITORY}/issues`;
export const NEW_ISSUE = `${REPOSITORY}/issues/new/choose`;
