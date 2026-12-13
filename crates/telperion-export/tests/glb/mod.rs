//! A GLB read back as a reader would: the container, the JSON and every
//! accessor's bytes, each checked against the view it reads.
// Each test binary reads the part of it it needs.
#![allow(dead_code)]
use serde_json::Value;

pub struct Glb {
    pub json: Value,
    pub bin: Vec<u8>,
}

fn word(bytes: &[u8], at: usize) -> usize {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize
}

/// The container: its header, a JSON chunk and a BIN chunk, every length
/// and alignment as the format states it.
pub fn parse(bytes: &[u8]) -> Glb {
    assert_eq!(&bytes[0..4], b"glTF", "magic");
    assert_eq!(word(bytes, 4), 2, "version");
    assert_eq!(word(bytes, 8), bytes.len(), "header length");
    let json_len = word(bytes, 12);
    assert_eq!(&bytes[16..20], b"JSON");
    assert_eq!(json_len % 4, 0, "JSON chunk aligned");
    let json: Value = serde_json::from_slice(&bytes[20..20 + json_len]).expect("JSON parses");
    let at = 20 + json_len;
    let bin_len = word(bytes, at);
    assert_eq!(&bytes[at + 4..at + 8], b"BIN\0");
    assert_eq!(bin_len % 4, 0, "BIN chunk aligned");
    assert_eq!(at + 8 + bin_len, bytes.len(), "chunks fill the file");
    let bin = bytes[at + 8..].to_vec();
    assert_eq!(json["asset"]["version"], "2.0");
    let buffer = json["buffers"][0]["byteLength"].as_u64().unwrap() as usize;
    assert!(buffer <= bin.len());
    Glb { json, bin }
}

pub fn width(kind: &str) -> usize {
    match kind {
        "SCALAR" => 1,
        "VEC2" => 2,
        "VEC3" => 3,
        "VEC4" => 4,
        "MAT4" => 16,
        other => panic!("accessor type {other}"),
    }
}

fn component(code: u64) -> usize {
    match code {
        5121 => 1,
        5123 => 2,
        5125 | 5126 => 4,
        other => panic!("component type {other}"),
    }
}

impl Glb {
    pub fn array(&self, name: &str) -> &[Value] {
        self.json[name].as_array().map_or(&[], Vec::as_slice)
    }

    /// An accessor's bytes, its view's bounds and alignment checked.
    pub fn bytes(&self, accessor: usize) -> (&Value, &[u8]) {
        let a = &self.array("accessors")[accessor];
        let view = &self.array("bufferViews")[a["bufferView"].as_u64().unwrap() as usize];
        let offset = view["byteOffset"].as_u64().unwrap_or(0) as usize;
        let length = view["byteLength"].as_u64().unwrap() as usize;
        assert_eq!(offset % 4, 0, "view {accessor} aligned");
        assert!(view.get("byteStride").is_none(), "views are packed");
        let size = component(a["componentType"].as_u64().unwrap());
        let count = a["count"].as_u64().unwrap() as usize;
        assert!(count > 0, "accessor {accessor} is empty");
        let need = count * width(a["type"].as_str().unwrap()) * size;
        assert!(need <= length, "accessor {accessor} reads past its view");
        assert!(offset + length <= self.bin.len(), "view past the buffer");
        (a, &self.bin[offset..offset + need])
    }

    pub fn count(&self, accessor: usize) -> usize {
        self.bytes(accessor).0["count"].as_u64().unwrap() as usize
    }

    pub fn floats(&self, accessor: usize) -> Vec<f32> {
        let (a, bytes) = self.bytes(accessor);
        assert_eq!(a["componentType"], 5126);
        bytes
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
            .collect()
    }

    /// Unsigned integers of any width, widened.
    pub fn uints(&self, accessor: usize) -> Vec<u32> {
        let (a, bytes) = self.bytes(accessor);
        match a["componentType"].as_u64().unwrap() {
            5121 => bytes.iter().map(|&b| u32::from(b)).collect(),
            5123 => bytes
                .chunks_exact(2)
                .map(|b| u32::from(u16::from_le_bytes([b[0], b[1]])))
                .collect(),
            5125 => bytes
                .chunks_exact(4)
                .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
                .collect(),
            other => panic!("not an integer accessor: {other}"),
        }
    }

    /// Every node's parent, each node held once, from the scene's roots.
    pub fn parents(&self) -> Vec<Option<usize>> {
        let nodes = self.array("nodes");
        let mut parent = vec![None; nodes.len()];
        for (i, n) in nodes.iter().enumerate() {
            for c in n["children"].as_array().into_iter().flatten() {
                let c = c.as_u64().unwrap() as usize;
                assert!(
                    c < nodes.len() && parent[c].is_none() && c != i,
                    "node {c} held once"
                );
                parent[c] = Some(i);
            }
        }
        let roots = self.json["scenes"][0]["nodes"].as_array().unwrap();
        for r in roots {
            assert!(
                parent[r.as_u64().unwrap() as usize].is_none(),
                "a root has no parent"
            );
        }
        let reached = |mut at: usize| {
            for _ in 0..=nodes.len() {
                match parent[at] {
                    Some(p) => at = p,
                    None => return roots.iter().any(|r| r.as_u64() == Some(at as u64)),
                }
            }
            false
        };
        assert!(
            (0..nodes.len()).all(reached),
            "every node hangs from a root, no loop"
        );
        parent
    }
}
