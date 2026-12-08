// Shared HTTP/HTTPS Agent state. Transport ownership remains in the HTTP host.
function __agentSettings(options) {
  return { keepAlive: options.keepAlive || false, keepAliveMsecs: options.keepAliveMsecs || 1000,
    maxSockets: options.maxSockets || __Agent.defaultMaxSockets, maxFreeSockets: options.maxFreeSockets || 256,
    maxTotalSockets: __agentMaxTotal(options.maxTotalSockets), scheduling: options.scheduling || 'lifo' };
}
function __agentName(options) {
  let name = (options.host || 'localhost') + ':' + (options.port || '') + ':' + (options.localAddress || '');
  if (options.family === 4 || options.family === 6) name += ':' + options.family;
  return name;
}
function __agentMaxTotal(value) {
  if (value === undefined) return Infinity;
  if (typeof value !== 'number') throw Object.assign(new TypeError('maxTotalSockets must be a number'), {code:'ERR_INVALID_ARG_TYPE'});
  if (Number.isNaN(value) || value < 1) throw Object.assign(new RangeError('maxTotalSockets must be at least one'), {code:'ERR_OUT_OF_RANGE'});
  return value;
}
class __AgentState extends __EventEmitter {
  constructor(options) {
    super(); this.options = { __proto__: null, ...options, path: null };
    if (this.options.noDelay === undefined) this.options.noDelay = true;
    Object.assign(this, __agentSettings(this.options));
    if (!['fifo', 'lifo'].includes(this.scheduling)) throw Object.assign(new TypeError('Invalid Agent scheduling'), { code: 'ERR_INVALID_ARG_VALUE' });
    this.protocol = this.options.protocol || 'http:'; this.defaultPort = this.options.defaultPort || 80; this.totalSocketCount = 0;
    this.sockets = Object.create(null); this.freeSockets = Object.create(null); this.requests = Object.create(null);
  }
  destroy() { for (const set of [this.freeSockets,this.sockets]) for (const sockets of Object.values(set)) for (const socket of sockets) socket.destroy(); }
  getName(options = {}) { return __agentName(options); }
  addRequest() { throw __streamError('ERR_HTTP_UNSUPPORTED_AGENT', 'Direct Agent.addRequest is not supported'); }
  createConnection() { throw __streamError('ERR_HTTP_UNSUPPORTED_AGENT', 'Direct Agent.createConnection is not supported'); }
}

const __agentConstruct = Reflect.construct;
function __agentConstructor(State) {
  function Agent(options) { return __agentConstruct(State, [options], new.target || Agent); }
  Object.setPrototypeOf(Agent, State);
  Agent.prototype = State.prototype;
  Object.defineProperty(Agent.prototype, 'constructor', {value:Agent, writable:true, configurable:true});
  return Agent;
}
const __Agent = __agentConstructor(__AgentState);
__Agent.defaultMaxSockets = Infinity;
