# 5. Printable HTML reports before server-side PDF

**Status:** accepted (2026-12-11)

## Context

`spatie-laravel-pdf` renders through a browser engine. We haven't verified that a headless browser is available on
Laravel Cloud, and self-hosters may not want one in their image.

## Decision

Ship print-optimized HTML reports (repeated table headers, page margins, a light print theme) that users save as PDF
from the browser. Evaluate server-side PDF separately, tested in the target environment.

## Consequences

No extra binaries for the first release. Page numbering depends on the browser's print settings.
