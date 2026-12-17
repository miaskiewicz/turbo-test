#![cfg(unix)]
mod common;
use common::{turbo_test, Project};

fn fixture(name: &str, source: &str) -> Project {
    let project = Project::new(name);
    project.file("package.json", r#"{"type":"commonjs"}"#);
    project.file("contract.test.cjs", source);
    project
}

#[test]
fn defaults_do_not_add_optional_canvas_or_axe_helpers() {
    let project = fixture(
        "canvas-axe-off",
        r#"
      test('off',()=>{
        const ctx=document.createElement('canvas').getContext('2d');
        expect(typeof ctx.__getEvents).toBe('undefined');
        expect(()=>expect({violations:[]}).toHaveNoViolations).toThrow('Invalid Chai property: toHaveNoViolations');
      });
    "#,
    );
    let run = turbo_test(&project.dir, &["--environment", "turbo-dom"], &[]);
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn recorder_delegates_to_native_canvas_and_matcher_checks_real_result_shape() {
    let project = fixture(
        "canvas-axe-on",
        r#"
      test('on',()=>{
        const canvas=document.createElement('canvas'),ctx=canvas.getContext('2d');
        expect(ctx.canvas).toBe(canvas);expect(canvas.getContext('2d')).toBe(ctx);
        const measured=ctx.measureText('abc').width;expect(measured).toBeGreaterThan(0);
        ctx.__clearEvents();ctx.fillStyle='red';ctx.fillRect(1,2,3,4);
        expect(ctx.fillRect).toHaveBeenCalledWith(1,2,3,4);
        expect(ctx.__getEvents().map(x=>x.type)).toEqual(['fillStyle','fillRect']);
        expect(ctx.__getDrawCalls()[0].props).toEqual({x:1,y:2,width:3,height:4});
        const before=ctx.__getEvents().length;
        expect(()=>ctx.fill('bad')).toThrow();expect(ctx.__getEvents().length).toBe(before);
        ctx.__clearEvents();expect(ctx.__getEvents()).toEqual([]);
        expect(ctx.__getDrawCalls().length).toBe(1);
        expect(()=>expect({}).toHaveNoViolations()).toThrow('violations array');
        expect({violations:[]}).toHaveNoViolations();
      });
    "#,
    );
    let run = turbo_test(
        &project.dir,
        &["--environment", "turbo-dom"],
        &[("TURBO_CANVAS_MOCK", "1"), ("TURBO_AXE", "1")],
    );
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn requested_canvas_without_dom_and_invalid_flags_fail_clearly() {
    let project = fixture("canvas-axe-errors", "test('never',()=>{});");
    let run = turbo_test(
        &project.dir,
        &["--environment", "node"],
        &[("TURBO_CANVAS_MOCK", "1")],
    );
    assert_ne!(run.code, Some(0));
    assert!(format!("{}{}", run.stdout, run.stderr).contains("requires a DOM environment"));
    let run = turbo_test(&project.dir, &[], &[("TURBO_AXE", "invalid")]);
    assert_ne!(run.code, Some(0));
    assert!(format!("{}{}", run.stdout, run.stderr).contains("TURBO_AXE expects"));
}

#[test]
fn axe_fallback_missing_engine_fails_instead_of_reporting_accessibility_success() {
    let project = fixture("axe-no-engine", "require('jest-axe');test('never',()=>{});");
    let run = turbo_test(
        &project.dir,
        &["--environment", "turbo-dom"],
        &[("TURBO_AXE", "1")],
    );
    assert_ne!(run.code, Some(0));
    assert!(format!("{}{}", run.stdout, run.stderr).contains("requires a real installed axe-core"));
}

#[test]
fn installed_package_has_priority_over_optional_fallback() {
    let project = fixture(
        "axe-installed",
        "const plugin=require('jest-axe');test('installed',()=>expect(plugin.ownPackage).toBe(true));",
    );
    project.file(
        "node_modules/jest-axe/package.json",
        r#"{"main":"index.js"}"#,
    );
    project.file(
        "node_modules/jest-axe/index.js",
        "module.exports={ownPackage:true};",
    );
    let run = turbo_test(
        &project.dir,
        &["--environment", "turbo-dom"],
        &[("TURBO_AXE", "1")],
    );
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn reused_context_preserves_native_state_and_optional_recorder_identity() {
    let project = fixture(
        "canvas-reuse",
        r#"
      test('retained context',()=>{
        if(!globalThis.keptCanvas){globalThis.keptCanvas=document.createElement('canvas');}
        const ctx=keptCanvas.getContext('2d');
        if(globalThis.previousCanvasContext){
          expect(ctx).toBe(previousCanvasContext);
          expect(ctx.__getDrawCalls().length).toBeGreaterThan(0);
        }
        ctx.fillRect(0,0,1,1);expect(ctx.fillRect).toHaveBeenCalled();
        globalThis.previousCanvasContext=ctx;
      });
    "#,
    );
    let source = std::fs::read_to_string(project.path("contract.test.cjs")).unwrap();
    project.file("second.test.cjs", &source);
    let run = turbo_test(
        &project.dir,
        &["--environment", "turbo-dom", "--no-isolate", "--jobs", "1"],
        &[("TURBO_CANVAS_MOCK", "1")],
    );
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn recorder_rejects_unsupported_snapshots_before_native_calls_and_resets_transform() {
    let project = fixture(
        "canvas-recorder-overloads",
        r#"
      test('explicit recorder overloads',()=>{
        const ctx=document.createElement('canvas').getContext('2d');
        ctx.translate(4,5);ctx.setTransform();ctx.fillRect(0,0,1,1);
        expect(ctx.__getDrawCalls().at(-1).transform).toEqual([1,0,0,1,0,0]);
        const before=ctx.__getEvents().length,ops=ctx._ops.length;
        expect(()=>ctx.setTransform({a:2,d:3})).toThrow('object-form transforms are unsupported');
        const path=new Path2D();path.rect(0,0,2,2);
        for(const name of ['fill','stroke','clip'])expect(()=>ctx[name](path)).toThrow('Path2D snapshots are unsupported');
        expect(()=>ctx.roundRect(0,0,2,2,1)).toThrow('roundRect path snapshots are unsupported');
        expect(ctx.__getEvents().length).toBe(before);expect(ctx._ops.length).toBe(ops);
      });
    "#,
    );
    let run = turbo_test(
        &project.dir,
        &["--environment", "turbo-dom"],
        &[("TURBO_CANVAS_MOCK", "1")],
    );
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn host_matrix_bridge_keeps_constructor_identity_spy_arguments_and_native_spy_restore() {
    let project = fixture(
        "canvas-native-host-matrix",
        r#"
      test('host matrix bridge',()=>{
        const Constructor=DOMMatrix,ReadOnly=DOMMatrixReadOnly;
        const matrix=new Constructor([2,0,0,3,4,5]);
        const ctx=document.createElement('canvas').getContext('2d');
        const spy=ctx.setTransform;ctx.setTransform(matrix);
        expect(ctx.setTransform).toBe(spy);expect(spy.mock.calls.at(-1)[0]).toBe(matrix);
        expect(ctx.__getEvents().at(-1).transform).toEqual([2,0,0,3,4,5]);
        ctx.setTransform(new ReadOnly([3,0,0,4,5,6]));
        expect(ctx.__getEvents().at(-1).transform).toEqual([3,0,0,4,5,6]);
        expect(DOMMatrix).toBe(Constructor);expect(DOMMatrixReadOnly).toBe(ReadOnly);
        const prototype=HTMLCanvasElement.prototype,original=prototype.getContext;
        const getterSpy=jest.spyOn(prototype,'getContext').mockReturnValue(null);
        expect(document.createElement('canvas').getContext('2d')).toBe(null);
        getterSpy.mockRestore();expect(prototype.getContext).toBe(original);
        expect(typeof document.createElement('canvas').getContext('2d').__getEvents).toBe('function');
      });
    "#,
    );
    let run = turbo_test(
        &project.dir,
        &["--compat", "jest", "--environment", "turbo-dom"],
        &[("TURBO_CANVAS_MOCK", "1")],
    );
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
}
