// Engine rejection notifications do not observe Promise.then or change rejection identity.
const __ttUnhandledPending = new Map();
const __ttUnhandledOwners = new Set();
const __ttUnhandledCallbacks = new WeakMap();
let __ttUnhandledNotified = new WeakSet();
let __ttUnhandledHandled = [];
let __ttUnhandledErrors = [];
function __ttUnhandledOwner(frame = globalThis.__ttUnhandledFrameGet?.()) {
  const owner = frame && frame.__ttUnhandledOwner;
  return owner && owner.generation === __loop.gen ? owner : undefined;
}
function __ttEnterUnhandledTest(run, t, chain) {
  if (!globalThis.__ttJestProject) return;
  const previous = globalThis.__ttUnhandledFrameGet();
  const owner = { run, seq: t.seq, label: chain.map(s => s.name).filter(Boolean).concat(t.name).join(' > '), previous, generation: __loop.gen, errors: [] };
  run.unhandledOwner = owner;
  __ttUnhandledOwners.add(owner);
  globalThis.__ttUnhandledFrameSet({ ...previous, __ttUnhandledOwner: owner });
}
function __ttCaptureUnhandledContext(callback) {
  if (!globalThis.__ttJestProject) return callback;
  const frame = globalThis.__ttUnhandledFrameGet();
  if (!__ttUnhandledOwner(frame)) return callback;
  const captured = function(...args) {
    const previous = globalThis.__ttUnhandledFrameGet();
    globalThis.__ttUnhandledFrameSet(frame);
    try { return callback.apply(this, args); }
    finally { globalThis.__ttUnhandledFrameSet(previous); }
  };
  __ttUnhandledCallbacks.set(captured, frame);
  return captured;
}
function __ttPromiseRejection(event, promise, reason, frame) {
  if (event === 0) {
    __ttUnhandledPending.set(promise, { reason, owner: __ttUnhandledOwner(frame), notified: false });
  } else {
    __ttUnhandledPending.delete(promise);
    if (__ttUnhandledNotified.has(promise)) __ttUnhandledHandled.push(promise);
  }
}
function __ttEmitUnhandled(event, ...args) {
  // Jest listens on the parent process, not its sandbox process EventEmitter.
  if (globalThis.__ttJestProject) return false;
  const handled = typeof process.listenerCount === 'function' && process.listenerCount(event) > 0;
  if (handled) process.emit(event, ...args);
  return handled;
}
function __ttUnhandledText(error) {
  try { return __failMessage(error); } catch { return 'Unhandled error could not be formatted'; }
}
function __ttCallbackUnhandledOwner(callback) {
  const frame = callback && __ttUnhandledCallbacks.get(callback);
  return frame ? __ttUnhandledOwner(frame) : __ttUnhandledOwner();
}
function __ttReportUnhandledException(error, callback) {
  let handled = false;
  try { handled = __ttEmitUnhandled('uncaughtException', error); }
  catch (listenerError) { error = listenerError; }
  const owner = __ttCallbackUnhandledOwner(callback);
  if (globalThis.__ttJestProject && owner) owner.errors.push(error);
  else if (!handled || globalThis.__ttJestProject) __ttUnhandledErrors.push(__ttUnhandledText(error));
}
function __ttNotifyUnhandled(promise, entry) {
  entry.notified = true;
  __ttUnhandledNotified.add(promise);
  let handled = false;
  try { handled = __ttEmitUnhandled('unhandledRejection', entry.reason, promise); }
  catch (error) { __ttReportUnhandledException(error); }
  if (!globalThis.__ttJestProject && !handled) __ttUnhandledErrors.push(__ttUnhandledText(entry.reason));
}
function __ttFlushUnhandledRejections() {
  for (const [promise, entry] of __ttUnhandledPending) {
    if (!entry.notified) __ttNotifyUnhandled(promise, entry);
    if (!globalThis.__ttJestProject) __ttUnhandledPending.delete(promise);
  }
  const handled = __ttUnhandledHandled;
  __ttUnhandledHandled = [];
  for (const promise of handled) {
    try { __ttEmitUnhandled('rejectionHandled', promise); } catch (error) { __ttReportUnhandledException(error); }
  }
}
function __ttHasUnhandled(owner) {
  if (!owner) return false;
  if (owner.errors.length) return true;
  return Array.from(__ttUnhandledPending.values()).some(entry => entry.owner === owner);
}
function __ttTakeUnhandled(owner) {
  const errors = owner.errors.splice(0);
  for (const [promise, entry] of __ttUnhandledPending) {
    if (entry.owner !== owner) continue;
    errors.push(entry.reason);
    __ttUnhandledPending.delete(promise);
  }
  return errors;
}
async function __ttFinishUnhandledAttempt(run) {
  const owner = run.unhandledOwner;
  if (!__ttHasUnhandled(owner)) return;
  // nextTick handlers run outside V8's Promise checkpoint; only affected tests yield a turn.
  await new Promise(resolve => __realTimers.setTimeout(resolve, 0));
  for (const error of __ttTakeUnhandled(owner)) run.failWith(error);
}
function __ttExitUnhandledTest(run) {
  const owner = run.unhandledOwner;
  if (owner) globalThis.__ttUnhandledFrameSet(owner.previous);
}
function __ttLateUnhandledTest(summary, owner, errors) {
  const record = summary.tests.find(test => test.seq === owner.seq);
  if (!record) { __ttUnhandledErrors.push(...errors.map(__ttUnhandledText)); return; }
  if (record.status === 'passed') { record.status = 'failed'; summary.passed--; summary.failed++; }
  const messages = errors.map(__ttUnhandledText);
  record.message = [record.message, ...messages].filter(Boolean).join('\n');
  record.failure_messages = [...record.failure_messages || [], ...errors.map(__failureMessage)];
  record.errors = [...record.errors || [], ...errors.map(__errorInfo)];
  summary.failures.push(...messages.map(message => `${owner.label}: ${message}`));
}
function __ttUnhandledSummary(summary) {
  __ttFlushUnhandledRejections();
  if (globalThis.__ttJestProject) {
    for (const owner of __ttUnhandledOwners) {
      const errors = __ttTakeUnhandled(owner);
      if (errors.length) __ttLateUnhandledTest(summary, owner, errors);
    }
    for (const entry of __ttUnhandledPending.values()) __ttUnhandledErrors.push(__ttUnhandledText(entry.reason));
  }
  if (globalThis.__ttJestProject) __jestFileMessage(summary);
  summary.unhandled_errors = __ttUnhandledErrors.slice();
  __ttUnhandledPending.clear();
  __ttUnhandledOwners.clear();
}
function __ttResetUnhandled() {
  if (globalThis.__ttJestProject) {
    const frame = globalThis.__ttUnhandledFrameGet();
    if (frame && frame.__ttUnhandledOwner) {
      const { __ttUnhandledOwner, ...rest } = frame;
      globalThis.__ttUnhandledFrameSet(Object.keys(rest).length ? rest : undefined);
    }
  }
  __ttUnhandledPending.clear(); __ttUnhandledOwners.clear();
  __ttUnhandledNotified = new WeakSet(); __ttUnhandledHandled = []; __ttUnhandledErrors = [];
}
globalThis.__ttPromiseRejection = __ttPromiseRejection;
globalThis.__ttFlushUnhandledRejections = __ttFlushUnhandledRejections;
globalThis.__ttUnhandledSummary = __ttUnhandledSummary;
