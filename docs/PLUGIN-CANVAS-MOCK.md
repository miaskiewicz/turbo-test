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
mocks keep their own contexts, constructors and helper implementations. Under
this flag, genuine captured host DOMMatrix/DOMMatrixReadOnly arguments are
forwarded as six scalar values to setTransform. This bridges installed mocks'
private matrix class checks without replacing any public matrix constructor.
A class-prototype adapter runs before the installed mock binds its own spies;
spy identity, original argument history, queued implementations, custom overrides
and each framework's reset/restore behavior stay authoritative.

| Surface | Support |
| --- | --- |
| Method spies | Native own methods use runner `vi.fn` spies in both modes |
| Event helpers | `__getEvents`, `__getDrawCalls`, `__getPath`; shallow copies |
| Clear helpers | `__clearEvents`, `__clearDrawCalls`, `__clearPath` |
| Rectangle/path events | Named primitive arguments; fill/stroke copy the current recorded path |
| State setters | Record the value read back from the SDK setter |
| Transform metadata | Numeric transforms and captured host DOMMatrix/ReadOnly; save/restore/resetTransform |
| Other native calls | Delegated; recorder uses an `args` array when no named schema exists |
| Clipping region helper | Explicit unsupported error; use the real installed mock |

This is useful recorder compatibility, not complete jest-canvas-mock emulation.
Unknown object-form transforms, Path2D fill/stroke/clip snapshots and roundRect
snapshots throw explicit recorder-unsupported errors before native delegation.
Captured host DOMMatrix/ReadOnly objects are supported and retain their original
outer spy arguments; installed package-private matrix objects keep their own path. Zero-argument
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
clears spy calls, independently of event history. Reset/restore follow the framework's actual mock contract: Vitest function
mocks return to their initial implementation; Jest function mocks may become
unimplemented. The adapter does not resurrect a cleared implementation or reset
native canvas state. A fresh canvas supplies fresh helpers. Normal isolated test
files get fresh environments. With `isolate:false`, kept contexts/history remain
kept; repeated installer calls neither clear the DOM nor erase their history.

See [the pinned oracle fixture](../tests/data/plugin_canvas_axe_oracle/README.md)
and [validation scope](evidence/plugins-canvas-axe/README.md).

## Setup and troubleshooting

The recorder needs a standard build containing the real DOM canvas SDK, not a
project canvas mock package. Run the command above and put the example in a test.
For an installed mock, keep its normal setup import; this flag does not load it.
A recorder-unsupported error identifies an operation outside the documented subset;
use the installed mock when its event schema is required. Missing pixel fidelity
is not fixed by event recording: raster capture is a separate mode. Clearing spy
calls does not clear recorded events or native drawing state.
