/** Restricted native light-DOM fixture capture. Requires an opt-in runner build and TURBO_DOM_RASTER=1. */
export interface DOMRasterOptions {
  /** Effective static CSS; style imports are stubbed and are not collected automatically. */
  css: string;
  /** Fixed CSS-pixel viewport; scale is 1. Maximum 4,194,304 pixels. */
  viewport: { width: number; height: number };
}
/** Freeze synchronously, then paint a PNG in a later microtask (not a background worker). */
export function captureDOM(document: Document, options: DOMRasterOptions): Promise<Uint8Array>;
