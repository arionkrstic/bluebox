# Cube lettering · 2026-12-23

Design branch based on `ba4f359b56f4c37e94ba490ef12f29e4567779b8`. Linux: parsed both `docs/marks/*.svg` with ElementTree. Each has four named paths (top, left, right, lue), no fonts or linked imagery. The lettering uses the right face matrix before local spacing adjustments. Rasterized with librsvg and Cairo at 24, 64, 512 and 2048 px; nonempty alpha bounds stayed inside each canvas. Reviewed the art on white and charcoal. Small-size checks establish bounds, not legibility at tray size. No runtime or workspace changes.
