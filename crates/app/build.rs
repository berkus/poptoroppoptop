use interoptopus_backend_csharp::WriteTypes;

fn main() {
    interoptopus_backend_csharp::Interop::builder()
        .inventory(the_build_inventory::the_inventory())
        .namespace_mappings(interoptopus::lang::NamespaceMappings::new("Test"))
        .dll_name("app".to_string())
        .write_types(WriteTypes::NamespaceAndInteroptopusGlobal)
        .build()
        .expect("Invalid inventory")
        .write_file("../../csharp_proj_fake/Interop.cs")
        .expect("Failed to write interop file");

    // Force rerun when interop generated files change
    println!("cargo:rerun-if-changed=../../csharp_proj_fake/Interop.cs");
}
