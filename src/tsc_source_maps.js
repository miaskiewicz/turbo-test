// Namespace imports rewrite type syntax before tsc. Compose its map back to authored text.
function __ttSourceMapEdits(edits) {
  let delta = 0;
  return edits.slice().sort((a, b) => a[0] - b[0]).map(([start, end, replacement]) => {
    const generatedStart = start + delta;
    delta += replacement.length - (end - start);
    return { start: generatedStart, end: generatedStart + replacement.length, original: start, delta };
  });
}
function __ttOriginalOffset(offset, edits) {
  let low = 0, high = edits.length;
  while (low < high) {
    const middle = (low + high) >>> 1;
    if (edits[middle].start <= offset) low = middle + 1;
    else high = middle;
  }
  const edit = edits[low - 1];
  if (!edit) return offset;
  // Rewritten regions are imports/type names, so their generated syntax anchors to that node.
  if (offset < edit.end) return edit.original;
  return offset - edit.delta;
}
function __ttSourceMapInfo(map, file, source, input, edits) {
  if (map.sources.length !== 1) throw new Error('Expected one TypeScript source in metadata map');
  const path = require('node:path');
  const directory = path.dirname(file);
  const host = { getCurrentDirectory: () => directory, getCanonicalFileName: value => value };
  const generator = ts.createSourceMapGenerator(host, map.file, map.sourceRoot || '', directory, {});
  const sourceIndex = generator.addSource(path.resolve(directory, map.sources[0]));
  generator.setSourceContent(sourceIndex, source);
  return {
    generator, sourceIndex,
    names: (map.names || []).map(name => generator.addName(name)),
    inputStarts: ts.computeLineStarts(input), sourceStarts: ts.computeLineStarts(source),
    edits: __ttSourceMapEdits(edits),
  };
}
function __ttRemapSourceSegment(segment, info) {
  const { generator } = info;
  if (segment.sourceIndex === undefined) {
    generator.addMapping(segment.generatedLine, segment.generatedCharacter);
    return;
  }
  const offset = info.inputStarts[segment.sourceLine] + segment.sourceCharacter;
  const original = __ttOriginalOffset(offset, info.edits);
  const position = ts.computeLineAndCharacterOfPosition(info.sourceStarts, original);
  const name = segment.nameIndex === undefined ? undefined : info.names[segment.nameIndex];
  generator.addMapping(segment.generatedLine, segment.generatedCharacter, info.sourceIndex, position.line, position.character, name);
}
function __ttComposeMetadataMap(code, file, source, input, edits) {
  if (edits.length === 0) return code;
  const match = code.match(/\/\/# sourceMappingURL=data:application\/json;base64,([A-Za-z0-9+/=]+)/);
  if (!match) throw new Error('TypeScript metadata transform did not produce its requested source map');
  const map = JSON.parse(Buffer.from(match[1], 'base64').toString('utf8'));
  const info = __ttSourceMapInfo(map, file, source, input, edits);
  const decoder = ts.decodeMappings(map.mappings);
  for (const segment of decoder) __ttRemapSourceSegment(segment, info);
  if (decoder.error) throw new Error(decoder.error);
  const encoded = Buffer.from(info.generator.toString(), 'utf8').toString('base64');
  return code.replace(match[0], '//# sourceMappingURL=data:application/json;base64,' + encoded);
}
