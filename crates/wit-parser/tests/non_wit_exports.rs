use anyhow::Result;
use wit_parser::decoding::{DecodedWasm, decode};
use wit_parser::{WorldItem, WorldKey};

#[test]
fn definitions_do_not_hide_function_and_instance_exports() -> Result<()> {
    let bytes = wat::parse_str(
        r#"(component
        (core module $module (func (export "run") (result i32) i32.const 42))
        (core instance $core (instantiate $module))
        (func $run (result u32) (canon lift (core func $core "run")))
        (component $nested)
        (instance $instance (export "run" (func $run)))
        (export "module" (core module $module))
        (export "nested" (component $nested))
        (export "run" (func $run))
        (export "instance" (instance $instance)))"#,
    )?;
    let DecodedWasm::Component(resolve, world) = decode(&bytes)? else {
        panic!("expected a concrete component");
    };
    let exports = &resolve.worlds[world].exports;
    assert_eq!(exports.len(), 2);
    assert!(matches!(
        exports[&WorldKey::Name("run".into())],
        WorldItem::Function(_)
    ));
    assert!(matches!(
        exports[&WorldKey::Name("instance".into())],
        WorldItem::Interface { .. }
    ));
    Ok(())
}

#[test]
fn definitions_only_decode_to_an_empty_world() -> Result<()> {
    let bytes = wat::parse_str(
        r#"(component
        (core module $module)
        (component $nested)
        (export "module" (core module $module))
        (export "nested" (component $nested)))"#,
    )?;
    let DecodedWasm::Component(resolve, world) = decode(&bytes)? else {
        panic!("expected a concrete component");
    };
    assert!(resolve.worlds[world].exports.is_empty());
    Ok(())
}

#[test]
fn omitted_definitions_are_still_validated() -> Result<()> {
    let bytes = wat::parse_str(
        r#"(component
        (component $nested (export "missing" (func 0)))
        (export "nested" (component $nested)))"#,
    )?;
    assert!(decode(&bytes).is_err());
    Ok(())
}

#[test]
fn type_exports_are_not_silently_omitted() -> Result<()> {
    let bytes =
        wat::parse_str(r#"(component (type $number u32) (export "number" (type $number)))"#)?;
    assert!(decode(&bytes).is_err());
    Ok(())
}
