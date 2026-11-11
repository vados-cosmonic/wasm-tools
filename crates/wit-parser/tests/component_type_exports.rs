use anyhow::Result;
use wit_parser::decoding::{DecodeOptions, DecodedWasm, decode};
use wit_parser::{Resolve, Type, TypeDefKind, TypeId, TypeOwner, WorldId, WorldItem, WorldKey};

fn exported_type(resolve: &Resolve, world: WorldId, name: &str) -> TypeId {
    let WorldItem::Type { id, .. } = resolve.worlds[world].exports[&WorldKey::Name(name.into())]
    else {
        panic!("expected an exported type");
    };
    assert_eq!(resolve.types[id].owner, TypeOwner::World(world));
    id
}

#[test]
fn decode_value_type_exports_and_aliases() -> Result<()> {
    let bytes = wat::parse_str(
        r#"(component
            (type $number u32)
            (export $number-export "number" (type $number))
            (export "number-alias" (type $number-export))
            (core module $module (func (export "take") (param i32)))
            (core instance $instance (instantiate $module))
            (func (export "take") (param "value" $number-export)
                (canon lift (core func $instance "take"))))"#,
    )?;

    assert!(decode(&bytes).is_err());
    let mut options = DecodeOptions::default();
    options.component_type_exports(true);
    let DecodedWasm::Component(resolve, world) = options.decode(&bytes)? else {
        panic!("expected a concrete component");
    };
    let number = exported_type(&resolve, world, "number");
    assert!(matches!(
        resolve.types[number].kind,
        TypeDefKind::Type(Type::U32)
    ));
    let alias = exported_type(&resolve, world, "number-alias");
    assert!(matches!(resolve.types[alias].kind, TypeDefKind::Type(Type::Id(id)) if id == number));
    let WorldItem::Function(function) =
        &resolve.worlds[world].exports[&WorldKey::Name("take".into())]
    else {
        panic!("expected an exported function");
    };
    assert_eq!(function.params[0].ty, Type::Id(number));
    assert!(resolve.worlds[world].imports.is_empty());

    options.component_type_exports(false);
    assert!(options.decode(&bytes).is_err());
    Ok(())
}

#[test]
fn decode_resource_exports_and_aliases() -> Result<()> {
    let bytes = wat::parse_str(
        r#"(component
            (type $resource (resource (rep i32)))
            (export $resource-export "resource" (type $resource))
            (export "resource-alias" (type $resource-export)))"#,
    )?;
    let DecodedWasm::Component(resolve, world) = DecodeOptions::default()
        .component_type_exports(true)
        .decode_reader(bytes.as_slice())?
    else {
        panic!("expected a concrete component");
    };
    let resource = exported_type(&resolve, world, "resource");
    assert!(matches!(
        resolve.types[resource].kind,
        TypeDefKind::Resource
    ));
    let alias = exported_type(&resolve, world, "resource-alias");
    assert!(matches!(resolve.types[alias].kind, TypeDefKind::Type(Type::Id(id)) if id == resource));
    assert!(resolve.worlds[world].imports.is_empty());
    Ok(())
}

#[test]
fn unsupported_type_exports_return_an_error() -> Result<()> {
    let bytes = wat::parse_str(
        r#"(component (type $function (func)) (export "function" (type $function)))"#,
    )?;
    assert!(
        DecodeOptions::default()
            .component_type_exports(true)
            .decode(&bytes)
            .is_err()
    );
    Ok(())
}
