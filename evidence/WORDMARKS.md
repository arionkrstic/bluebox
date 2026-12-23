# Cube wordmarks · 2026-12-23

Standalone design exploration on 632f182. No runtime, identifiers or installed marks changed. The [eight editable SVGs](../docs/marks/wordmarks/) include independent named outlines for the cube and the lettering. They need no font or external images.

| Beside the name | Worked into the name |
| --- | --- |
| [Courier](../docs/marks/wordmarks/01-Courier.svg) — the box itself is a speech bubble. | [Facet](../docs/marks/wordmarks/05-Facet.svg) — a solid cube replaces the o. |
| [Hatch](../docs/marks/wordmarks/02-Hatch.svg) — a lid floats above an open box. | [Block](../docs/marks/wordmarks/06-Block.svg) — the first B is cut through the front face. |
| [Ribbon](../docs/marks/wordmarks/03-Ribbon.svg) — angular bands imply the three faces. | [Orbit](../docs/marks/wordmarks/07-Orbit.svg) — a small cube leaves the top of the x. |
| [Stack](../docs/marks/wordmarks/04-Stack.svg) — two layers frame a raised inner box. | [Channel](../docs/marks/wordmarks/08-Channel.svg) — a nested cube sits in the blue half of the name. |

Linux: parsed SVGs, checked distinct IDs and path-only artwork, then rendered via librsvg and Cairo. Compared light and dark lettering at 112 and 210 px wide and on large boards. Improved contrast on the blue suffix for dark backgrounds. Replaced a shadowed initial with a box to make the first letter legible as a separate icon. Very fine detail such as the inner cube is less clear at small sizes. Standalone transparent icon bounds checked at 24, 64, 512 and 2048 px. Alpha and padding checked on 3200 px transparent wordmarks. The delivery archive contains three comparison sheets and 24 SVG/PNG pairs. Extracted into fresh scratch, checked names and bytes against the exports and verified PNG integrity. Generated variants are review assets outside this branch. No app tests or claims of a selected identity.

## Selection · 2026-12-23

Facet is the approved identity. The three vectors under `assets/brand/` match the original SVG exports byte for byte. The light version also matches `05-Facet.svg`. The dark version changes only the lettering color. Both match the comparison sheet inside the painted bounds at 112 and 210 px wide. Fresh librsvg renders matched all original RGBA pixels at 3200 px wide for both wordmarks and 2048 px square for the icon. Verified file names, archive integrity and bytes for the selected six-file export. Application integration is separate.
