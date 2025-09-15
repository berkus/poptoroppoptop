#[interoptopus::ffi_function]
pub fn public_api(callback: the_common_lib::TheCallback) {
    callback.call(
        interoptopus::ffi::Slice::from_slice("great success!".as_bytes()),
        42.0,
    )
}
