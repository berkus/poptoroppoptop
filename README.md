the_common_lib - aka oxiffi, provides common types and fns/services

the_interop_impl - aka bridge, exports the_common_lib api, adding project-specific functionality

the_build_inventory - aka interop, used by build.rs to codegen, needs types from the_common_lib and the_interop_impl to export them.

app - the actual app library
