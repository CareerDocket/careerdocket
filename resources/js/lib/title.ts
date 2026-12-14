// The same entities the framework's HTML escaping (laravel-rust-core `html.rs`) produces.
const entities: Record<string, string> = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#039;' };

function escapeHtml(text: string): string {
    return text.replace(/[&<>"']/g, (character) => entities[character]);
}

/**
 * Adds the application's name (APP_NAME) to a bare page title, as App, Accounts and Admin pages set them. Titles the
 * server already formatted (the Website's) arrive HTML-encoded, so they are recognized with the name in either form.
 */
export function formatTitle(title: string, name: string): string {
    if (!name || !title) {
        return title || name;
    }

    const formatted = [name, escapeHtml(name)].some((form) => title === form || title.endsWith(` · ${form}`));

    return formatted ? title : `${title} · ${name}`;
}
