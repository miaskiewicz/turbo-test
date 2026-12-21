// util.parseArgs, ported from Node v24.22.0 lib/internal/util/parse_args/{utils,parse_args}.js
// (MIT, Node.js contributors), with primordials as plain calls and Node's error codes/messages.
const __parseArgs = (() => {
  const uncurry = (f) => (self, ...args) => f.apply(self, args);
  const ArrayPrototypeFind = uncurry(Array.prototype.find);
  const ArrayPrototypeForEach = uncurry(Array.prototype.forEach);
  const ArrayPrototypeMap = uncurry(Array.prototype.map);
  const ArrayPrototypePush = uncurry(Array.prototype.push);
  const ArrayPrototypePushApply = (array, items) => Array.prototype.push.apply(array, items);
  const ArrayPrototypeShift = uncurry(Array.prototype.shift);
  const ArrayPrototypeSlice = uncurry(Array.prototype.slice);
  const ArrayPrototypeUnshiftApply = (array, items) => Array.prototype.unshift.apply(array, items);
  const ObjectEntries = Object.entries;
  const ObjectHasOwn = (object, key) => Object.prototype.hasOwnProperty.call(object, key);
  const StringPrototypeCharAt = uncurry(String.prototype.charAt);
  const StringPrototypeIncludes = uncurry(String.prototype.includes);
  const StringPrototypeIndexOf = uncurry(String.prototype.indexOf);
  const StringPrototypeSlice = uncurry(String.prototype.slice);
  const StringPrototypeStartsWith = uncurry(String.prototype.startsWith);
  const kEmptyObject = Object.freeze({ __proto__: null });
  const nodeError = (Base, code, message) => {
    const error = new Base(message);
    Object.defineProperty(error, 'code', { value: code, enumerable: true, configurable: true, writable: true });
    error.name = Base.name;
    Object.defineProperty(error, 'toString', { value() { return `${this.name} [${code}]: ${this.message}`; }, configurable: true, writable: true });
    return error;
  };
  const received = (value) => {
    if (value == null) return ` Received ${value}`;
    if (typeof value === 'function') return ` Received function ${value.name}`;
    if (typeof value === 'object') {
      if (value.constructor?.name) return ` Received an instance of ${value.constructor.name}`;
      return ` Received ${__nodeInspect(value, { depth: -1 })}`;
    }
    let inspected = __nodeInspect(value, { colors: false });
    if (inspected.length > 28) inspected = `${StringPrototypeSlice(inspected, 0, 25)}...`;
    return ` Received type ${typeof value} (${inspected})`;
  };
  const kind = (name) => (StringPrototypeIncludes(name, '.') ? 'property' : 'argument');
  const invalidType = (name, expected, value) => nodeError(TypeError, 'ERR_INVALID_ARG_TYPE',
    `The "${name}" ${kind(name)} must be ${expected}.${received(value)}`);
  class ERR_INVALID_ARG_VALUE { constructor(name, value, reason = 'is invalid') {
    let inspected = __nodeInspect(value);
    if (inspected.length > 128) inspected = `${StringPrototypeSlice(inspected, 0, 128)}...`;
    return nodeError(TypeError, 'ERR_INVALID_ARG_VALUE', `The ${kind(name)} '${name}' ${reason}. Received ${inspected}`);
  } }
  class ERR_PARSE_ARGS_INVALID_OPTION_VALUE { constructor(message) {
    return nodeError(TypeError, 'ERR_PARSE_ARGS_INVALID_OPTION_VALUE', message);
  } }
  class ERR_PARSE_ARGS_UNEXPECTED_POSITIONAL { constructor(value) {
    return nodeError(TypeError, 'ERR_PARSE_ARGS_UNEXPECTED_POSITIONAL', `Unexpected argument '${value}'. This command does not take positional arguments`);
  } }
  class ERR_PARSE_ARGS_UNKNOWN_OPTION { constructor(option, allowPositionals) {
    const suggestDashDash = allowPositionals ? '. To specify a positional ' +
      "argument starting with a '-', place it at the end of the command after " +
      `'--', as in '-- ${JSON.stringify(option)}` : '';
    return nodeError(TypeError, 'ERR_PARSE_ARGS_UNKNOWN_OPTION', `Unknown option '${option}'${suggestDashDash}`);
  } }
  const validateArray = (value, name) => { if (!Array.isArray(value)) throw invalidType(name, 'an instance of Array', value); };
  const validateBoolean = (value, name) => { if (typeof value !== 'boolean') throw invalidType(name, 'of type boolean', value); };
  const validateString = (value, name) => { if (typeof value !== 'string') throw invalidType(name, 'of type string', value); };
  const validateObject = (value, name) => { if (value === null || Array.isArray(value) || (typeof value !== 'object' && typeof value !== 'function')) throw invalidType(name, 'of type object', value); };
  const validateStringArray = (value, name) => { validateArray(value, name); value.forEach((v, i) => validateString(v, `${name}[${i}]`)); };
  const validateBooleanArray = (value, name) => { validateArray(value, name); value.forEach((v, i) => validateBoolean(v, `${name}[${i}]`)); };
  const validateUnion = (value, name, union) => {
    if (!union.includes(value)) throw invalidType(name, `('${union.join('|')}')`, value);
  };
  const getOptionValue = () => '';



// These are internal utilities to make the parsing logic easier to read, and
// add lots of detail for the curious. They are in a separate file to allow
// unit testing, although that is not essential (this could be rolled into
// main file and just tested implicitly via API).
//
// These routines are for internal use, not for export to client.

/**
 * Return the named property, but only if it is an own property.
 * @returns {any|undefined}
 */
function objectGetOwn(obj, prop) {
  if (ObjectHasOwn(obj, prop))
    return obj[prop];
}

/**
 * Return the named options property, but only if it is an own property.
 * @returns {any|undefined}
 */
function optionsGetOwn(options, longOption, prop) {
  if (ObjectHasOwn(options, longOption))
    return objectGetOwn(options[longOption], prop);
}

/**
 * Determines if the argument may be used as an option value.
 * @example
 * ```
 * isOptionValue('V') // returns true
 * isOptionValue('-v') // returns true (greedy)
 * isOptionValue('--foo') // returns true (greedy)
 * isOptionValue(undefined) // returns false
 * ```
 * @returns {boolean}
 */
function isOptionValue(value) {
  if (value == null) return false;

  // Open Group Utility Conventions are that an option-argument
  // is the argument after the option, and may start with a dash.
  return true; // greedy!
}

/**
 * Detect whether there is possible confusion and user may have omitted
 * the option argument, like `--port --verbose` when `port` of type:string.
 * In strict mode we throw errors if value is option-like.
 * @returns {boolean}
 */
function isOptionLikeValue(value) {
  if (value == null) return false;

  return value.length > 1 && StringPrototypeCharAt(value, 0) === '-';
}

/**
 * Determines if `arg` is just a short option.
 * @example '-f'
 * @returns {boolean}
 */
function isLoneShortOption(arg) {
  return arg.length === 2 &&
    StringPrototypeCharAt(arg, 0) === '-' &&
    StringPrototypeCharAt(arg, 1) !== '-';
}

/**
 * Determines if `arg` is a lone long option.
 * @example
 * ```
 * isLoneLongOption('a') // returns false
 * isLoneLongOption('-a') // returns false
 * isLoneLongOption('--foo') // returns true
 * isLoneLongOption('--foo=bar') // returns false
 * ```
 * @returns {boolean}
 */
function isLoneLongOption(arg) {
  return arg.length > 2 &&
    StringPrototypeStartsWith(arg, '--') &&
    !StringPrototypeIncludes(arg, '=', 3);
}

/**
 * Determines if `arg` is a long option and value in the same argument.
 * @example
 * ```
 * isLongOptionAndValue('--foo') // returns false
 * isLongOptionAndValue('--foo=bar') // returns true
 * ```
 * @returns {boolean}
 */
function isLongOptionAndValue(arg) {
  return arg.length > 2 &&
    StringPrototypeStartsWith(arg, '--') &&
    StringPrototypeIncludes(arg, '=', 3);
}

/**
 * Determines if `arg` is a short option group.
 *
 * See Guideline 5 of the [Open Group Utility Conventions](https://pubs.opengroup.org/onlinepubs/9699919799/basedefs/V1_chap12.html).
 *   One or more options without option-arguments, followed by at most one
 *   option that takes an option-argument, should be accepted when grouped
 *   behind one '-' delimiter.
 * @example
 * ```
 * isShortOptionGroup('-a', {}) // returns false
 * isShortOptionGroup('-ab', {}) // returns true
 * // -fb is an option and a value, not a short option group
 * isShortOptionGroup('-fb', {
 *   options: { f: { type: 'string' } }
 * }) // returns false
 * isShortOptionGroup('-bf', {
 *   options: { f: { type: 'string' } }
 * }) // returns true
 * // -bfb is an edge case, return true and caller sorts it out
 * isShortOptionGroup('-bfb', {
 *   options: { f: { type: 'string' } }
 * }) // returns true
 * ```
 * @returns {boolean}
 */
function isShortOptionGroup(arg, options) {
  if (arg.length <= 2) return false;
  if (StringPrototypeCharAt(arg, 0) !== '-') return false;
  if (StringPrototypeCharAt(arg, 1) === '-') return false;

  const firstShort = StringPrototypeCharAt(arg, 1);
  const longOption = findLongOptionForShort(firstShort, options);
  return optionsGetOwn(options, longOption, 'type') !== 'string';
}

/**
 * Determine if arg is a short string option followed by its value.
 * @example
 * ```
 * isShortOptionAndValue('-a', {}); // returns false
 * isShortOptionAndValue('-ab', {}); // returns false
 * isShortOptionAndValue('-fFILE', {
 *   options: { foo: { short: 'f', type: 'string' }}
 * }) // returns true
 * ```
 * @returns {boolean}
 */
function isShortOptionAndValue(arg, options) {
  validateObject(options, 'options');

  if (arg.length <= 2) return false;
  if (StringPrototypeCharAt(arg, 0) !== '-') return false;
  if (StringPrototypeCharAt(arg, 1) === '-') return false;

  const shortOption = StringPrototypeCharAt(arg, 1);
  const longOption = findLongOptionForShort(shortOption, options);
  return optionsGetOwn(options, longOption, 'type') === 'string';
}

/**
 * Find the long option associated with a short option. Looks for a configured
 * `short` and returns the short option itself if a long option is not found.
 * @example
 * ```
 * findLongOptionForShort('a', {}) // returns 'a'
 * findLongOptionForShort('b', {
 *   options: { bar: { short: 'b' } }
 * }) // returns 'bar'
 * ```
 * @returns {boolean}
 */
function findLongOptionForShort(shortOption, options) {
  validateObject(options, 'options');
  const longOptionEntry = ArrayPrototypeFind(
    ObjectEntries(options),
    ({ 1: optionConfig }) => objectGetOwn(optionConfig, 'short') === shortOption,
  );
  return longOptionEntry?.[0] ?? shortOption;
}

/**
 * Check if the given option includes a default value
 * and that option has not been set by the input args.
 * @param {string} longOption - long option name e.g. 'foo'
 * @param {object} optionConfig - the option configuration properties
 * @param {object} values - option values returned in `values` by parseArgs
 * @returns {boolean}
 */
function useDefaultValueOption(longOption, optionConfig, values) {
  return objectGetOwn(optionConfig, 'default') !== undefined &&
    values[longOption] === undefined;
}








function getMainArgs() {
  // -p / --print internally sets --eval, so this works for all cases
  const evalValue = getOptionValue('--eval');

  if (evalValue.length !== 0) {
    return ArrayPrototypeSlice(process.argv, 1);
  }

  return ArrayPrototypeSlice(process.argv, 2);
}

/**
 * In strict mode, throw for possible usage errors like --foo --bar
 * @param {object} token - from tokens as available from parseArgs
 */
function checkOptionLikeValue(token) {
  if (!token.inlineValue && isOptionLikeValue(token.value)) {
    // Only show short example if user used short option.
    const example = StringPrototypeStartsWith(token.rawName, '--') ?
      `'${token.rawName}=-XYZ'` :
      `'--${token.name}=-XYZ' or '${token.rawName}-XYZ'`;
    const errorMessage = `Option '${token.rawName}' argument is ambiguous.
Did you forget to specify the option argument for '${token.rawName}'?
To specify an option argument starting with a dash use ${example}.`;
    throw new ERR_PARSE_ARGS_INVALID_OPTION_VALUE(errorMessage);
  }
}

/**
 * The option a `--no-foo` token negates, when `foo` is a configured boolean option.
 * @param {object} config - from config passed to parseArgs
 * @param {string} name - token name
 * @returns {string|undefined}
 */
function negatedBooleanName(config, name) {
  if (!config.allowNegative || !StringPrototypeStartsWith(name, 'no-')) return undefined;
  const base = StringPrototypeSlice(name, 3);
  const isBoolean = ObjectHasOwn(config.options, base) && optionsGetOwn(config.options, base, 'type') === 'boolean';
  return isBoolean ? base : undefined;
}

/**
 * The configured option name a token refers to; throws for an unknown option.
 * @param {object} config - from config passed to parseArgs
 * @param {object} token - from tokens as available from parseArgs
 * @returns {string}
 */
function resolveOptionName(config, token) {
  if (ObjectHasOwn(config.options, token.name)) return token.name;
  const base = negatedBooleanName(config, token.name);
  if (base === undefined) {
    throw new ERR_PARSE_ARGS_UNKNOWN_OPTION(token.rawName, config.allowPositionals);
  }
  return base;
}

/**
 * In strict mode, throw for usage errors.
 * @param {object} config - from config passed to parseArgs
 * @param {object} token - from tokens as available from parseArgs
 */
function checkOptionUsage(config, token) {
  const tokenName = resolveOptionName(config, token);
  const short = optionsGetOwn(config.options, tokenName, 'short');
  const shortAndLong = `${short ? `-${short}, ` : ''}--${tokenName}`;
  const type = optionsGetOwn(config.options, tokenName, 'type');
  if (type === 'string' && typeof token.value !== 'string') {
    throw new ERR_PARSE_ARGS_INVALID_OPTION_VALUE(`Option '${shortAndLong} <value>' argument missing`);
  }
  // (Idiomatic test for undefined||null, expecting undefined.)
  if (type === 'boolean' && token.value != null) {
    throw new ERR_PARSE_ARGS_INVALID_OPTION_VALUE(`Option '${shortAndLong}' does not take an argument`);
  }
}

/**
 * Append to the array kept for a `multiple` option, creating it on first use.
 * @param {object} values - option values returned in `values` by parseArgs
 * @param {string} longOption - long option name e.g. 'foo'
 * @param {string|boolean} newValue - the value to keep
 */
function appendOptionValue(values, longOption, newValue) {
  if (values[longOption]) {
    ArrayPrototypePush(values[longOption], newValue);
  } else {
    values[longOption] = [newValue];
  }
}

/**
 * Whether the token is a boolean option negation: --no-foo
 * @param {object} token - from tokens as available from parseArgs
 * @param {boolean} allowNegative - allow negative optinons if true
 * @returns {boolean}
 */
function isNegation(token, allowNegative) {
  return allowNegative && StringPrototypeStartsWith(token.name, 'no-') && token.value === undefined;
}

/**
 * Store the option value in `values`.
 * @param {object} token - from tokens as available from parseArgs
 * @param {object} options - option configs, from parseArgs({ options })
 * @param {object} values - option values returned in `values` by parseArgs
 * @param {boolean} allowNegative - allow negative optinons if true
 */
function storeOption(token, options, values, allowNegative) {
  if (token.name === '__proto__') {
    return; // No. Just no.
  }
  const negated = isNegation(token, allowNegative);
  if (negated) token.name = StringPrototypeSlice(token.name, 3);
  // We store based on the option value rather than option type,
  // preserving the users intent for author to deal with.
  const newValue = negated ? false : token.value ?? true;
  if (optionsGetOwn(options, token.name, 'multiple')) {
    appendOptionValue(values, token.name, newValue);
  } else {
    values[token.name] = newValue;
  }
}

/**
 * Store the default option value in `values`.
 * @param {string} longOption - long option name e.g. 'foo'
 * @param {string
 *         | boolean
 *         | string[]
 *         | boolean[]} optionValue - default value from option config
 * @param {object} values - option values returned in `values` by parseArgs
 */
function storeDefaultOption(longOption, optionValue, values) {
  if (longOption === '__proto__') {
    return; // No. Just no.
  }

  values[longOption] = optionValue;
}

/**
 * Push the token for an option and, when it took the next arg as its value, skip that arg.
 * @param {object} state - the argsToTokens loop state
 * @param {object} options - option configs, from parseArgs({ options })
 * @param {string} arg - the arg as written
 * @param {string} longOption - the option's long name
 */
function pushLoneOption(state, options, arg, longOption) {
  let value;
  let inlineValue;
  if (optionsGetOwn(options, longOption, 'type') === 'string' &&
      isOptionValue(state.remainingArgs[0])) {
    // e.g. '-f', 'bar' or '--foo', 'bar'
    value = ArrayPrototypeShift(state.remainingArgs);
    inlineValue = false;
  }
  ArrayPrototypePush(
    state.tokens,
    { kind: 'option', name: longOption, rawName: arg,
      index: state.index, value, inlineValue });
  if (value != null) ++state.index;
}

/**
 * Expand -fXzy to -f -X -z -y, and -abfFILE to -a -b -fFILE.
 * @param {object} state - the argsToTokens loop state
 * @param {object} options - option configs, from parseArgs({ options })
 * @param {string} arg - the short option group
 */
function expandShortGroup(state, options, arg) {
  const expanded = [];
  for (let index = 1; index < arg.length; index++) {
    const shortOption = StringPrototypeCharAt(arg, index);
    const longOption = findLongOptionForShort(shortOption, options);
    if (optionsGetOwn(options, longOption, 'type') !== 'string' ||
      index === arg.length - 1) {
      // Boolean option, or last short in group. Well formed.
      ArrayPrototypePush(expanded, `-${shortOption}`);
    } else {
      // String option in middle. Yuck.
      ArrayPrototypePush(expanded, `-${StringPrototypeSlice(arg, index)}`);
      break; // finished short group
    }
  }
  ArrayPrototypeUnshiftApply(state.remainingArgs, expanded);
  state.groupCount = expanded.length;
}

/**
 * Push the token for an option written with its value attached: -fFILE or --foo=bar.
 * @param {object} state - the argsToTokens loop state
 * @param {string} name - the option's long name
 * @param {string} rawName - the option as written, without the value
 * @param {string} value - the attached value
 */
function pushInlineOption(state, name, rawName, value) {
  ArrayPrototypePush(
    state.tokens,
    { kind: 'option', name, rawName, index: state.index, value, inlineValue: true });
}

/**
 * Turn one arg that is not the terminator into its token(s).
 * @param {object} state - the argsToTokens loop state
 * @param {object} options - option configs, from parseArgs({ options })
 * @param {string} arg - the arg
 */
function argToTokens(state, options, arg) {
  if (isLoneShortOption(arg)) {
    return pushLoneOption(state, options, arg,
                          findLongOptionForShort(StringPrototypeCharAt(arg, 1), options));
  }
  if (isShortOptionGroup(arg, options)) return expandShortGroup(state, options, arg);
  if (isShortOptionAndValue(arg, options)) {
    const shortOption = StringPrototypeCharAt(arg, 1);
    return pushInlineOption(state, findLongOptionForShort(shortOption, options),
                            `-${shortOption}`, StringPrototypeSlice(arg, 2));
  }
  if (isLoneLongOption(arg)) {
    return pushLoneOption(state, options, arg, StringPrototypeSlice(arg, 2));
  }
  if (isLongOptionAndValue(arg)) {
    const equalIndex = StringPrototypeIndexOf(arg, '=');
    const longOption = StringPrototypeSlice(arg, 2, equalIndex);
    return pushInlineOption(state, longOption, `--${longOption}`,
                            StringPrototypeSlice(arg, equalIndex + 1));
  }
  ArrayPrototypePush(state.tokens, { kind: 'positional', index: state.index, value: arg });
}

/**
 * Process args and turn into identified tokens:
 * - option (along with value, if any)
 * - positional
 * - option-terminator
 * @param {string[]} args - from parseArgs({ args }) or mainArgs
 * @param {object} options - option configs, from parseArgs({ options })
 * @returns {any[]}
 */
function argsToTokens(args, options) {
  const state = { tokens: [], index: -1, groupCount: 0, remainingArgs: ArrayPrototypeSlice(args) };
  while (state.remainingArgs.length > 0) {
    const arg = ArrayPrototypeShift(state.remainingArgs);
    if (state.groupCount > 0)
      state.groupCount--;
    else
      state.index++;

    // Check if `arg` is an options terminator.
    // Guideline 10 in https://pubs.opengroup.org/onlinepubs/9699919799/basedefs/V1_chap12.html
    if (arg === '--') {
      // Everything after a bare '--' is considered a positional argument.
      ArrayPrototypePush(state.tokens, { kind: 'option-terminator', index: state.index });
      ArrayPrototypePushApply(
        state.tokens, ArrayPrototypeMap(state.remainingArgs, (arg) => {
          return { kind: 'positional', index: ++state.index, value: arg };
        }),
      );
      break; // Finished processing args, leave while loop.
    }
    argToTokens(state, options, arg);
  }
  return state.tokens;
}

/**
 * Read the config, applying the defaults.
 * @param {object} config - from parseArgs(config)
 * @returns {object}
 */
function readConfig(config) {
  const strict = objectGetOwn(config, 'strict') ?? true;
  return {
    args: objectGetOwn(config, 'args') ?? getMainArgs(),
    strict,
    allowPositionals: objectGetOwn(config, 'allowPositionals') ?? !strict,
    returnTokens: objectGetOwn(config, 'tokens') ?? false,
    allowNegative: objectGetOwn(config, 'allowNegative') ?? false,
    options: objectGetOwn(config, 'options') ?? { __proto__: null },
  };
}

/**
 * Validate the `short` property of an option config.
 * @param {string} longOption - long option name e.g. 'foo'
 * @param {object} optionConfig - the option's config
 */
function validateShortOption(longOption, optionConfig) {
  if (!ObjectHasOwn(optionConfig, 'short')) return;
  const shortOption = optionConfig.short;
  validateString(shortOption, `options.${longOption}.short`);
  if (shortOption.length !== 1) {
    throw new ERR_INVALID_ARG_VALUE(
      `options.${longOption}.short`,
      shortOption,
      'must be a single character',
    );
  }
}

/**
 * Validate the `default` property of an option config.
 * @param {string} longOption - long option name e.g. 'foo'
 * @param {object} optionConfig - the option's config
 */
function validateDefaultOption(longOption, optionConfig) {
  const defaultValue = objectGetOwn(optionConfig, 'default');
  if (defaultValue === undefined) return;
  const multipleOption = objectGetOwn(optionConfig, 'multiple');
  const validators = {
    string: multipleOption ? validateStringArray : validateString,
    boolean: multipleOption ? validateBooleanArray : validateBoolean,
  };
  validators[objectGetOwn(optionConfig, 'type')](defaultValue, `options.${longOption}.default`);
}

/**
 * Validate one entry of the `options` config.
 * @param {string} longOption - long option name e.g. 'foo'
 * @param {object} optionConfig - the option's config
 */
function validateOptionConfig(longOption, optionConfig) {
  validateObject(optionConfig, `options.${longOption}`);

  // type is required
  const optionType = objectGetOwn(optionConfig, 'type');
  validateUnion(optionType, `options.${longOption}.type`, ['string', 'boolean']);
  validateShortOption(longOption, optionConfig);
  if (ObjectHasOwn(optionConfig, 'multiple')) {
    validateBoolean(objectGetOwn(optionConfig, 'multiple'), `options.${longOption}.multiple`);
  }
  validateDefaultOption(longOption, optionConfig);
}

/**
 * Validate input configuration.
 * @param {object} parseConfig - the result of readConfig
 */
function validateConfig(parseConfig) {
  validateArray(parseConfig.args, 'args');
  validateBoolean(parseConfig.strict, 'strict');
  validateBoolean(parseConfig.allowPositionals, 'allowPositionals');
  validateBoolean(parseConfig.returnTokens, 'tokens');
  validateBoolean(parseConfig.allowNegative, 'allowNegative');
  validateObject(parseConfig.options, 'options');
  ArrayPrototypeForEach(
    ObjectEntries(parseConfig.options),
    ({ 0: longOption, 1: optionConfig }) => validateOptionConfig(longOption, optionConfig),
  );
}

/**
 * Phase 2: process one token into parsed option values and positionals.
 * @param {object} parseConfig - the result of readConfig
 * @param {object} result - `values` and `positionals` being filled in
 * @param {object} token - from tokens as available from parseArgs
 */
function processToken(parseConfig, result, token) {
  if (token.kind === 'option') {
    if (parseConfig.strict) {
      checkOptionUsage(parseConfig, token);
      checkOptionLikeValue(token);
    }
    storeOption(token, parseConfig.options, result.values, parseConfig.allowNegative);
  } else if (token.kind === 'positional') {
    if (!parseConfig.allowPositionals) {
      throw new ERR_PARSE_ARGS_UNEXPECTED_POSITIONAL(token.value);
    }
    ArrayPrototypePush(result.positionals, token.value);
  }
}

const parseArgs = (config = kEmptyObject) => {
  const parseConfig = readConfig(config);
  validateConfig(parseConfig);

  // Phase 1: identify tokens
  const tokens = argsToTokens(parseConfig.args, parseConfig.options);

  // Phase 2: process tokens into parsed option values and positionals
  const result = {
    values: { __proto__: null },
    positionals: [],
  };
  if (parseConfig.returnTokens) {
    result.tokens = tokens;
  }
  ArrayPrototypeForEach(tokens, (token) => processToken(parseConfig, result, token));

  // Phase 3: fill in default values for missing args
  ArrayPrototypeForEach(ObjectEntries(parseConfig.options), ({ 0: longOption,
                                                               1: optionConfig }) => {
    const mustSetDefault = useDefaultValueOption(longOption,
                                                 optionConfig,
                                                 result.values);
    if (mustSetDefault) {
      storeDefaultOption(longOption,
                         objectGetOwn(optionConfig, 'default'),
                         result.values);
    }
  });

  return result;
};

  return parseArgs;
})();
