pub fn the_inventory() -> interoptopus::inventory::Inventory {
    interoptopus::inventory::Inventory::builder()
        .register(interoptopus::function!(the_interop_impl::public_api))
        .validate()
        .build()
}
