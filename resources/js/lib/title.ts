/** The product name in page titles. Fixed rather than read from APP_NAME, so titles never need escaping. */
export const PRODUCT_NAME = 'CareerDocket';

const suffix = ` · ${PRODUCT_NAME}`;

/** Adds the product name to a bare page title, leaving titles the server already formatted unchanged. */
export function formatTitle(title: string): string {
    if (!title || title === PRODUCT_NAME) {
        return PRODUCT_NAME;
    }

    return title.endsWith(suffix) ? title : `${title}${suffix}`;
}
