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
pub(crate) const VEC2: Layout = Layout {
    component: FLOAT,
    kind: "VEC2",
    normalized: false,
};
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

/// Rounds `n` up to a 4-byte boundary without overflow.
pub(crate) fn align4(n: u64) -> Result<u64> {
    let rem = n % 4;
    if rem == 0 {
        Ok(n)
    } else {
        n.checked_add(4 - rem)
            .ok_or(Error::ResourceLimit("glb past the format's 4 GiB"))
    }
}

/// Checked GLB container byte length for the 4-byte aligned JSON and BIN chunks.
/// Refuses any chunk or total length exceeding glTF's 32-bit length fields.
pub fn check_glb_lengths(json_len: u64, bin_len: u64) -> Result<u32> {
    let too_big = || Error::ResourceLimit("glb past the format's 4 GiB");
    let json = align4(json_len)?;
    let bin = align4(bin_len)?;
    u32::try_from(json).map_err(|_| too_big())?;
    u32::try_from(bin).map_err(|_| too_big())?;
    let total = 12u64
        .checked_add(8)
        .and_then(|v| v.checked_add(json))
        .and_then(|v| v.checked_add(8))
        .and_then(|v| v.checked_add(bin))
        .ok_or_else(too_big)?;
    u32::try_from(total).map_err(|_| too_big())
}

/// Checked byte size for `count` items of `stride` bytes.
pub(crate) fn checked_bytes(count: usize, stride: usize) -> Result<usize> {
    count
        .checked_mul(stride)
        .ok_or(Error::ResourceLimit("glb past the format's 4 GiB"))
}

/// Fallibly reserves space for `additional` elements of `T` in `v`, reporting
/// the affected store and total required bytes when allocation fails.
pub(crate) fn reserve_additional<T>(
    v: &mut Vec<T>,
    additional: usize,
    store: &'static str,
) -> Result<()> {
    let total_elems = (v.len() as u64).saturating_add(additional as u64);
    let needed = total_elems.saturating_mul(std::mem::size_of::<T>() as u64);
    v.try_reserve(additional)
        .map_err(|_| Error::Memory { store, needed })
}

/// Fallibly allocates an exact-capacity byte vector, reporting `store` and `bytes`.
pub fn try_reserve_bytes(bytes: u64, store: &'static str) -> Result<Vec<u8>> {
    let cap = usize::try_from(bytes).map_err(|_| Error::Memory {
        store,
        needed: bytes,
    })?;
    if cap > isize::MAX as usize {
        return Err(Error::Memory {
            store,
            needed: bytes,
        });
    }
    let mut out = Vec::new();
    out.try_reserve_exact(cap).map_err(|_| Error::Memory {
        store,
        needed: bytes,
    })?;
    Ok(out)
}

/// Fallible `std::io::Write` sink backed by a `Vec<u8>` with an optional byte
/// ceiling (used by tests to exercise allocation refusal without allocating
/// gigabytes) so JSON serialization never aborts on OOM.
struct FallibleJsonWriter {
    buf: Vec<u8>,
    failed_needed: Option<u64>,
    limit: Option<u64>,
}

impl FallibleJsonWriter {
    fn new(hint: u64, limit: Option<u64>) -> Result<Self> {
        if let Some(max) = limit {
            if hint > max {
                return Err(Error::Memory {
                    store: "glb json",
                    needed: hint,
                });
            }
        }
        let buf = if hint > 0 {
            try_reserve_bytes(hint, "glb json")?
        } else {
            Vec::new()
        };
        Ok(Self {
            buf,
            failed_needed: None,
            limit,
        })
    }
}

impl std::io::Write for FallibleJsonWriter {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        let next = (self.buf.len() as u64).saturating_add(data.len() as u64);
        if let Some(max) = self.limit {
            if next > max {
                self.failed_needed = Some(next);
                return Err(std::io::Error::new(
                    std::io::ErrorKind::OutOfMemory,
                    "glb json limit",
                ));
            }
        }
        if reserve_additional(&mut self.buf, data.len(), "glb json").is_err() {
            self.failed_needed = Some(next);
            return Err(std::io::Error::new(
                std::io::ErrorKind::OutOfMemory,
                "glb json reserve",
            ));
        }
        self.buf.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Serializes a glTF JSON value into a 4-byte-padded byte vector using fallible
/// reservations; optional `byte_limit` allows testing allocation refusal cleanly.
pub fn write_json_fallible(value: &Value, hint: u64, byte_limit: Option<u64>) -> Result<Vec<u8>> {
    let mut writer = FallibleJsonWriter::new(hint, byte_limit)?;
    if let Err(err) = serde_json::to_writer(&mut writer, value) {
        if let Some(needed) = writer.failed_needed {
            return Err(Error::Memory {
                store: "glb json",
                needed,
            });
        }
        return Err(Error::InvalidInput(if err.is_io() {
            "glb json write"
        } else {
            "glb json encode"
        }));
    }
    let aligned = align4(writer.buf.len() as u64)?;
    let pad = (aligned - writer.buf.len() as u64) as usize;
    if let Some(max) = byte_limit {
        if aligned > max {
            return Err(Error::Memory {
                store: "glb json",
                needed: aligned,
            });
        }
    }
    reserve_additional(&mut writer.buf, pad, "glb json")?;
    writer.buf.resize(aligned as usize, b' ');
    Ok(writer.buf)
}

#[derive(Default)]
pub(crate) struct Doc {
    pub(crate) bin: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
    pub(crate) meshes: Vec<Value>,
    pub(crate) nodes: Vec<Value>,
    pub(crate) materials: Vec<Value>,
    pub(crate) skins: Vec<Value>,
    images: Vec<Value>,
    pub(crate) instanced: bool,
}

impl Doc {
    /// Pre-reserves the binary buffer fallibly so large writes avoid doubling copies.
    pub(crate) fn reserve_bin(&mut self, bytes: u64) -> Result<()> {
        let too_big = || Error::ResourceLimit("glb past the format's 4 GiB");
        u32::try_from(bytes).map_err(|_| too_big())?;
        let cap = usize::try_from(bytes).map_err(|_| Error::Memory {
            store: "glb binary",
            needed: bytes,
        })?;
        let add = cap.saturating_sub(self.bin.len());
        self.bin.try_reserve(add).map_err(|_| Error::Memory {
            store: "glb binary",
            needed: bytes,
        })
    }

    /// Reserves a 4-byte-aligned slice of `byte_len` bytes directly in `self.bin`,
    /// invokes `write` to populate it, and records the corresponding `bufferView`.
    fn view_with(
        &mut self,
        byte_len: usize,
        target: Option<u32>,
        store: &'static str,
        write: impl FnOnce(&mut Vec<u8>),
    ) -> Result<usize> {
        let too_big = || Error::ResourceLimit("glb past the format's 4 GiB");
        let aligned = align4(self.bin.len() as u64)?;
        let pad = (aligned - self.bin.len() as u64) as usize;
        let end = aligned.checked_add(byte_len as u64).ok_or_else(too_big)?;
        u32::try_from(end).map_err(|_| too_big())?;
        let additional = pad.checked_add(byte_len).ok_or_else(too_big)?;
        reserve_additional(&mut self.bin, additional, store)?;
        self.bin.resize(aligned as usize, 0);
        let offset = self.bin.len();
        write(&mut self.bin);
        debug_assert_eq!(self.bin.len(), offset + byte_len);
        let mut view = json!({ "buffer": 0, "byteOffset": offset, "byteLength": byte_len });
        if let Some(target) = target {
            view["target"] = json!(target);
        }
        self.views.push(view);
        Ok(self.views.len() - 1)
    }

    /// An accessor of `count` elements populated directly into `self.bin`.
    pub(crate) fn accessor_with(
        &mut self,
        byte_len: usize,
        count: usize,
        layout: Layout,
        target: Option<u32>,
        store: &'static str,
        write: impl FnOnce(&mut Vec<u8>),
    ) -> Result<usize> {
        let view = self.view_with(byte_len, target, store, write)?;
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
        Ok(self.accessors.len() - 1)
    }

    /// Three floats an element, with the box glTF requires of a position.
    pub(crate) fn positions(&mut self, xyz: &[f32]) -> Result<usize> {
        let (mut min, mut max) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in xyz.chunks_exact(3) {
            for k in 0..3 {
                min[k] = min[k].min(p[k]);
                max[k] = max[k].max(p[k]);
            }
        }
        let at = self.floats(xyz, VEC3, Some(ARRAY_BUFFER))?;
        self.accessors[at]["min"] = json!(min);
        self.accessors[at]["max"] = json!(max);
        Ok(at)
    }

    pub(crate) fn floats(
        &mut self,
        data: &[f32],
        layout: Layout,
        target: Option<u32>,
    ) -> Result<usize> {
        let width = match layout.kind {
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            "MAT4" => 16,
            _ => 1,
        };
        let byte_len = checked_bytes(data.len(), 4)?;
        self.accessor_with(
            byte_len,
            data.len() / width,
            layout,
            target,
            "glb binary",
            |bin| {
                for &v in data {
                    bin.extend_from_slice(&v.to_le_bytes());
                }
            },
        )
    }

    /// The file's one texture, a PNG clamped to its edges and smoothed
    /// between its levels.
    pub(crate) fn texture(&mut self, png: &[u8]) -> Result<()> {
        let view = self.view_with(png.len(), None, "glb texture", |bin| {
            bin.extend_from_slice(png);
        })?;
        self.images
            .push(json!({ "bufferView": view, "mimeType": "image/png" }));
        Ok(())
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
        let bin_aligned = align4(self.bin.len() as u64)?;
        let bin_pad = (bin_aligned - self.bin.len() as u64) as usize;
        reserve_additional(&mut self.bin, bin_pad, "glb binary")?;
        self.bin.resize(bin_aligned as usize, 0);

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
        if !self.images.is_empty() {
            let clamp = 33071;
            root.insert("textures".into(), json!([{ "source": 0, "sampler": 0 }]));
            root.insert(
                "samplers".into(),
                json!([{ "magFilter": 9729, "minFilter": 9987, "wrapS": clamp, "wrapT": clamp }]),
            );
        }
        let node_count = self.nodes.len() as u64;
        let arrays = [
            ("nodes", self.nodes),
            ("meshes", self.meshes),
            ("materials", self.materials),
            ("skins", self.skins),
            ("images", self.images),
            ("accessors", self.accessors),
            ("bufferViews", self.views),
        ];
        for (name, values) in arrays {
            if !values.is_empty() {
                root.insert(name.into(), Value::Array(values));
            }
        }
        root.insert("buffers".into(), json!([{ "byteLength": self.bin.len() }]));
        let json_hint = node_count.saturating_mul(256).saturating_add(1024);
        let text = write_json_fallible(&Value::Object(root), json_hint, None)?;

        let total = check_glb_lengths(text.len() as u64, self.bin.len() as u64)?;
        let mut out = try_reserve_bytes(u64::from(total), "glb")?;
        out.extend_from_slice(b"glTF");
        out.extend_from_slice(&2u32.to_le_bytes());
        out.extend_from_slice(&total.to_le_bytes());
        out.extend_from_slice(&(text.len() as u32).to_le_bytes());
        out.extend_from_slice(b"JSON");
        out.extend_from_slice(&text);
        out.extend_from_slice(&(self.bin.len() as u32).to_le_bytes());
        out.extend_from_slice(b"BIN\0");
        out.extend_from_slice(&self.bin);
        Ok(out)
    }
}
