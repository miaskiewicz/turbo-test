//! Jest's native import namespace is independent of its CommonJS mock registry.
use super::*;

thread_local! {
    static NATIVE_IMPORT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(super) fn native_mode() -> bool {
    NATIVE_IMPORT.with(|mode| mode.get())
}

struct NativeImportGuard {
    previous: bool,
    cjs: bool,
}
impl NativeImportGuard {
    fn new() -> Self {
        Self {
            previous: NATIVE_IMPORT.with(|mode| mode.replace(true)),
            cjs: CJS_FIRST_RESOLUTION.with(|mode| mode.replace(false)),
        }
    }
}
impl Drop for NativeImportGuard {
    fn drop(&mut self) {
        NATIVE_IMPORT.with(|mode| mode.set(self.previous));
        CJS_FIRST_RESOLUTION.with(|mode| mode.set(self.cjs));
    }
}

pub(super) struct PendingNamespace {
    exports: v8::Global<v8::Value>,
    names: Vec<String>,
}

fn import_dir(resource: &str) -> Option<PathBuf> {
    REGISTRY
        .with(|registry| {
            registry
                .borrow()
                .bundle_src_dir
                .get(Path::new(resource))
                .cloned()
        })
        .or_else(|| Path::new(resource).parent().map(Path::to_path_buf))
}

pub(super) fn commonjs_entry(file: &Path) -> bool {
    JEST_PROJECT.with(|project| project.get()) && commonjs_typescript(file)
}

fn commonjs_typescript(file: &Path) -> bool {
    if !matches!(
        file.extension().and_then(|ext| ext.to_str()),
        Some("ts" | "tsx" | "cts")
    ) {
        return false;
    }
    nearest_tsconfig(file.parent().unwrap_or(file))
        .and_then(|config| crate::ts_cjs_interop::commonjs(&config))
        .unwrap_or(true)
}

fn import_method(file: &Path) -> &'static str {
    if !commonjs_typescript(file) {
        return "__ttJestEsmImport";
    }
    let raw = nearest_tsconfig(file.parent().unwrap_or(file))
        .is_some_and(|config| crate::ts_cjs_interop::enabled(&config));
    if raw {
        "__ttJestCjsRawImport"
    } else {
        "__ttJestCjsImport"
    }
}

fn import_hook<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    method: &str,
    dir: &Path,
    specifier: v8::Local<'s, v8::String>,
) -> Option<v8::Local<'s, v8::Value>> {
    let global = scope.get_current_context().global(scope);
    let key = v8::String::new(scope, method)?;
    let function = v8::Local::<v8::Function>::try_from(global.get(scope, key.into())?).ok()?;
    let dir = v8::String::new(scope, &dir.to_string_lossy())?;
    let undefined = v8::undefined(scope).into();
    function.call(scope, undefined, &[dir.into(), specifier.into()])
}

pub(super) fn import_or_real<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resource: v8::Local<'s, v8::Value>,
    specifier: v8::Local<'s, v8::String>,
) -> Option<v8::Local<'s, v8::Promise>> {
    let source = resource.to_rust_string_lossy(scope);
    let dir = import_dir(&source)?;
    let method = import_method(Path::new(&source));
    let value = import_hook(scope, method, &dir, specifier)?;
    match value.try_into().ok() {
        Some(promise) => Some(promise),
        None => dynamic_import(scope, resource, specifier),
    }
}

fn esm_key(dir: &Path, spec: &str) -> Option<PathBuf> {
    if is_node_builtin(spec) {
        return Some(builtin_mock_key(spec));
    }
    let saved = CJS_FIRST_RESOLUTION.with(|flag| flag.replace(false));
    let path = resolve_spec_as(spec, dir, true);
    CJS_FIRST_RESOLUTION.with(|flag| flag.set(saved));
    path
}

pub(super) fn native_key(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let dir = args.get(0).to_rust_string_lossy(scope);
    let spec = args.get(1).to_rust_string_lossy(scope);
    if let Some(path) = esm_key(Path::new(&dir), &spec) {
        if let Some(key) = v8::String::new(scope, &path.to_string_lossy()) {
            rv.set(key.into());
        }
    }
}

pub(super) fn native_namespace<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue,
) {
    let key = args.get(0);
    if let Some((module, namespace)) = namespace(scope, args.get(1), args.get(2)) {
        if !key.is_undefined() {
            let key = key.to_rust_string_lossy(scope);
            let module = v8::Global::new(scope, module);
            REGISTRY.with(|registry| registry.borrow_mut().jest_esm_modules.insert(key, module));
        }
        rv.set(namespace);
    }
}

fn namespace<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    exports: v8::Local<'s, v8::Value>,
    names: v8::Local<'s, v8::Value>,
) -> Option<(v8::Local<'s, v8::Module>, v8::Local<'s, v8::Value>)> {
    let names = v8::Local::<v8::Array>::try_from(names).ok()?;
    let keys: Option<Vec<_>> = (0..names.length())
        .map(|index| v8::Local::<v8::String>::try_from(names.get_index(scope, index)?).ok())
        .collect();
    let keys = keys?;
    let name = v8::String::new(scope, "<jest-esm-mock>")?;
    let module = v8::Module::create_synthetic_module(scope, name, &keys, evaluate);
    let hash = module.get_identity_hash().get();
    let pending = PendingNamespace {
        exports: v8::Global::new(scope, exports),
        names: keys
            .iter()
            .map(|key| key.to_rust_string_lossy(scope))
            .collect(),
    };
    REGISTRY.with(|registry| registry.borrow_mut().jest_esm_pending.insert(hash, pending));
    let result = evaluate_namespace(scope, module);
    REGISTRY.with(|registry| registry.borrow_mut().jest_esm_pending.remove(&hash));
    result.map(|namespace| (module, namespace))
}

fn evaluate_namespace<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    module: v8::Local<'s, v8::Module>,
) -> Option<v8::Local<'s, v8::Value>> {
    if module.instantiate_module(scope, resolve_callback) != Some(true) {
        return None;
    }
    let evaluation = module.evaluate(scope)?;
    chain_evaluation(scope, evaluation, module.get_module_namespace())
}

fn evaluate<'s>(
    context: v8::Local<'s, v8::Context>,
    module: v8::Local<v8::Module>,
) -> Option<v8::Local<'s, v8::Value>> {
    v8::callback_scope!(unsafe scope, context);
    let hash = module.get_identity_hash().get();
    let entry = REGISTRY.with(|registry| registry.borrow_mut().jest_esm_pending.remove(&hash));
    let entry = entry.or_else(|| throw_none(scope, "Jest ESM mock exports were disposed"))?;
    let exports = v8::Local::new(scope, &entry.exports).to_object(scope)?;
    for name in entry.names {
        let key = v8::String::new(scope, &name)?;
        let value = exports.get(scope, key.into())?;
        module.set_synthetic_module_export(scope, key, value)?;
    }
    resolved_synthetic_eval(scope)
}

pub(super) fn native_cache(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    _rv: v8::ReturnValue,
) {
    let operation = args.get(0).to_rust_string_lossy(scope);
    REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        match operation.as_str() {
            "capture" => registry.jest_esm_setup_modules = registry.jest_esm_modules.clone(),
            "restore" => {
                registry.jest_esm_modules = registry.jest_esm_setup_modules.clone();
                registry.jest_esm_module_scopes.clear();
            }
            "saveScope" => {
                let saved = registry.jest_esm_modules.clone();
                registry.jest_esm_module_scopes.push(saved);
            }
            "restoreScope" => restore_module_scope(&mut registry),
            _ => registry.jest_esm_modules.clear(),
        }
    });
}

fn restore_module_scope(registry: &mut Registry) {
    if let Some(saved) = registry.jest_esm_module_scopes.pop() {
        registry.jest_esm_modules = saved;
    }
}

pub(super) fn registered<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    dir: &Path,
    spec: &str,
) -> Option<v8::Local<'s, v8::Module>> {
    if !native_mode() {
        return None;
    }
    let specifier = v8::String::new(scope, spec)?;
    let key = import_hook(scope, "__ttJestEsmRegisteredKey", dir, specifier)?;
    if key.is_undefined() {
        return None;
    }
    let key = key.to_rust_string_lossy(scope);
    REGISTRY.with(|registry| {
        registry
            .borrow()
            .jest_esm_modules
            .get(&key)
            .map(|module| v8::Local::new(scope, module))
    })
}

pub(super) fn resolve<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    referrer: v8::Local<v8::Module>,
    spec: &str,
) -> Option<v8::Local<'s, v8::Module>> {
    if !native_mode() {
        return None;
    }
    let hash = referrer.get_identity_hash().get();
    let path = REGISTRY.with(|registry| registry.borrow().path_by_hash.get(&hash).cloned())?;
    registered(scope, path.parent()?, spec)
}

fn direct_dependencies(path: &Path) -> Vec<String> {
    use oxc_ast::ast::{ImportOrExportKind, Statement};
    if !matches!(detect_kind(path), Kind::Esm) {
        return Vec::new();
    }
    let Some(source) = read_transformed(path, false, false) else {
        return Vec::new();
    };
    let allocator = oxc_allocator::Allocator::default();
    let parsed = oxc_parser::Parser::new(&allocator, &source, oxc_span::SourceType::mjs()).parse();
    parsed
        .program
        .body
        .iter()
        .filter_map(|statement| match statement {
            Statement::ImportDeclaration(import)
                if import.import_kind != ImportOrExportKind::Type =>
            {
                Some(import.source.value.to_string())
            }
            Statement::ExportNamedDeclaration(export)
                if export.export_kind != ImportOrExportKind::Type =>
            {
                export
                    .source
                    .as_ref()
                    .map(|source| source.value.to_string())
            }
            Statement::ExportAllDeclaration(export)
                if export.export_kind != ImportOrExportKind::Type =>
            {
                Some(export.source.value.to_string())
            }
            _ => None,
        })
        .collect()
}

pub(super) fn native_dependencies(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let dir = args.get(0).to_rust_string_lossy(scope);
    let spec = args.get(1).to_rust_string_lossy(scope);
    let Some(path) = esm_key(Path::new(&dir), &spec) else {
        return;
    };
    // Linked modules keep their dependency graph even when a later mock is registered.
    let linked = REGISTRY.with(|registry| {
        registry
            .borrow()
            .esm_by_path
            .get(&path)
            .is_some_and(|module| {
                !matches!(
                    v8::Local::new(scope, module).get_status(),
                    v8::ModuleStatus::Uninstantiated | v8::ModuleStatus::Instantiating
                )
            })
    });
    if linked {
        rv.set(v8::null(scope).into());
    } else if args.get(2).is_array() {
        rv.set(args.get(2));
    } else if path.is_file() {
        rv.set(dependencies_value(scope, &path).into());
    }
}

fn dependencies_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    path: &Path,
) -> v8::Local<'s, v8::Array> {
    let dependencies = direct_dependencies(path);
    let dir = path.parent().unwrap_or(path).to_string_lossy();
    let pairs: Vec<_> = dependencies
        .iter()
        .filter_map(|spec| {
            let dir = v8::String::new(scope, &dir)?;
            let spec = v8::String::new(scope, spec)?;
            Some(v8::Array::new_with_elements(scope, &[dir.into(), spec.into()]).into())
        })
        .collect();
    v8::Array::new_with_elements(scope, &pairs)
}

pub(super) fn native_load<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue,
) {
    let dir = args.get(0).to_rust_string_lossy(scope);
    let Some(resource) = v8::String::new(
        scope,
        &Path::new(&dir)
            .join("__jest_esm_import__.mjs")
            .to_string_lossy(),
    ) else {
        return;
    };
    let Ok(specifier) = v8::Local::<v8::String>::try_from(args.get(1)) else {
        return;
    };
    let _native = NativeImportGuard::new();
    if let Some(promise) = dynamic_import(scope, resource.into(), specifier) {
        rv.set(promise.into());
    }
}

#[cfg(test)]
#[path = "jest_esm_mocks_tests.rs"]
mod tests;
