pub fn ffi_inventory() -> interoptopus::inventory::Inventory {
    interoptopus::inventory::Inventory::builder()
        .register(interoptopus::function!(crate::public_api))
        .validate()
        .build()
}
