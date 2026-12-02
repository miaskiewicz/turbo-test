/*
 * The separator conversion matches jest-regex-util (MIT):
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 * The above copyright notice and this permission notice shall be included in
 * all copies or substantial portions of the Software.
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
 * SOFTWARE.
 */
function buildJestGlobalConfig(rootDir, metadata, path = globalThis.__nativeRequire(rootDir, 'node:path', false)) {
  function separators(pattern) {
    if (path.sep !== '\\') return pattern;
    return pattern.replaceAll(/(\/|(.)?\\(?![$()*+.?[\\\]^{|}]))/g,
      (_match, _separator, prefix) => prefix && prefix !== '\\' ? `${prefix}\\\\` : '\\\\');
  }
  function valid(patterns) {
    try {
      patterns.forEach(pattern => new RegExp(pattern, 'i'));
      return true;
    } catch { return false; }
  }
  const patterns = metadata.patterns || [];
  const selection = {
    patterns,
    isSet() { return patterns.length > 0; },
    isValid() { return valid(patterns); },
    toPretty() { return patterns.join('|'); },
    toJSON() { return { patterns, type: 'TestPathPatterns' }; },
    toExecutor(options) {
      return {
        patterns: selection,
        options,
        isSet() { return selection.isSet(); },
        isValid() { return selection.isValid(); },
        toPretty() { return selection.toPretty(); },
        isMatch(absolutePath) {
          if (!patterns.length) return true;
          const relative = path.relative(options.rootDir || '/', absolutePath);
          return patterns.some(pattern => {
            let source = pattern.replace(/^\.\//, '^');
            if (path.sep === '\\') source = source.replace(/^\.\\/, '^');
            const regex = new RegExp(separators(source), 'i');
            return regex.test(path.isAbsolute(pattern) ? absolutePath : relative) || regex.test(absolutePath);
          });
        },
      };
    },
  };
  return [{ rootDir, maxWorkers: metadata.maxWorkers, onlyChanged: !!metadata.onlyChanged,
    findRelatedTests: !!metadata.findRelatedTests, testPathPatterns: selection }, { rootDir }];
}
