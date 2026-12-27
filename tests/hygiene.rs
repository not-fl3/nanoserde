use nanoserde::{DeBin, DeJson, DeRon, SerBin, SerJson, SerRon};

// Shadows the root `core` crate to verify derive macro path hygiene (#161).
#[allow(dead_code)]
mod core {}

#[derive(Debug, PartialEq, SerJson, DeJson, SerRon, DeRon, SerBin, DeBin)]
struct Named {
    a: i32,
    b: String,
}

#[derive(Debug, PartialEq, SerJson, DeJson, SerRon, DeRon, SerBin, DeBin)]
struct Tuple(i32, String);

#[derive(Debug, PartialEq, SerJson, DeJson, SerRon, DeRon, SerBin, DeBin)]
enum Choice {
    Unit,
    Tuple(i32),
    Struct { x: i32 },
}

#[derive(Debug, PartialEq, SerJson, DeJson, SerRon, DeRon)]
struct ProxyTarget(i32);

#[derive(Debug, PartialEq, SerJson, DeJson, SerRon, DeRon)]
#[nserde(proxy = "ProxyTarget")]
struct Proxied(i32);

impl From<&Proxied> for ProxyTarget {
    fn from(v: &Proxied) -> Self {
        ProxyTarget(v.0)
    }
}

impl From<&ProxyTarget> for Proxied {
    fn from(v: &ProxyTarget) -> Self {
        Proxied(v.0)
    }
}

#[test]
fn derive_macros_do_not_collide_with_local_core_module() {
    let named = Named {
        a: 42,
        b: "ok".to_string(),
    };
    assert_eq!(
        Named::deserialize_json(&named.serialize_json()).unwrap(),
        named
    );
    assert_eq!(
        Named::deserialize_ron(&named.serialize_ron()).unwrap(),
        named
    );
    assert_eq!(
        Named::deserialize_bin(&named.serialize_bin()).unwrap(),
        named
    );

    let tuple = Tuple(7, "hi".to_string());
    assert_eq!(
        Tuple::deserialize_json(&tuple.serialize_json()).unwrap(),
        tuple
    );
    assert_eq!(
        Tuple::deserialize_ron(&tuple.serialize_ron()).unwrap(),
        tuple
    );

    let choice = Choice::Struct { x: 9 };
    assert_eq!(
        Choice::deserialize_json(&choice.serialize_json()).unwrap(),
        choice
    );
    assert_eq!(
        Choice::deserialize_ron(&choice.serialize_ron()).unwrap(),
        choice
    );

    let proxied = Proxied(123);
    assert_eq!(
        Proxied::deserialize_json(&proxied.serialize_json()).unwrap(),
        proxied
    );
    assert_eq!(
        Proxied::deserialize_ron(&proxied.serialize_ron()).unwrap(),
        proxied
    );
}
