// Jest parses JSON inside its test realm; native CommonJS keeps its pristine parser.
const __jsonIntrinsicParse = JSON.parse;
function __ttParseJSON(text) {
  return globalThis.__ttJestProject ? JSON.parse(text) : __jsonIntrinsicParse(text);
}
Object.defineProperty(globalThis, '__ttJSONParse', { value: __ttParseJSON });
