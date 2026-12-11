# GitHub Copilot instructions

Follow `AGENTS.md` at the repository root. It is the single source of CareerDocket's development rules; this file only
points to it so the instructions can't drift apart.

The rules most often missed:

- Scope every query by the signed-in user's `user_id` and authorize bound records with the model's `*Policy::manage`.
- Application-owned tables use UUIDv7 keys; identifiers are strings in TypeScript.
- Verify Laravel for Rust and Spatie APIs against the installed versions' docs; don't infer them from Laravel PHP.
- Never put real job-search data, credentials or personal details in code, tests or prompts.
- Report only checks you actually ran.
