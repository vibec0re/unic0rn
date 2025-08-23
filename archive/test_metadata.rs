use wasmtime::{Engine, Module, Store, Instance};

fn main() {
    let wasm = std::fs::read("target/wasm32-unknown-unknown/release/unic0rn_hello.wasm").unwrap();
    
    let engine = Engine::default();
    let module = Module::new(&engine, &wasm).unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    
    let get_metadata = instance.get_typed_func::<(), i32>(&mut store, "get_metadata").unwrap();
    let get_metadata_len = instance.get_typed_func::<(), i32>(&mut store, "get_metadata_len").unwrap();
    
    let metadata_ptr = get_metadata.call(&mut store, ()).unwrap();
    let metadata_len = get_metadata_len.call(&mut store, ()).unwrap();
    
    println!("Metadata ptr: {}, len: {}", metadata_ptr, metadata_len);
    
    let memory = instance.get_memory(&mut store, "memory").unwrap();
    let data = memory.data(&store);
    let ptr = metadata_ptr as usize;
    let len = metadata_len as usize;
    
    if ptr + len <= data.len() {
        let metadata_bytes = &data[ptr..ptr + len];
        println!("Metadata bytes: {:?}", &metadata_bytes[..20.min(metadata_bytes.len())]);
        
        // Try to deserialize CBOR
        match serde_cbor::from_slice::<serde_cbor::Value>(metadata_bytes) {
            Ok(val) => println!("CBOR value: {:?}", val),
            Err(e) => println!("CBOR error: {}", e),
        }
    }
}