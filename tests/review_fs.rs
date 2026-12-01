#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

fn check(name: &str, source: &str) {
    let project = Project::new(name);
    project.file("case.test.js", source);
    let run = turbo_test(
        &project.dir,
        &["--environment", "node", "--reporter", "json"],
        &[],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
}

#[test]
fn glob_exclusions_prune_directories_and_literal_prefixes() {
    check(
        "review-glob-exclusions",
        r#"
import fs from 'node:fs';
test('directory exclusions prevent descent', () => {
 fs.mkdirSync('scan/keep/deep', {recursive:true}); fs.mkdirSync('scan/skip/deep', {recursive:true});
 fs.writeFileSync('scan/keep/deep/yes.js', ''); fs.writeFileSync('scan/keep/deep/omit.js', ''); fs.writeFileSync('scan/skip/deep/no.js', '');
 expect(fs.globSync('**/*.js', {cwd:'scan', exclude:['skip', '**/omit.js']})).toEqual(['keep/deep/yes.js']);
 const visited = [];
 expect(fs.globSync('**/*.js', {cwd:'scan', exclude: value => { visited.push(value); return value === 'skip' || value.endsWith('/omit.js'); }})).toEqual(['keep/deep/yes.js']);
 expect(visited).not.toContain('skip/deep');
 expect(fs.globSync('skip/**/*.js', {cwd:'scan', exclude:['skip']})).toEqual([]);
 expect(fs.globSync('skip/deep/*.js', {cwd:'scan', exclude:['skip']})).toEqual([]);
 expect(fs.globSync('**/*.js', {cwd:'scan', withFileTypes:true, exclude: entry => entry.name === 'skip' || entry.name === 'omit.js'}).map(entry => entry.name)).toEqual(['yes.js']);
});
"#,
    );
}

#[test]
fn copy_sync_rejects_actual_promise_filters_before_mutation() {
    check(
        "review-copy-promise-filter",
        r#"
import fs from 'node:fs';
test('Promise filter is rejected without changing destination', () => {
 fs.writeFileSync('source', 'secret');
 const promise = Promise.resolve(false), altered = Promise.resolve(false);
 Object.setPrototypeOf(altered, null);
 for (const result of [promise, altered]) {
  expect(() => fs.cpSync('source', 'new-file', {filter:()=>result})).toThrow(/filter/);
  expect(fs.existsSync('new-file')).toBe(false);
  fs.writeFileSync('existing', 'original');
  try { fs.cpSync('source', 'existing', {filter:()=>result}); throw Error('expected rejection'); }
  catch (error) { expect(error.code).toBe('ERR_INVALID_RETURN_VALUE'); }
  expect(fs.readFileSync('existing', 'utf8')).toBe('original');
 }
 for (const result of [undefined, null, 0, '']) {
  fs.cpSync('source', 'skipped', {filter:()=>result}); expect(fs.existsSync('skipped')).toBe(false);
 }
 for (const result of [1, 'yes', {}, {then(){}}, Object.create(Promise.prototype)]) {
  fs.cpSync('source', 'copied', {filter:()=>result}); expect(fs.readFileSync('copied','utf8')).toBe('secret'); fs.unlinkSync('copied');
 }
});
"#,
    );
}

#[test]
fn copy_sync_validates_filter_option_without_coercing_it() {
    check(
        "review-copy-filter-option",
        r#"
import fs from 'node:fs';
test('invalid filter option fails before copying', () => {
 fs.writeFileSync('source', 'secret');
 for (const filter of [null, false, 0, '', 1, 'yes', {}]) {
  try { fs.cpSync('source', 'destination', {filter}); throw Error('expected rejection'); }
  catch (error) { expect(error.code).toBe('ERR_INVALID_ARG_TYPE'); }
  expect(fs.existsSync('destination')).toBe(false);
 }
 fs.cpSync('source', 'destination', {filter:undefined}); expect(fs.readFileSync('destination','utf8')).toBe('secret');
});
"#,
    );
}

#[test]
fn copy_sync_rejects_source_alias_descendants_before_mutation() {
    check(
        "review-copy-alias-descendant",
        r#"
import fs from 'node:fs'; import path from 'node:path';
test('destination through source alias cannot recursively copy itself', () => {
 fs.mkdirSync('source'); fs.writeFileSync('source/value', 'secret');
 fs.symlinkSync('source', 'alias');
 let calls = 0;
 try {
  fs.cpSync(path.resolve('source'), path.resolve('alias/nested'), {recursive:true, filter:() => {
   if (++calls > 12) throw Error('bounded recursion guard');
   return true;
  }});
  throw Error('expected rejection');
 } catch (error) { expect(error.code).toBe('ERR_FS_CP_EINVAL'); }
 expect(calls).toBe(1);
 expect(fs.existsSync('source/nested')).toBe(false);
 fs.cpSync(path.resolve('source'), path.resolve('alias/skipped'), {recursive:true, filter:()=>false});
 expect(fs.existsSync('source/skipped')).toBe(false);
});
"#,
    );
}

#[test]
fn copy_sync_creates_file_and_link_destination_parents() {
    check(
        "review-copy-create-parents",
        r#"
import fs from 'node:fs';
test('file and symbolic link copies create missing parent directories', () => {
 fs.writeFileSync('source', 'secret'); fs.symlinkSync('source', 'link');
 fs.cpSync('source', 'file/deep/destination');
 expect(fs.readFileSync('file/deep/destination', 'utf8')).toBe('secret');
 fs.cpSync('link', 'links/deep/destination');
 expect(fs.lstatSync('links/deep/destination').isSymbolicLink()).toBe(true);
 expect(fs.readFileSync('links/deep/destination', 'utf8')).toBe('secret');
 fs.cpSync('link', 'verbatim/deep/destination', {verbatimSymlinks:true});
 fs.writeFileSync('verbatim/deep/source', 'relative target');
 expect(fs.readFileSync('verbatim/deep/destination', 'utf8')).toBe('relative target');
 fs.cpSync('source', 'filtered/deep/destination', {filter:()=>false});
 expect(fs.existsSync('filtered')).toBe(false);
 fs.cpSync('link', 'filtered-link/deep/destination', {filter:()=>false});
 expect(fs.existsSync('filtered-link')).toBe(false);
});
"#,
    );
}

#[test]
fn glob_sync_prunes_hidden_subtrees_and_preserves_explicit_dot_patterns() {
    check(
        "review-glob-hidden-subtrees",
        r#"
import fs from 'node:fs';
test('hidden glob subtrees are skipped before scanning, explicit dot patterns remain eligible', () => {
 fs.mkdirSync('scan/.private/deep', {recursive:true});
 fs.mkdirSync('scan/src/.private', {recursive:true});
 fs.writeFileSync('scan/.private/deep/hidden.js', '');
 fs.writeFileSync('scan/src/.private/other.js', '');
 fs.writeFileSync('scan/visible.js', '');
 const visited=[];
 expect(fs.globSync('**/*.js', {cwd:'scan',exclude:entry=>{visited.push(entry);return false}})).toEqual(['visible.js']);
 expect(visited).not.toContain('.private');
 expect(visited).not.toContain('src/.private');
 fs.chmodSync('scan/.private', 0);
 try { expect(fs.globSync('**/*.{js,ts}', {cwd:'scan'})).toEqual(['visible.js']); }
 finally { fs.chmodSync('scan/.private', 0o700); }
 expect(fs.globSync('.private/**/*.js', {cwd:'scan'})).toEqual(['.private/deep/hidden.js']);
 expect(fs.globSync('{.private,other}/**/*.js', {cwd:'scan'})).toEqual(['.private/deep/hidden.js']);
 expect(fs.globSync('[.]private/**/*.js', {cwd:'scan'})).toEqual(['.private/deep/hidden.js']);
 expect(fs.globSync('{src/.private,other}/**/*.js', {cwd:'scan'})).toEqual(['src/.private/other.js']);
});
"#,
    );
}

#[test]
fn watch_validates_options_and_signals_before_opening_a_watcher() {
    check(
        "review-watch-argument-validation",
        r#"
import fs from 'node:fs';
test('watch validates supported option shapes without allocating invalid watchers', () => {
 fs.mkdirSync('watched');
 function code(options) {
  try { const watcher=fs.watch('watched',options);watcher.close();return 'accepted'; }
  catch(error) { return error.code; }
 }
 for (const options of [42,0,false]) expect(code(options)).toBe('ERR_INVALID_ARG_TYPE');
 for (const signal of [null,{},1,'invalid']) expect(code({signal})).toBe('ERR_INVALID_ARG_TYPE');
 for (const options of [undefined,null,'utf8',{}, {persistent:0}]) expect(code(options)).toBe('accepted');
 let invalid;
 try { fs.watch('missing',{signal:{}}); } catch(error) { invalid=error.code; }
 expect(invalid).toBe('ERR_INVALID_ARG_TYPE');
});
"#,
    );
}

#[test]
fn closing_a_watch_removes_its_abort_listener() {
    check(
        "review-watch-abort-cleanup",
        r#"
import fs from 'node:fs';
test('normal close and abort release their listener references exactly once', async () => {
 fs.mkdirSync('abort-watched');
 const handlers=new Set();
 const signal={aborted:false,addEventListener(type,fn){handlers.add(fn)},removeEventListener(type,fn){handlers.delete(fn)}};
 const watcher=fs.watch('abort-watched',{signal});
 expect(handlers.size).toBe(1);
 const closed=new Promise(resolve=>watcher.once('close',resolve));
 watcher.close();await closed;
 expect(handlers.size).toBe(0);
 watcher.close();expect(handlers.size).toBe(0);
 const controller=new AbortController();
 const aborted=fs.watch('abort-watched',{signal:controller.signal});
 const done=new Promise(resolve=>aborted.once('close',resolve));
 controller.abort();await done;aborted.close();
});
"#,
    );
}
