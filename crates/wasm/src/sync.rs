//! The core's merge for a host that does its own Git. Trees are JS `Map`s of path to
//! `Uint8Array`.

use js_sys::{Array, Function, Map, Object, Reflect, Uint8Array};
use learning_studio_core::Error;
use learning_studio_core::sync::{self, Conflict, Tree};
use wasm_bindgen::prelude::*;

use crate::thrown;

#[wasm_bindgen]
pub fn synced(path: &str) -> bool {
    sync::synced(path)
}

fn tree(map: &Map) -> Result<Tree, JsValue> {
    let mut tree = Tree::new();
    let mut bad = false;
    map.for_each(
        &mut |value, key| match (key.as_string(), value.dyn_into()) {
            (Some(path), Ok(bytes)) => {
                let bytes: Uint8Array = bytes;
                tree.insert(path, bytes.to_vec());
            }
            _ => bad = true,
        },
    );
    if bad {
        let why = "a tree maps paths to Uint8Array".to_string();
        return Err(thrown(&Error::Refused(why)));
    }
    Ok(tree)
}

fn object(fields: &[(&str, &JsValue)]) -> Result<JsValue, JsValue> {
    let object = Object::new();
    for (name, value) in fields {
        Reflect::set(&object, &(*name).into(), value)?;
    }
    Ok(object.into())
}

/// `resolve` is given the trees as they came, and must not throw: `js/index.mjs` sees to it.
#[wasm_bindgen]
pub fn merge(base: &Map, ours: &Map, theirs: &Map, resolve: &Function) -> Result<JsValue, JsValue> {
    let (our_tree, their_tree) = (tree(ours)?, tree(theirs)?);
    // A side that holds nothing is new, or lost: it never deletes the other's files.
    let base_tree = if our_tree.is_empty() || their_tree.is_empty() {
        Tree::new()
    } else {
        tree(base)?
    };
    let mut host = |conflict: &Conflict| {
        let given = object(&[
            ("path", &conflict.path.into()),
            ("base", base),
            ("ours", ours),
            ("theirs", theirs),
        ])
        .ok()?;
        let answer = resolve.call1(&JsValue::NULL, &given).ok()?;
        answer.dyn_into::<Uint8Array>().ok().map(|b| b.to_vec())
    };
    let merged =
        sync::merge(&base_tree, &our_tree, &their_tree, &mut host).map_err(|e| thrown(&e))?;

    let bytes = |content: &[u8]| JsValue::from(Uint8Array::from(content));
    let out = Map::new();
    for (path, content) in &merged.tree {
        out.set(&path.into(), &bytes(content));
    }
    let both_kept: Array = merged.both_kept.iter().map(JsValue::from).collect();
    let set_aside = Array::new();
    for (path, content) in &merged.set_aside {
        set_aside.push(&object(&[
            ("path", &path.into()),
            ("content", &bytes(content)),
        ])?);
    }
    object(&[
        ("tree", &out),
        ("bothKept", &both_kept),
        ("setAside", &set_aside),
    ])
}
