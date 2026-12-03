//! A writer for the little part of Godot 3's binary resource format (`.scn`, uncompressed `RSRC`) that a packed scene
//! needs. RPG in a Box stores its widgets this way (Godot 3.1).

use std::collections::HashMap;

/// A Godot variant.
#[derive(Clone, Debug)]
pub enum V {
    Nil,
    Bool(bool),
    Int(i32),
    Real(f32),
    Str(String),
    Vec2(f32, f32),
    Rect2(f32, f32, f32, f32),
    Color(f32, f32, f32, f32),
    /// External resource (index in the external list).
    Ext(u32),
    /// Internal resource (number of its `local://N` path).
    Int_(u32),
    Dict(Vec<(String, V)>),
    Array(Vec<V>),
    Raw(Vec<u8>),
    IntArray(Vec<i32>),
    StrArray(Vec<String>),
}

fn put_u32(o: &mut Vec<u8>, v: u32) {
    o.extend_from_slice(&v.to_le_bytes());
}

fn put_str(o: &mut Vec<u8>, s: &str) {
    put_u32(o, s.len() as u32 + 1);
    o.extend_from_slice(s.as_bytes());
    o.push(0);
}

fn put_var(o: &mut Vec<u8>, v: &V) {
    match v {
        V::Nil => put_u32(o, 1),
        V::Bool(b) => {
            put_u32(o, 2);
            put_u32(o, *b as u32);
        }
        V::Int(i) => {
            put_u32(o, 3);
            put_u32(o, *i as u32);
        }
        V::Real(f) => {
            put_u32(o, 4);
            o.extend_from_slice(&f.to_le_bytes());
        }
        V::Str(s) => {
            put_u32(o, 5);
            put_str(o, s);
        }
        V::Vec2(x, y) => {
            put_u32(o, 10);
            o.extend_from_slice(&x.to_le_bytes());
            o.extend_from_slice(&y.to_le_bytes());
        }
        V::Rect2(x, y, w, h) => {
            put_u32(o, 11);
            for f in [x, y, w, h] {
                o.extend_from_slice(&f.to_le_bytes());
            }
        }
        V::Color(r, g, b, a) => {
            put_u32(o, 20);
            for f in [r, g, b, a] {
                o.extend_from_slice(&f.to_le_bytes());
            }
        }
        V::Ext(i) => {
            put_u32(o, 24);
            put_u32(o, 3);
            put_u32(o, *i);
        }
        V::Int_(i) => {
            put_u32(o, 24);
            put_u32(o, 2);
            put_u32(o, *i);
        }
        V::Dict(d) => {
            put_u32(o, 26);
            put_u32(o, d.len() as u32);
            for (k, v) in d {
                put_var(o, &V::Str(k.clone()));
                put_var(o, v);
            }
        }
        V::Array(a) => {
            put_u32(o, 30);
            put_u32(o, a.len() as u32);
            for v in a {
                put_var(o, v);
            }
        }
        V::Raw(b) => {
            put_u32(o, 31);
            put_u32(o, b.len() as u32);
            o.extend_from_slice(b);
            while o.len() % 4 != 0 {
                o.push(0);
            }
        }
        V::IntArray(a) => {
            put_u32(o, 32);
            put_u32(o, a.len() as u32);
            for i in a {
                put_u32(o, *i as u32);
            }
        }
        V::StrArray(a) => {
            put_u32(o, 34);
            put_u32(o, a.len() as u32);
            for s in a {
                put_str(o, s);
            }
        }
    }
}

/// A node of a packed scene.
pub struct Node {
    /// Index of the parent node; -1 for the root.
    pub parent: i32,
    pub kind: &'static str,
    pub name: String,
    /// External `PackedScene` this node is an instance of.
    pub instance: Option<u32>,
    pub props: Vec<(&'static str, V)>,
}

/// A packed scene: external resources, internal resources (images, textures, fonts) and nodes.
#[derive(Default)]
pub struct Scene {
    pub external: Vec<(&'static str, String)>,
    internal: Vec<(&'static str, Vec<(&'static str, V)>)>,
    pub nodes: Vec<Node>,
}

impl Scene {
    pub fn ext(&mut self, kind: &'static str, path: &str) -> u32 {
        if let Some(i) = self.external.iter().position(|(_, p)| p == path) {
            return i as u32;
        }
        self.external.push((kind, path.to_string()));
        self.external.len() as u32 - 1
    }

    /// Adds an internal resource and returns the number it is referred to by.
    pub fn internal(&mut self, kind: &'static str, props: Vec<(&'static str, V)>) -> u32 {
        self.internal.push((kind, props));
        self.internal.len() as u32
    }

    fn bundled(&self) -> V {
        let mut names: Vec<String> = Vec::new();
        let mut name_at: HashMap<String, i32> = HashMap::new();
        let mut name = |s: &str, names: &mut Vec<String>| -> i32 {
            *name_at.entry(s.to_string()).or_insert_with(|| {
                names.push(s.to_string());
                names.len() as i32 - 1
            })
        };
        let mut variants: Vec<V> = Vec::new();
        let mut nodes: Vec<i32> = Vec::new();
        for n in &self.nodes {
            let kind = name(n.kind, &mut names);
            let own = name(&n.name, &mut names);
            let instance = match n.instance {
                Some(i) => {
                    variants.push(V::Ext(i));
                    variants.len() as i32 - 1
                }
                None => -1,
            };
            nodes.extend([n.parent, if n.parent < 0 { -1 } else { 0 }, kind, own, instance, n.props.len() as i32]);
            for (k, v) in &n.props {
                let k = name(k, &mut names);
                variants.push(v.clone());
                nodes.extend([k, variants.len() as i32 - 1]);
            }
            nodes.push(0); // groups
        }
        V::Dict(vec![
            ("names".into(), V::StrArray(names)),
            ("variants".into(), V::Array(variants)),
            ("node_count".into(), V::Int(self.nodes.len() as i32)),
            ("nodes".into(), V::IntArray(nodes)),
            ("conn_count".into(), V::Int(0)),
            ("conns".into(), V::IntArray(Vec::new())),
            ("node_paths".into(), V::Array(Vec::new())),
            ("editable_instances".into(), V::Array(Vec::new())),
            ("version".into(), V::Int(2)),
        ])
    }

    /// The bytes of the `.scn` file.
    pub fn write(&self) -> Vec<u8> {
        // the pictures are not copied: they can weigh tens of megabytes
        let main = ("PackedScene", vec![("_bundled", self.bundled())]);
        let all: Vec<&(&'static str, Vec<(&'static str, V)>)> = self.internal.iter().chain(std::iter::once(&main)).collect();
        let mut strings: Vec<&str> = Vec::new();
        for (_, props) in all.iter().map(|r| (&r.0, &r.1)) {
            for (k, _) in props {
                if !strings.contains(k) {
                    strings.push(k);
                }
            }
        }
        let mut o: Vec<u8> = b"RSRC".to_vec();
        for v in [0u32, 0, 3, 1, 3] {
            put_u32(&mut o, v);
        }
        put_str(&mut o, "PackedScene");
        o.extend_from_slice(&0u64.to_le_bytes());
        for _ in 0..14 {
            put_u32(&mut o, 0);
        }
        put_u32(&mut o, strings.len() as u32);
        for s in &strings {
            put_str(&mut o, s);
        }
        put_u32(&mut o, self.external.len() as u32);
        for (kind, path) in &self.external {
            put_str(&mut o, kind);
            put_str(&mut o, path);
        }
        put_u32(&mut o, all.len() as u32);
        let mut slots = Vec::new();
        for i in 0..all.len() {
            put_str(&mut o, &format!("local://{}", i + 1));
            slots.push(o.len());
            o.extend_from_slice(&0u64.to_le_bytes());
        }
        for (i, resource) in all.iter().enumerate() {
            let (kind, props) = (&resource.0, &resource.1);
            let at = o.len() as u64;
            o[slots[i]..slots[i] + 8].copy_from_slice(&at.to_le_bytes());
            put_str(&mut o, kind);
            put_u32(&mut o, props.len() as u32);
            for (k, v) in props {
                put_u32(&mut o, strings.iter().position(|s| s == k).unwrap_or(0) as u32);
                put_var(&mut o, v);
            }
        }
        o.extend_from_slice(b"RSRC");
        o
    }
}
