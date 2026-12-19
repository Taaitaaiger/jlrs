# Changelog

## v0.25

- Static array types implement `Copy` if the element type is `Copy`.

- The `bytemuck` feature implements bytemuck's `Pod` and `Zeroable` traits for the static array types. The `bytemuck` features of `half` and `num-complex` are also enabled by this feature.

- Tentative support for Julia 1.14.0

- The `write_barrier` function has been removed and replaced by the `WriteSlot` and `WriteSlotAtomic` traits.

- parking_lot has been updated to version 0.13, all gc-safe synchronization primitives map to the updated types. In particular, `GcSafeRwLock` has gained a constant bool parameter `R` which indicates whether readers are prioritized over writers. If `R` is set to `true` readers are prioritized over writers, which may starve writers. The default value of `R` is `false`.

## v0.24

- Handle version compatibility solely through jlrs-compat.

- Support `TypeEq` in Julia 1.14.

- Increase MSRV to 1.97.

- Support Typecheck on values, not just types.

- `LocalScope::local_scope` is now panic-safe, but not exception-safe. `LocalScope::exception_safe_local_scope` is exception-safe, but not panic-safe. `LocalScope::unsized_local_scope` is exception-safe, but not panic-safe. Panic-unsafe methods are unsafe, panic-safe methods are safe. It is the responsibility of callers of any functions that can throw exceptions (generally `_unchecked` functions) that those exceptions do not jump over any exception-unsafe code. Code is exception-safe if the exception does not jump over any pending drops or `catch_unwind` calls.

- `catch_exceptions` no longer catches panics, but aborts.

- The module `jlrs::data::types::construct_type` has been divided into several submodules, only `ConstructType` and `TypeVarEnv` are still exported from the `construct_type` module. Other items can be found in the appropriate submodules.

- The trait method `ConstructType::type_id` has been with the constant `ConstructType::TYPE_ID`.

- The macro `define_fast_array_key` has been removed, the same syntax is supported by `define_fast_key`.

- The `args` module is now a submodule of the `call` module.

- Types from the StaticArrays package are supported when the `static-arrays` feature is enabled.

- The `jl-docs` feature can be enabled when building libraries that use `julia_module`. When this is enabled, the source links will link to the original documentation in the Rust crate.

- For-loops in `julia_module` can loop over constants in addition to types.

- The performance of type construction can be greatly improved by enabling the experimental `static-cache` feature. When this feature is enabled, the `static-generics` crate is used to cache constructed types.

## v0.23

- Implement `Clone` for `Tracked`. Note that this will break your code if the tracked type implements `Clone`, and the tracked handle was used to clone the data; this will now return a cloned handle, instead of the cloned underlying type.

- `julia_module!` has been reimplemented and precompilation is tested, bugs that surfaced when testing precompiled packages have been fixed.

- Items exported with `julia_module!` can be marked as `pub` to automatically export them from the generated module.

- `DataType::instantiate_unchecked` has been deprecated, call constructors instead.

- The custom derive macros, `StaticRef`, `StaticGlobal`, and `Module::typed_global_cached` now support eliding the `Main` module. For example, instead of `Main.Foo` can now be accessed as `Foo`.

- `Value::stdout` has been removed; the C-function it calls has been unavailable since Julia 1.11.

## v0.22

- Several aliases for `JuliaResult` have been added so they can be more easily returned from an exported funtion.

- The `JuliaResultExt` and `JuliaResultExt` extension traits have been added to expose methods to leak or root a result.

- It's no longer possible to spawn a multithreaded runtime, it must be started. Spawning has been removed to avoid issues due to adopting threads that live longer than the runtime thread.

- The multithreaded runtime uses scoped threads internally, this allows closures to reference non-static data and ensures the adopted threads have exited before the runtime thread, but requires calling `MtHandle::spawn` to spawn a new thread.

- Support for Julia 1.6 - 1.9 (pre-LTS versions) has been dropped.

- Version features have been removed, the appropriate version is detected at compile time and propagated automatically.

- The `Executor`, `AsyncTask`, and `PersistentTask` traits no longer use `async_trait`. To migrate existing `PersistentTask`s, remove the `async_trait`-annotation. `AsyncTask`s now take `self` by value, so to migrate them remove the annotation and change `&mut self` in `run` to `self`.

- The async runtime uses async closures for async scopes, and requires using at least Rust 1.85. The `AsyncTask` trait is implemented for all async closures `AsyncFnOnce(AsyncGcFrame) -> T`, so async closures can be used instead of implementing `AsyncTask`. The method `AsyncGcFrame::relaxed_async_scope` has been removed, async closures correctly handle the lifetime requirements.

- `ManagedRef` has been renamed to `ManagedWeak`. `Managed::as_ref` has been deprecated in favor of `Managed::as_weak`. `<Managed>Ref` types have been renamed to `Weak<Managed>`.

- The `into_weak` method has been added to `WeakManaged` which converts an arbitrary `WeakManaged` to a specific `Weak` type.

- The diagnostics feature has been removed, custom diagnostics are enabled by default.

- The environment variables `JLRS_CORE_REVISION`, `JLRS_CORE_REPO`, `JLRS_CORE_VERSION`, and `JLRS_CORE_NO_INSTALL` can be used to override the version of JlrsCore that is used.

- If a custom version of JlrsCore is requested, the requested version is installed before it is loaded.

- Methods that call a Julia function and track the arguments have been removed.

- The MSRV has been increased to 1.85.

- The closure in scopes is now taken as an `impl trait` to get rid of the (unnameable) generic, and the return type has been restored as a generic parameter.

- `Target::with_local_scope` has been moved to a new trait, `LocalScopeExt`, and like `LocalScope::local_scope` only takes its size as a constant generic. This trait also provides `LocalScopeExt::with_unsized_local_scope`.

- Many methods of `CCall` have been removed or turned into free-standing functions, the remainder has been deprecated. Use the `weak_handle` macro instead.

- `error_color`, `include`, and `using` have been moved from the different handle types (and `Value`) to a new trait, `Runtime`.

- `RuntimeSettings` has been added to allow targets to make use of the `Runtime` trait, it can be created by calling `Target::runtime_settings`.

- `Gc` is no longer implemented for `LocalHandle`, but is implemented for `GcInterface` which can be created for all active handles by calling `IsActive::gc_interface`.

- The old sync runtime has been removed.

- `AsyncHandle` and the content of the tuple module have been removed from the prelude.

- `LocalOutput` and `LocalReusableSlot` are now just `Output` and `ReusableSlot`, these types have gained a generic that expresses which kind of slot is targeted. Methods named `local_output` and `local_reusable_scope` are now named `output` and `reusable_scope`.

- `DataType::instantiate` has been removed, call the `DataType` as a constructor instead.

- Exporting a new global with `static` is no longer possible to account for changes in Julia, creating new globals with `Module::set_global(_unchecked)` will not work on Julia 1.12+.

- `Module::is_imported` has been removed.

- An example that shows how the multithreaded runtime can be used with rayon has been added.

- Cached data is guaranteed to be rooted.

- `()` maps to `Nothing`.

- Custom marking functions can be implemented with the `Mark` trait.

- `ParametricBase` and `ParametricVariant` have been removed, `OpaqueType` can now handle types with type parameters. Both `OpaqueType` and `ForeignType` are now derive traits.

- `Module::global_unchecked` can return `None` if the global value doesn't exist.

- `Module::function` has been removed, use `Module::global` instead.

- `LocalReturning` and `Returning` have been removed, a scope's output type has been moved to the scope methods. All kinds of scopes are covered by traits: `LocalScope`, `LocalScopeExt`, `Scope`, and `AsyncScope` are all unsafe and sealed traits.

- The managed type `Function` has been removed, there is now an abstract type constructor `Function` instead.

- Julia arrays can no longer be indexed with tuples, use arrays instead.

- `TryCatchFuture` has been removed.

- `IntoJlrsResult` has been removed in favor of supporting the `?` operator by implementing conversions from `Value` to `JlrsError` and `Box<JlrsError>`.

- A custom `NamedTuple` type has been added, the `named_tuple` macro has been moved to the new `jlrs::data::managed::named_tuple` module and now returns a `JlrsResult<NamedTuple>`. `ProvideKeywords::provide_keywords` now requires an instance of `NamedTuple` to be passed. Several methods to access named tuples, and create new named tuple that extend an existing one have been added. The old `Typecheck` placeholder has been removed in favor of the new `NamedTuple` type. `ProvideKeywords` and `WithKeywords` have been deprecated in favor of new methods for the `Call` and `CallAsync` traits that take a named tuple as an argument.

- `Call::call0`, `Call::call1`, `Call::call2`, and `Call::call3` have been deprecated in favor of using `Call::call`.

- All crates have been migrated to the 2024 edition of Rust.

- The `JULIA_DIR` environment variable has been renamed to `JLRS_JULIA_DIR`.

- Non-rooting targets are now called weak targets.

- jl-sys has been split into jl-sys and jlrs-sys. All extensions have been moved to jlrs-sys.

- The exception handler of `catch_exceptions` now takes an `Exception` and is called in the catch block.

## v0.21

- Support generating bindings for Julia enums with integer base types in combination with JlrsCore.Reflect and the `Enum` derive macro.

- Fix several bugs related to how type parameters are handled in code generated by `julia_module!`.

- `TypedValue::as_typed_ranked_array` and `TypedValue::as_typed_array` have been added, these methods convert a type value with an array type constructor to the corresponding `Typed(Ranked)Array` type.

## v0.20

- Add support for Julia 1.11. Bump MSRV to 1.77.

- The layout of builtin types defined by the C API like `jl_datatype_t` and `jl_module_t` are opaque to jlrs. Any access to their internals is delegated to functions defined in jl-sys's support library.

- The support library can be compiled with support for cross-language LTO by enabling the `lto` feature.

- Bindings to the C API are written manually. A few features of Julia make it annoying to use bindgen to generate them.

- Unused internal types have been removed, `Expr` is no longer considered an internal type.

- Static symbols can be defined with the `define_static_symbol` macro.

- Arrays have been redesigned to be more consistent with the rest of jlrs: there is a single fundamental array type, `ArrayBase`, and a bunch of aliases that expose additional static type information if desired. The first type parameter of a `TypedArray` is the type constructor of the element type, not the element type's layout. Many functions now return a `TypedArray` instead of an `Array`.

- Array functions that have been removed in Julia 1.11, like `jl_reshape_array`, have been removed completely. Call the Julia function instead.

- Separate types are used for different array accessors.

- The `construct_type_with_env` method has been added to `ConstructType`, it can be used to construct types which take type parameters from an environment.

- Async callbacks have been removed from `julia_module`. You can use `BackgroundTask` or `DelegatedTask` instead, the latter is available since Julia 1.9. Background tasks can't access Julia data or call into Julia, delegated tasks can.

- `RustResult` has been removed.

- Generic functions that take type parameters from an environment can be exported to Julia with `julia_module`.

- Support for async-std has been dropped.

- The async runtime can no longer be created with additional worker threads. Tasks no longer have an affinity.

- tokio's oneshot channel is always used to transfer the result of a task.

- async-channel is always used to communicate with the async runtime and persistent tasks.

- The `AsyncRuntime` trait has been renamed to `Executor`. Fewer functions and types have to be implemented to define a custom executor.

- A multithreaded runtime is available when `multi-rt` is enabled, it requires using at least Julia 1.9. It allows calling into Julia from arbitrary threads, and can be combined with the async runtime to create thread pools that can call into Julia. These thread pools replace the worker threads the async runtime used to have.

- The number of threads that Julia starts can be configured with `Builder`, even if no async runtime is used.

- The sync runtime has been deprecated in favor of the local runtime. The feature `sync-rt` has been renamed to `local-rt`.

- The Julia runtime is accessed through handles. Different runtime modes have different handle types; e.g. the local runtime has a `LocalHandle`, the async runtime an `AsyncHandle`, etc.

- `WeakHandle` has been added as an alternative to `Unrooted`, a `WeakHandle` can be acquired from any thread known to Julia and is pinned to the current stack frame.

- The local runtime does not automatically allocate a stack, this can be done manually with the `Stack::with_stack` method. Using local scopes is strongly recommended over dynamic scopes. All handles can allocate a stack.

- Scopes can return arbitrary types, the return type is no longer required to be a `JlrsResult`.

- Custom diagnostics are emitted when `ValidLayout`, `Unbox`, `IntoJulia`, `ConstructType`, `Typecheck` or `ForeignType` has not been implemented to explicitly warn you probably don't want `ForeignType`'s blanket impementations for these traits.

- Initializing Julia is considered safe as long as no custom system image is used.

## v0.19

- A GC-safe `GcSafeRwLock`, `GcSafeMutex`, `GcSafeFairMutex`, and `GcSafeOnceLock` have been added. These synchronization primitives allow for garbage to be collected while waiting for access to be granted.

- The `ConstructType` trait has gained an associated type and constant, and two new trait methods. The associated `Static` type provides a unique, static Rust type for the type constructor, which must be `Self` with static lifetimes. The associated constant `CACHEABLE` indicates whether the constructed type should be cached if it's a leaf type. The `construct_type` method uses the cached entry if it's available, or construct and cache it when supported otherwise. The `construct_type_uncached` method always constructs the type without checking if a cached entry exists. The `type_id` method returns the type id of the associated `Static` type, which is used internally as a key for the cache.

- `Value`s can be instantiated from a layout and a type constructor with `Value::try_new_with`. This method copies the provided layout from Rust to Julia if the provided type constructor is compatible with the provided layout. This method is also available for `TypedValue`.

- The `ValidLayout` trait has gained a `type_object` method. This method must return the Julia type object associated with this type. Its main use is correctly handling unions in `Value::try_new_with`.

- The `ParametricBase` and `ParametricVariant` traits have been added which let you create opaque types with type parameters.

- Opaque types, functions, methods and async functions with type parameters can be exported by iterating over an array of types with a `for` loop in `julia_module`. These loops can be nested, types provided by outer loops can be used in inner loops. Duplicate implentations are filtered as long as the item is only exported once.

- Constantly-sized frames can be allocated on the stack by creating a local scope, all targets allow creating a new local scope. This construct is used for all functions that used to take an `ExtendedTarget`, they now only need a `Target`. This involves three new targets: `LocalGcFrame`, `LocalOutput`, and `LocalReusableSlot`. Trying to reserve a new slot when the frame is full causes a `panic`.

- Functions and methods exported by the `julia_module` macro no longer need to return a `RustResultRet` to throw an exception. The exception can now be thrown directly from Rust. The return type of the exported function no longer needs to account for exceptions if they can only occur due to tracking `self`. If a function should throw an exception, the function can return either a `JlrsResult<RetTy>` or a `Result<RetTy, ValueRet>`. Such a result will either be converted to the output type or thrown as an exception.

- The `c-unwind` feature has been added. When this feature is enabled, all C functions use the `C-unwind` ABI rather than the `C` ABI.

- `Symbol`s and constructed types are cached. Accessing a global in a module can also be cached with `Module::typed_global_cached`.

- Exceptions can be caught by calling `catch_exceptions`.

- Exported functions and methods can be declared to be GC-safe with the `#[gc_safe]` attribute.

- Exported methods that take `self` can skip tracking with the `#[untracked_self]` attribute.

- Types that have no pointer fields can implement `IsBits`. This trait is automatically derived if appropriate by `JlrsCore.Reflect.reflect`.

- Type constructors can be associated with their layout by implementing `HasLayout`. This trait is automatically derived if appropriate by `JlrsCore.Reflect.reflect`, or implemented by blanket implementation if the type constructor and layout are the same type.

- `Value::new_named_tuple` takes a sized array of key-value pairs to avoid heap-allocations.

- A `DimsExt` trait has been added to optimize creating new arrays. While `Dims` can be implemented by crates that use jlrs, `DimsExt` is sealed.

- When a runtime feature is enabled fast TLS is enabled. Crates like rustfft-jl that don't embed Julia must not enable any runtime features.

- Exported functions and methods that should throw can do so by returning a `JlrsResult` or `Result<_, ValueRet>`. `RustResult` has been deprecated in favor of returning one of these types.

- Some functions need to insert additional arguments before the provided arguments. Examples include calling functions with keyword arguments and functions that call a Julia function asynchronously. These functions now take their arguments as an implementation of `Values`, which can add the extra arguments without having to allocate space for them on the heap if the number of arguments is known at compile-time.

- `Call::call_unchecked` has been added to call a Julia function without catching the exception if one is thrown.

- Type aliases can be defined with the `julia_module` macro.

- The `full-no-rt` feature has been added to allow selecting all features except runtimes.

## v0.18

- jlrs is compatible with Julia 1.7 again, but this version isn't actively tested or supported. Version features have been added to select a particular version of Julia, picking a specific version is required.

- The `wrappers` module has been renamed to `data`. Pointer wrappers are now called managed data, and inline wrappers are layouts. Traits and methods dealing with wrappers have been renamed accordingly.

- The traits in the `layout` module have been moved to the `data` module. Most can be found in `data::layout`, `typecheck` has been moved to `data::types`, and `field_index::FieldIndex` has been moved to `data::managed::value::field_accessor`.

- Tasks must now declare their affinity with an associated `Affinity` type, the affinity can be either `DispatchAny`, `DispatchMain`, or `DispatchWorker`. The `try_` methods have been removed from `AsyncJulia`, the non-try methods are now sync and return a `Dispatch` which is used to actually dispatch the task to the async runtime. Which dispatching methods are available for the returned instance of `Dispatch` depends on the `Affinity` of the task. There is both an async and a sync variant for each dispatching method, the async variant waits until the task can be dispatched, the sync variant returns the dispatcher if the targeted queue is full to allow retrying to dispatch the task.

- The `Compatible` trait has been added which allows a type that implements `ValidLayout` to declare that it has exactly the same layout as another type. The `CompatibleCast` trait lets references to and arrays of types that implement `ValidLayout` to be cast to that compatible type without copying the data.

- `ForeignType` requires `Send + Sync`, whether a `ForeignType` is large or contains pointers to managed data is now expressed with the associated constant `LARGE`, the super type is returned by the trait method `ForeignType::super_type`. Foreign types can be reinitialized with `reinit_foreign_type`, which is available since Julia 1.9.

- `OpaqueType` has been added, which is similar to `ForeignType` except that it can't contain any references to Julia data.

- A managed type for `Binding` has been added, this is available since Julia 1.10.

- The `Jlrs` Julia module is no longer included with jlrs, but published as a separate package, `JlrsCore`.

- The jlrs-derive crate is now part of jlrs-macros. Two additional macros are available: `julia_version` can be used as an alternative to writing big cfgs to handle differences between Julia versions, and `julia_module` to generate the data that `JlrsCore.Wrap` uses to make the exported functions, methods, types, constant and globals available in a Julia module.

- Several traits have been added to implement the `julia_module` macro: `CCallArg`, `CCallReturn`, and `ConstructType`, the first two provide a mapping from a Rust type to the types Julia should use in generated Julia functions, the latter is used to construct the `DataType` at runtime. The managed type `TypedValue` has been added to make more types constructible, and `RustResult` to enable writing fallible `ccall`able functions. Similarly, `RankedArray` and `TypedRankedArray` have been added. A `CCallRef` type has been added to work with Julia `Ref`s that have been used as arguments of `ccall`ed functions.

- The `no-link` feature has been added to skip linking Julia.

- `Dims::n_dimensions` has been renamed to `Dims::rank`.

- `RankedArray` and `TypedRankedArray` have been added to the `array` module.

- `Symbol::generate` and `Symbol::generate_tagged` have been added.

- `LeakedValue` has been removed in favor of making managed data generally leakable by erasing the `'scope` lifetime with `Managed::leak` or `Ref::leak`.

- `CCall` now has `invoke` methods to avoid having to manually create a stack frame.

- Global Julia data can be cached in a static container by using `StaticGlobal` and `StaticRef`.

- `TrackArray` has been removed, the trait methods are now implemented directly by `(Typed)Array`. The tracking methods have been renamed to `track_shared` and `track_exclusive`.

- `DataType` methods that depend on the type having a layout return `None` if the type has no layout.

- Methods that can catch a thrown exception are now available on Windows in combination with Julia 1.6.

## v0.17

- Atomic struct fields are now atomic in the generated bindings.

- `Value` implements `PartialEq` for all wrapper types, allowing a value to be compared with any other wrapper type directly.

- `JuliaString::to_bytes` has been renamed to `JuliaString::as_bytes`, and returns all data.

- If a `JuliaString` is unboxed and contains non-utf8 data, all data is returned as a `Vec<u8>` rather than stopping at the first null character.

- The GC stack is now implemented as a foreign type and can be resized. Methods that could previously only fail due to allocation errors are now infallible. `AllocError` has been removed.

- When the sync runtime or `CCall` is used, a reference to a `StackFrame` must be provided.

- `Frame`, `Mode`, `Sync` and `Async` have been removed.

- `AsyncGcFrame` implements `Deref<Target = GcFrame>` and `DerefMut`. Several methods that previously took a mutable reference to a frame now take a mutable reference to a `GcFrame` specifically.

- Some fields of `Task` and `TypeName` can only be accessed if the `extra-fields` feature is enabled.

- Methods that return Julia take a `Target`, `ExceptionTarget`, or one of their extended variants. Both rooting and non-rooting targets exists, specific methods that returned unrooted data have been removed because methods that take a target can return rooted or unrooted data depending on the used target. `Scope` and `PartialScope` have been removed completely.

- Mutable references to `Output` implement `Target`, if used as a `Target` the returned data is rooted until the borrow ends.

- Methods of the `Gc` trait take `self` by reference.

- A ledger is used to track borrowed Julia data, instances of `Array`s and `Value`s can be tracked.

- `CCall::null_scope` and `NullFrame` have been replaced with `CCall::stackless_scope`.

- `Ref::leak` and `Ref::data_ptr` have been added.

- `async_util::task::sleep` has been added.

- When calling Julia functions, it can now be checked that none of the arguments are borrowed from Rust.

- It's no longer possible to provide a backing channel for an async runtime.

- A `nightly` feature is available to test the latest nightly Julia features.

- When the `nightly` feature is enabled, the async runtime can be started with additional worker threads.

- When the `nightly` feature is enabled, tasks are scheduled on one of the two available thread pools depending on the method.

- The `ForeignType` trait has been added which can be used to create new foreign types with custom mark functions.

- `AsyncJulia::post_blocking_task` has been added, which can be used to schedule a blocking task on an arbitrary thread owned by Julia.

- `PersistentTask::State` is a GAT, which gets rid of the lifetime-hack that allows the state to contain Julia data.

- `Ref` wraps a `NonNull` pointer to Julia data, like wrappers do. Undefinedness is expressed through `Option`.

- Uses of `ValidLayout` have been mostly replaced with `ValidField`. `ValidField` is not implemented for mutable structs because they're not stored inline when used as a field of some other type.

- `CCall::throw_exception` has been added and can be used to throw an exception from a `ccall`ed function.

- Add `Affinity` so tasks can be explicitly scheduled on the main runtime thread.

- `Global` has been renamed to `Unrooted`.

## v0.16

- Support for Julia 1.7 has been dropped, by default Julia 1.8 is targeted.

## v0.15

- jlrs can be used with 32-bits versions of Julia on Linux by enabling the `i686` feature.

- Methods that can catch exceptions thrown by Julia, eg `Module::set_const`, return a `JlrsResult<JuliaResult<T>>`.

- The `Global` provided to `PersistentTask::run` now has the `'static` lifetime.

- The methods `AsyncFrame::relaxed_async_scope_(with_capacity)` have been added to work around the limitation that `AsyncFrame::relaxed_async_scope` can't return return data that lives shorter than the frame that created it.

- Elided lifetimes have been added to methods that create arrays with data borrowed from Rust, eg `Array::from_slice`. Such arrays can now be returned from async scopes when `AsyncFrame::relaxed_async_scope_(with_capacity)` is used.

- The number of threads can be set with `AsyncRuntimeBuilder::n_threads` when the `lts` feature is enabled.

## v0.14

- `TemporarySymbol` has been renamed to `ToSymbol`. The method `ToSymbol::to_symbol` has been added to this trait.

- The wrappers for `CodeInstance`, `Expr`, `MethodInstance`, `MethodMatch`, `MethodTable`, `Method`, `OpaqueClosure`, `SSAValue`, `TypemapEntry`, `TypemapLevel` and `WeakRef` are considered internal types, they are only available when the `internal-types` feature is enabled.

- `Array::copy_inline_data` and `TypedArray::copy_inline_data` require a reference to a `Frame`.

- `CopiedArray::splat` returns a boxed slice instead of a `Vec`.

- `Align`, `BitsUnionContainer`, and `Flag` are sealed traits.

- All methods of the `Gc` trait are safe.

- Mutating Julia data is considered unsafe, as a result `Module::set_global` and related methods are unsafe. So are all methods that provide mutable access to array data. Unchecked methods are unsafe because not catching Julia exceptions is unsound when calling Rust from Julia.

- `Array::as_typed_array` has been renamed to `Array::try_as_typed`.

- Outputs reserve a slot in a frame and immediately set this slot when they're used. Multiple outputs can exists for the same frame simultaneously.

- Methods like `Scope::value_scope` and `AsyncFrame::async_value_scope` have been removed because `Frame::scope` and `AsyncFrame::async_scope` can return rooted data that outlives the frame.

- The `Scope` trait no longer has a `'data` lifetime and most of its methods have been moved to the `Frame` trait. The `ScopeExt` trait has been removed completely, `ScopeExt::scope_with_slots` has been renamed to `Frame::scope_with_capacity`. The `PartialScope` trait has been added which allows calling methods that only need to root a single value with an `Output`.

- Methods that return rooted data return the appropriate type, eg `Array::new` returns an `Array`.

- All pointer wrapper types provide a `root` method that can be used to safely extend their lifetime using an `Output`.

- The `AsUnrooted` trait has been removed.

- Most of the extensions defined in the extensions module have moved: `jlrs::extensions::f16` to `jlrs::wrappers::inline::f16`. `jlrs::extensions::ndarray` to `jlrs::convert::ndarray`, `jlrs::extensions::multitask` to `jlrs::multitask`, and `jlrs::extensions::pyplot` to `jlrs::pyplot`.

- Pointer wrapper types don't implement `ValidLayout`, only `Ref` and inline wrappers do.

- Raw fields can be accessed with a `FieldAccessor`, the `raw_field` methods have been removed.

- Add a `FieldIndex` trait which is used in combination with a `FieldAccessor` to access arbitrary fields.

- A wrapper for `Nothing`/`nothing` has been added.

- `Dims::index_of` takes `dim_index` by reference.

- `Array::element_size` and `TypedArray::element_size` have been added.

- `DataType::field_type_unchecked` and `DataType::field_index` have been added.

- `GC::enable_logging` has been added.

- The `call` module has been moved from `jlrs::wrappers::ptr::call` to `jlrs::call`.

- The `prelude` module can be disabled by opting out of the default features.

- The different runtimes have been moved to the `runtime` crate. Both the sync and async runtime can no longer be initialized directly, but require using a `RuntimeBuilder` or `AsyncRuntimeBuilder`. To create an async runtime an implementation of `AsyncRuntime` and a backing channel that implements `Channel` must be provided. `AsyncRuntimeBuilder::start_async` is a sync function.

- All methods that send a new task to the async runtime take a `OneshotSender` and return an error rather than panicking if they fail.

- Like the async runtime, creating new `PersistentTask`s requires providing a backing channel.

- `Array::reshape` is available for arrays that have data originating from Rust. Unchecked versions of `Array::reshape`, `Array::grow_begin`, `Array::grow_end`, `Array::del_begin`, and `Array::del_end` are available.

- `Array::from_vec` and `Array::from_slice` can return an error, unchecked versions are also available.

- A `TypedArray` can be created directly, and generally offers the same API as `Array` does.

- Methods that take multiple values as `AsMut` now only need `AsRef` because the data is never mutated from C.

- `SimpleVector` no longer has a type to indicate the type of its contents because this property can't be checked with `ValidLayout` or `Typecheck`. Instead, a type can now be provided when accessing the contents which is checked for compatibility at runtime.

- The `ValidLayout` trait has an associated constant `IS_REF` to indicate whether the implementor is an inline or pointer wrapper type.

- Add `all-features-override` feature that disables the `lts` and `debug` features when `all-features` is `true`.

- The contents `JlrsPyPlot.jl` are no longer evaluated automatically when the `pyplot` feature has been enabled, `PyPlot::init` must be called.

- The `Dims` trait and `Frame` types are no longer included in the prelude.

- There's a single type that provides possibly mutable access to the contents of an array, `ArrayAccessor`, which replaces the large number of types that previously provided this access. A distinction is made between element types that are stored inline which have no and those that have some pointer fields.

- `NdArray` has been split into `NdArrayView` and `NdArrayViewMut`. Rather than a typed array, their trait methods take a (mutable) reference to an `ArrayAccessor` or `CopiedArray` instead.

- `JlrsError` has been split into several error types and unused variants have been removed.

- `JuliaString::as_slice` has been renamed to `JuliaString::to_bytes`, `Symbol::as_slice` has been renamed to `Symbol::as_bytes`.

- `Symbol::new_bytes_unchecked` has been added.

- Closures and async trait methods that are called in a scope take a frame by value instead of by mutable reference. This gets rid of the need to reborrow the frame.

- `CallExt` has been renamed to `ProvideKeywords`, `CallExt::with_keywords` to `ProvideKeywords::provide_keywords`.

- Type aliases for `Ref` have been moved to the module that also defines their associated pointer wrapper.
