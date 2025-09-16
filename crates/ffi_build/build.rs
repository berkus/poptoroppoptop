use interoptopus_backend_csharp::WriteTypes;

const INTEROP_FILE: &str = "../../csharp_proj_fake/Interop.cs";

fn main() {
    interoptopus_backend_csharp::Interop::builder()
        .inventory(ffi::inventory::ffi_inventory())
        .namespace_mappings(interoptopus::lang::NamespaceMappings::new("Test"))
        .dll_name("app".to_string())
        .write_types(WriteTypes::NamespaceAndInteroptopusGlobal)
        .build()
        .expect("Invalid inventory")
        .write_file(INTEROP_FILE)
        .expect("Failed to write interop file");

    // Force rerun when interop generated files change
    println!("cargo:rerun-if-changed={INTEROP_FILE}");
}
