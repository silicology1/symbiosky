use boa_engine::{
    builtins::promise::PromiseState, js_string, module::SimpleModuleLoader, Context, JsError,
    JsNativeError, JsValue, Module, NativeFunction,
};
use boa_parser::Source;
use std::{
    env,
    path::{Path, PathBuf},
    rc::Rc,
};

pub fn load_js_namespace(
    module_name: &str,
) -> Result<(Rc<SimpleModuleLoader>, Module, Context), String> {
    let root = env::current_dir().unwrap();
    println!("Project root: {:?}", root);

    // Dynamically resolve JS file path
    let js_file_path: PathBuf = root
        .parent()
        .unwrap()
        .join(format!("src-tauri/src/jsmodule/{}", module_name));
    let path: &Path = js_file_path.as_path();

    println!("JS file path: {:?}", path);

    let source = Source::from_filepath(path).unwrap();

    let module_pathbuf = root.parent().unwrap().join("src-tauri/src/jsmodule");
    let module_path: &Path = module_pathbuf.as_path();

    println!("Module base path: {:?}", module_path);

    // Create loader and context
    let loader = Rc::new(SimpleModuleLoader::new(module_path).unwrap());
    let mut ctx = Context::builder()
        .module_loader(loader.clone())
        .build()
        .unwrap();

    // Parse module
    let module = Module::parse(source, None, &mut ctx).unwrap();

    loader.insert(
        Path::new(module_path)
            .canonicalize()
            .unwrap()
            .join("main.mjs"),
        module.clone(),
    );

    // Load, link, evaluate
    {
        let promise_result = module
            .load(&mut ctx)
            .then(
                Some(
                    NativeFunction::from_copy_closure_with_captures(
                        |_, _, module, context| {
                            module.link(context)?;
                            Ok(JsValue::undefined())
                        },
                        module.clone(),
                    )
                    .to_js_function(ctx.realm()),
                ),
                None,
                &mut ctx,
            )
            .then(
                Some(
                    NativeFunction::from_copy_closure_with_captures(
                        |_, _, module, context| Ok(module.evaluate(context).into()),
                        module.clone(),
                    )
                    .to_js_function(ctx.realm()),
                ),
                None,
                &mut ctx,
            );

        let _ = ctx.run_jobs();

        match promise_result.state() {
            PromiseState::Pending => {
                println!("Module can't load");
            }
            PromiseState::Fulfilled(v) => {
                assert_eq!(v, JsValue::undefined());
            }
            PromiseState::Rejected(err) => {
                println!(
                    "{:?}",
                    JsError::from_opaque(err).try_native(&mut ctx).unwrap()
                );
            }
        }
    }

    // Return all objects, moving ctx (no lifetime or borrow issues)
    Ok((loader, module, ctx))
}

pub fn call_js_function(function_name: &str) -> Result<JsValue, String> {
    let module_name = "package.js";
    let (_loader, module, mut context) = load_js_namespace(module_name)?;

    let namespace = module.namespace(&mut context);
    let exported_fn = namespace
        .get(js_string!(function_name), &mut context)
        .map_err(|e| e.to_string())?;

    let callable = exported_fn
        .as_callable()
        .ok_or_else(|| format!("Export '{}' was not a function", function_name))?;

    let result = callable
        .call(&JsValue::undefined(), &[], &mut context)
        .map_err(|e| e.to_string())?;

    // With arguments

    //let result = mix.call(&JsValue::undefined(), &[5.into(), 10.into()], context)?;

    Ok(result)
}

pub fn call_js_function_with_args(
    function_name: &str,
    args: Vec<JsValue>,
) -> Result<JsValue, String> {
    let module_name = "atproto_wrapper.js"; // compiled JS file
    let (_loader, module, mut context) = load_js_namespace(module_name)?;

    let namespace = module.namespace(&mut context);
    let exported_fn = namespace
        .get(js_string!(function_name), &mut context)
        .map_err(|e| e.to_string())?;

    let callable = exported_fn
        .as_callable()
        .ok_or_else(|| format!("Export '{}' was not a function", function_name))?;

    let result = callable
        .call(&JsValue::undefined(), &args, &mut context)
        .map_err(|e| e.to_string())?;

    Ok(result)
}
