use serde_json::Value;
use wasmi::{Caller, Config, Engine, Linker, Module, Store, StoreLimits, StoreLimitsBuilder};

struct State {
    limits: StoreLimits,
    settings: Vec<Value>,
    output: String,
}

// Each invocation has a fresh store. No WASI, filesystem, network or native handles.
pub fn run(bytes: &[u8], settings: Vec<Value>) -> Result<String, String> {
    let mut config = Config::default();
    config.consume_fuel(true);
    let engine = Engine::new(&config);
    let module = Module::new(&engine, bytes).map_err(|e| e.to_string())?;
    let limits = StoreLimitsBuilder::new()
        .memory_size(4 << 20)
        .memories(1)
        .tables(1)
        .table_elements(4096)
        .instances(1)
        .build();
    let mut store = Store::new(
        &engine,
        State {
            limits,
            settings,
            output: String::new(),
        },
    );
    store.limiter(|state| &mut state.limits);
    store.set_fuel(500_000).map_err(|e| e.to_string())?;
    let mut linker = Linker::<State>::new(&engine);
    linker
        .func_wrap(
            "velo",
            "get",
            |ctx: Caller<State>, key: i32, offset: i32| -> i32 {
                match ctx.data().settings.get(key as usize) {
                    Some(Value::Bool(v)) => i32::from(*v),
                    Some(Value::Number(v)) => v.as_i64().unwrap_or_default() as i32,
                    Some(Value::String(v)) => {
                        v.as_bytes().get(offset as usize).map_or(-1, |b| *b as i32)
                    }
                    _ => -1,
                }
            },
        )
        .map_err(|e| e.to_string())?;
    linker
        .func_wrap("velo", "put", |mut ctx: Caller<State>, code: i32| {
            if ctx.data().output.len() < 2048 {
                if let Some(c) = char::from_u32(code as u32) {
                    ctx.data_mut().output.push(c);
                }
            }
        })
        .map_err(|e| e.to_string())?;
    let instance = linker
        .instantiate(&mut store, &module)
        .and_then(|pre| pre.start(&mut store))
        .map_err(|e| e.to_string())?;
    let entry = instance
        .get_typed_func::<(), i32>(&store, "velo_run")
        .map_err(|e| e.to_string())?;
    let value = entry.call(&mut store, ()).map_err(|e| e.to_string())?;
    let output = &store.data().output;
    Ok(if output.is_empty() {
        value.to_string()
    } else {
        output.clone()
    })
}

#[test]
fn executes_and_limits_guest() {
    let module = b"\0asm\x01\0\0\0\x01\x05\x01\x60\0\x01\x7f\x03\x02\x01\0\x07\x0c\x01\x08velo_run\0\0\x0a\x06\x01\x04\0\x41\x2a\x0b";
    assert_eq!(run(module, vec![]).unwrap(), "42");
    let mut spin = module[..module.len() - 8].to_vec();
    spin.extend_from_slice(b"\x0a\x0a\x01\x08\0\x03\x40\x0c\0\x0b\0\x0b");
    assert!(run(&spin, vec![]).unwrap_err().contains("fuel"));
}
