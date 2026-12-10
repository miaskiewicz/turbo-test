// HTTPS clients are native and Node-only. The ordinary HTTP path stays unchanged.
class __HttpsSocket extends __HttpSocket {
  setTimeout(delay, callback) {
    if (callback) this.once('timeout', callback);
    const request = this._connection.outgoing;
    if (typeof request?.setTimeout !== 'function') throw __streamError('ERR_HTTP_UNSUPPORTED_TIMEOUT', 'Socket timeouts require a client request');
    if (!this._timeoutForwarder) { this._timeoutForwarder = () => this.emit('timeout'); request.on('timeout', this._timeoutForwarder); }
    request.setTimeout(delay); return this;
  }
}

class __HttpsIncoming extends __HttpIncoming {
  setTimeout(delay, callback) {
    if (callback) this.once('timeout', callback);
    if (!this._timeoutForwarder) { this._timeoutForwarder = () => this.emit('timeout'); this.socket.on('timeout', this._timeoutForwarder); }
    this.socket.setTimeout(delay); return this;
  }
}

class __HttpsAgentState extends __Agent {
  constructor(options) { super(options); this.protocol = 'https:'; this.defaultPort = 443; }
}
const __HttpsAgent = __agentConstructor(__HttpsAgentState);
function __httpsNodeOnly() {
  if ((globalThis.__ttEnvName || 'node') !== 'node') throw __streamError('ERR_HTTPS_NODE_ENV_ONLY', 'HTTPS clients require the Node test environment');
}
function __httpsPem(value) {
  if (typeof value === 'string') return value;
  if (Buffer.isBuffer(value)) return value.toString('utf8');
  throw new TypeError('HTTPS CA certificates must be strings or Buffers');
}
function __httpsValidate(options) {
  for (const name of ['cert', 'key', 'pfx', 'passphrase', 'secureContext', 'checkServerIdentity', 'lookup', 'createConnection', 'socketPath', 'ciphers', 'minVersion', 'maxVersion']) {
    if (options[name] !== undefined) throw __streamError('ERR_HTTPS_UNSUPPORTED_OPTION', 'HTTPS option ' + name + ' is not supported');
  }
  if (options.rejectUnauthorized !== undefined && typeof options.rejectUnauthorized !== 'boolean') throw new TypeError('rejectUnauthorized must be a boolean');
  if (options.servername !== undefined && typeof options.servername !== 'string') throw new TypeError('servername must be a string');
}
function __httpsParameters(options) {
  const result = {
    tls: true, servername: options.servername,
    rejectUnauthorized: options.rejectUnauthorized ?? process.env.NODE_TLS_REJECT_UNAUTHORIZED !== '0',
    extraCa: process.env.NODE_EXTRA_CA_CERTS,
  };
  if (options.ca !== undefined) result.ca = (Array.isArray(options.ca) ? options.ca : [options.ca]).map(__httpsPem);
  return result;
}
function __httpsRequest(input, options, callback) {
  __httpsNodeOnly();
  if (typeof options === 'function') { callback = options; options = undefined; }
  const normalized = __httpOptions(input, options, 'https:');
  const agent = normalized.agent === undefined ? __https.globalAgent : normalized.agent;
  const merged = { ...(agent?.options || {}), ...normalized, agent };
  __httpsValidate(merged);
  __httpRequestOptions(merged);
  merged._tls = __httpsParameters(merged);
  return new __HttpRequest(merged, callback);
}
function __httpsGet(...args) { const request = __httpsRequest(...args); request.end(); return request; }
function __httpsServerUnsupported() { throw __streamError('ERR_HTTPS_UNSUPPORTED_SERVER', 'HTTPS server transport is not supported'); }
Object.assign(__https, { Agent: __HttpsAgent, globalAgent: new __HttpsAgent(), request: __httpsRequest, get: __httpsGet, createServer: __httpsServerUnsupported });
