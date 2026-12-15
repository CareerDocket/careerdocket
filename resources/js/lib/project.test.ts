import { describe, expect, it } from 'vite-plus/test';

import { REPOSITORY, repositoryFile } from './project';

describe('repositoryFile', () => {
    it('links to files on the stable branch of the public repository', () => {
        expect(REPOSITORY).toBe('https://github.com/CareerDocket/careerdocket');
        expect(repositoryFile('CONTRIBUTING.md')).toBe(
            'https://github.com/CareerDocket/careerdocket/blob/main/CONTRIBUTING.md',
        );
    });
});
