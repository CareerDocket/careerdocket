// Fails when an npm dependency in package-lock.json uses a licence outside the project's allowlist.
// The allowlist matches docs/dependencies.md#licence-allowlist.
import { readFileSync } from 'node:fs';

const allowed = new Set([
    'MIT',
    'MIT-0',
    'ISC',
    'Apache-2.0',
    'BSD-2-Clause',
    'BSD-3-Clause',
    '0BSD',
    'MPL-2.0',
    'CC0-1.0',
]);

const lock = JSON.parse(readFileSync(new URL('../../package-lock.json', import.meta.url), 'utf8'));
const problems = [];

for (const [path, info] of Object.entries(lock.packages ?? {})) {
    if (path === '' || info.link) continue;

    const licence = info.license ?? 'UNKNOWN';
    const options = licence.replace(/[()]/g, '').split(/\s+OR\s+/);

    if (!options.some((option) => allowed.has(option.trim()))) {
        problems.push(`${path.replace(/^.*node_modules\//, '')}: ${licence}`);
    }
}

if (problems.length > 0) {
    console.error(`Dependencies with licences outside the allowlist:\n${problems.join('\n')}`);
    process.exit(1);
}

console.log(`All ${Object.keys(lock.packages).length - 1} npm packages use allowed licences.`);
