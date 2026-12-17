# Canvas mock helpers (opt-in)

`TURBO_CANVAS_MOCK=1 turbo-test --environment turbo-dom` adds recorder helpers to
SDK `canvas.getContext('2d')` objects. `true` also enables it; `0`/`false` disable it.
Other values fail. Package discovery never enables this option.

```js
const canvas = document.createElement('canvas')
const ctx = canvas.getContext('2d')
ctx.fillRect(1, 2, 3, 4)
expect(ctx.fillRect).toHaveBeenCalledWith(1, 2, 3, 4)
expect(ctx.__getDrawCalls()[0].props).toEqual({ x: 1, y: 2, width: 3, height: 4 })
ctx.__clearEvents()
```

The recorder wraps the SDK context, not a second canvas implementation. Native
state, fonts, operation recording, return values and thrown errors remain in use.
Repeated `getContext` calls return the same context. Existing installed canvas
mocks keep their own contexts and helper implementations.

| Surface | Support |
| --- | --- |
| Method spies | Native own methods use runner `vi.fn` spies in both modes |
| Event helpers | `__getEvents`, `__getDrawCalls`, `__getPath`; shallow copies |
| Clear helpers | `__clearEvents`, `__clearDrawCalls`, `__clearPath` |
| Rectangle/path events | Named primitive arguments; fill/stroke copy the current recorded path |
| State setters | Record the value read back from the SDK setter |
| Transform metadata | Numeric translate/scale/rotate/transform/setTransform, save/restore/resetTransform |
| Other native calls | Delegated; recorder uses an `args` array when no named schema exists |
| Clipping region helper | Explicit unsupported error; use the real installed mock |

This is useful recorder compatibility, not complete jest-canvas-mock emulation.
Object-form transforms, Path2D fill/stroke/clip snapshots and roundRect snapshots
throw explicit recorder-unsupported errors before native delegation. Zero-argument
setTransform resets recorded identity; six-number transforms are tracked.
Argument coercion details and every upstream event schema are outside the matched
snapshot subset. Native argument
validation applies: the tested DOM candidate accepts a negative `arc` radius,
where pinned upstream mocks throw. This option does not silently substitute the
mock's canvas engine to change that result. Native canvas coverage belongs to
`turbo-dom`; this runner feature only records calls.

The ordinary tested SDK uses content-dependent readback for operations outside
its exact pixel subset. Raster callbacks/rendering are a separate existing
opt-in. Enabling this recorder does not enable raster work or claim browser pixel
parity. WebGL and OffscreenCanvas are not decorated.

Use the clear helpers to reset their respective records. `vi.clearAllMocks()`
clears spy calls, independently of event history. `vi.resetAllMocks()` removes
spy implementations, as it does for explicit `vi.fn` mocks; it does not reset
native canvas state. A fresh canvas supplies fresh helpers. Normal isolated test
files get fresh environments. With `isolate:false`, kept contexts/history remain
kept; repeated installer calls neither clear the DOM nor erase their history.

See [the pinned oracle fixture](../tests/data/plugin_canvas_axe_oracle/README.md)
and [validation scope](evidence/plugins-canvas-axe/README.md).
