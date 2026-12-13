//! The glTF document as it is written: the JSON arrays, the one binary
//! buffer their views address, and the GLB container round both.
use serde_json::{json, Map, Value};
use telperion_core::{Error, Result};

pub(crate) const FLOAT: u32 = 5126;
pub(crate) const UNSIGNED_BYTE: u32 = 5121;
pub(crate) const UNSIGNED_SHORT: u32 = 5123;
pub(crate) const UNSIGNED_INT: u32 = 5125;
pub(crate) const ARRAY_BUFFER: u32 = 34962;
pub(crate) const ELEMENT_ARRAY_BUFFER: u32 = 34963;
pub(crate) const INSTANCING: &str = "EXT_mesh_gpu_instancing";

/// What an accessor reads from its view.
pub(crate) struct Layout {
    pub(crate) component: u32,
    pub(crate) kind: &'static str,
    pub(crate) normalized: bool,
}
pub(crate) const VEC3: Layout = Layout {
    component: FLOAT,
    kind: "VEC3",
    normalized: false,
};
pub(crate) const VEC4: Layout = Layout {
    component: FLOAT,
    kind: "VEC4",
    normalized: false,
};
pub(crate) const MAT4: Layout = Layout {
    component: FLOAT,
    kind: "MAT4",
    normalized: false,
};

#[derive(Default)]
pub(crate) struct Doc {
    pub(crate) bin: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
    pub(crate) meshes: Vec<Value>,
    pub(crate) nodes: Vec<Value>,
    pub(crate) materials: Vec<Value>,
    pub(crate) skins: Vec<Value>,
    pub(crate) instanced: bool,
}

impl Doc {
    /// A view over `bytes`, laid at the next four-byte boundary.
    fn view(&mut self, bytes: &[u8], target: Option<u32>) -> usize {
        self.bin.resize(self.bin.len().next_multiple_of(4), 0);
        let mut view =
            json!({ "buffer": 0, "byteOffset": self.bin.len(), "byteLength": bytes.len() });
        if let Some(target) = target {
            view["target"] = json!(target);
        }
        self.bin.extend_from_slice(bytes);
        self.views.push(view);
        self.views.len() - 1
    }

    /// An accessor of `count` elements over a view of its own.
    pub(crate) fn accessor(
        &mut self,
        bytes: &[u8],
        count: usize,
        layout: Layout,
        target: Option<u32>,
    ) -> usize {
        let view = self.view(bytes, target);
        let mut accessor = json!({
            "bufferView": view,
            "componentType": layout.component,
            "count": count,
            "type": layout.kind,
        });
        if layout.normalized {
            accessor["normalized"] = json!(true);
        }
        self.accessors.push(accessor);
        self.accessors.len() - 1
    }

    /// Three floats an element, with the box glTF requires of a position.
    pub(crate) fn positions(&mut self, xyz: &[f32]) -> usize {
        let (mut min, mut max) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in xyz.chunks_exact(3) {
            for k in 0..3 {
                min[k] = min[k].min(p[k]);
                max[k] = max[k].max(p[k]);
            }
        }
        let at = self.floats(xyz, VEC3, Some(ARRAY_BUFFER));
        self.accessors[at]["min"] = json!(min);
        self.accessors[at]["max"] = json!(max);
        at
    }

    pub(crate) fn floats(&mut self, data: &[f32], layout: Layout, target: Option<u32>) -> usize {
        let width = match layout.kind {
            "VEC3" => 3,
            "VEC4" => 4,
            "MAT4" => 16,
            _ => 1,
        };
        let bytes: Vec<u8> = data.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.accessor(&bytes, data.len() / width, layout, target)
    }

    pub(crate) fn node(&mut self, node: Value) -> usize {
        self.nodes.push(node);
        self.nodes.len() - 1
    }

    /// Hangs `child` under `parent`.
    pub(crate) fn adopt(&mut self, parent: usize, child: usize) {
        let node = &mut self.nodes[parent];
        match node.get_mut("children").and_then(Value::as_array_mut) {
            Some(children) => children.push(json!(child)),
            None => node["children"] = json!([child]),
        }
    }

    /// The GLB: a 12-byte header, the JSON chunk padded with spaces and the
    /// binary chunk padded with zeros, each to four bytes.
    pub(crate) fn finish(mut self, roots: &[usize]) -> Result<Vec<u8>> {
        self.bin.resize(self.bin.len().next_multiple_of(4), 0);
        let mut root = Map::new();
        root.insert(
            "asset".into(),
            json!({ "version": "2.0", "generator": "telperion-export" }),
        );
        if self.instanced {
            root.insert("extensionsUsed".into(), json!([INSTANCING]));
        }
        root.insert("scene".into(), json!(0));
        root.insert("scenes".into(), json!([{ "nodes": roots }]));
        let arrays = [
            ("nodes", self.nodes),
            ("meshes", self.meshes),
            ("materials", self.materials),
            ("skins", self.skins),
            ("accessors", self.accessors),
            ("bufferViews", self.views),
        ];
        for (name, values) in arrays {
            if !values.is_empty() {
                root.insert(name.into(), Value::Array(values));
            }
        }
        root.insert("buffers".into(), json!([{ "byteLength": self.bin.len() }]));
        let mut text = Value::Object(root).to_string().into_bytes();
        text.resize(text.len().next_multiple_of(4), b' ');
        let total = 12 + 8 + text.len() + 8 + self.bin.len();
        let too_big = || Error::ResourceLimit("glb past the format's 4 GiB");
        let word = |n: usize| {
            u32::try_from(n)
                .map(u32::to_le_bytes)
                .map_err(|_| too_big())
        };
        let mut out = Vec::new();
        out.try_reserve_exact(total).map_err(|_| Error::Memory {
            store: "glb",
            needed: total as u64,
        })?;
        out.extend_from_slice(b"glTF");
        out.extend_from_slice(&2u32.to_le_bytes());
        out.extend_from_slice(&word(total)?);
        out.extend_from_slice(&word(text.len())?);
        out.extend_from_slice(b"JSON");
        out.extend_from_slice(&text);
        out.extend_from_slice(&word(self.bin.len())?);
        out.extend_from_slice(b"BIN\0");
        out.extend_from_slice(&self.bin);
        Ok(out)
    }
}
