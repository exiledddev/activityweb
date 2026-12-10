# Concept: nativecompute.net look (branch `concept/ncf`)

A concept only. Not for `main`.

actiVIty restyled to match the NativeCompute website (`exiledddev/nativecomputeWeb`, branch `discord-launch`, `assets/css/site.css`): white grid paper, ink `#0e0e10`, gray `#f1f1f2` tiles, one coral `#ff5a1f`, Syne for big uppercase titles and DM Sans for text, pill-and-orb buttons, a slanted dark zone, parallelogram feature cards and a grainy closing band. The dark cast uses the site's own dark-zone values.

- `web/src/concept-ncf.css` re-points the NCF role variables (so every page follows) and holds the `.nc-*` classes. Imported from `web/src/app.css`.
- `web/src/lib/concept-ncf/shape.ts`: Svelte actions ported from the site's `shape.js` (`goo`, `edge`, `pband`, `notch`, `fitLines`, `fitWidth`).
- `web/src/lib/concept-ncf/OrbButton.svelte`: the pill-and-orb link button.
- `web/src/lib/concept-ncf/fonts/`: Syne and DM Sans (SIL OFL 1.1, licences beside them).
- Restyled: `AppShell.svelte` (header, footer), `PageHeader.svelte`, the home page, and the `ui/` Button, Card, Tabs and Input.

This breaks several house rules on purpose (hex colours, uppercase display type, clip-path shapes), because the target design uses them.
