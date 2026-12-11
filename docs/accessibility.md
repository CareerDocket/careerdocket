# Accessibility

CareerDocket targets WCAG 2.2 Level AA. It has **not** had a formal accessibility audit, and makes no compliance claim.

Implemented:

- Semantic landmarks, a skip link, one `h1` per page and labeled navigation regions with `aria-current`.
- Every form control has a visible label; hints and validation errors are linked with `aria-describedby` and
  `aria-invalid`.
- Visible focus outlines (3px) on all interactive elements; reduced-motion preference respected.
- Status badges always include text; color is reinforcement only.
- Charts are single-hue bar charts with the value printed beside each bar, a screen-reader table, and a "Show as a table"
  alternative.
- Toasts and flash messages are announced through a polite live region.
- Light, dark and system appearance; reports always print in high-contrast light mode.
- All actions work with a keyboard; there's no drag and drop.

Planned: automated checks (axe) in CI, a recorded manual keyboard and screen-reader review, and contrast verification
of the dark theme.
