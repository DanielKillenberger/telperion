//! The wire form of a near tree's detail (`HeroDetail`): what a worker sends
//! in place of its full mesh. A head carries what the page keeps on its own
//! side (counts, clusters' spans, the elements, the limbs at rest);
//! the arrays follow as the bytes the card reads, so the page hands them over
//! piece by piece and never decodes them.
use std::ops::Range;

use telperion_core::{
    foliage::{Element, Reference},
    mesh::TreeMesh,
    wind::WindSolver,
};

use super::{
    packed::{invalid, read_array, read_clusters, write_array, write_clusters, WireElement},
    read_element, write_element, Reader, Writer,
};
use crate::{
    device::{RenderError, Result},
    forest::{
        arena::{ClusterSpan, CLUSTER_NODE_BYTES},
        curve_arena::{PAGE_SEGMENT_CEILING, POINT_BYTES, SEGMENT_BYTES},
        hero_detail::{HeroDetail, OrganDetail, LEAF_BYTES},
    },
    select::CrownHead,
};

const MAGIC: &[u8; 4] = b"TND1";
const VERSION: u32 = 1;
const ARRAY_COUNT: usize = 10;
/// Magic, version and the head's length.
const PREFACE: usize = 12;
/// The arrays in the order they stand in: what each is called on the card,
/// the bytes of one item, and the most a page takes.
const ARRAYS: [(&str, u64, u64); ARRAY_COUNT] = [
    ("forest detail curve points", POINT_BYTES, u32::MAX as u64),
    (
        "forest detail curve segments",
        SEGMENT_BYTES,
        PAGE_SEGMENT_CEILING,
    ),
    ("detail foliage placements", LEAF_BYTES, u32::MAX as u64),
    ("detail foliage limbs", 4, u32::MAX as u64),
    ("detail foliage sky_vis", 1, u32::MAX as u64),
    (
        "detail foliage clusters",
        CLUSTER_NODE_BYTES,
        u32::MAX as u64,
    ),
    ("detail organ placements", LEAF_BYTES, u32::MAX as u64),
    ("detail organ states", 1, u32::MAX as u64),
    ("detail organ limbs", 4, u32::MAX as u64),
    ("detail organ masses", 4, u32::MAX as u64),
];

/// A packet's bytes where they lie: this module's memory, or on a page the
/// buffer the worker's message brought, which is never copied in whole.
#[derive(Clone)]
pub(crate) enum PacketBytes {
    Here(std::sync::Arc<[u8]>),
    #[cfg(target_arch = "wasm32")]
    Page(js_sys::Uint8Array),
}

impl PacketBytes {
    fn len(&self) -> usize {
        match self {
            Self::Here(bytes) => bytes.len(),
            #[cfg(target_arch = "wasm32")]
            Self::Page(bytes) => bytes.length() as usize,
        }
    }

    /// Hands `range` to `take`, by way of `scratch` where it lies outside.
    fn with<R>(
        &self,
        range: Range<usize>,
        scratch: &mut Vec<u8>,
        take: impl FnOnce(&[u8]) -> R,
    ) -> R {
        #[cfg(not(target_arch = "wasm32"))]
        let _ = scratch;
        match self {
            Self::Here(bytes) => take(&bytes[range]),
            #[cfg(target_arch = "wasm32")]
            Self::Page(bytes) => {
                scratch.resize(range.len(), 0);
                bytes
                    .subarray(range.start as u32, range.end as u32)
                    .copy_to(scratch);
                take(scratch)
            }
        }
    }

    /// Whether both name the same message.
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Here(a), Self::Here(b)) => std::sync::Arc::ptr_eq(a, b),
            #[cfg(target_arch = "wasm32")]
            (Self::Page(a), Self::Page(b)) => js_sys::Object::is(a, b),
            #[cfg(target_arch = "wasm32")]
            _ => false,
        }
    }
}

/// The leaves of a detail, without the leaves themselves.
#[derive(Clone, Copy)]
pub(crate) struct DetailLeaves {
    pub reference: Reference,
    pub max_leaf_scale: f32,
    pub base_clusters: ClusterSpan,
    pub extra_clusters: ClusterSpan,
}

/// The flowers or fruit a detail bears, without their arrays.
pub(crate) struct DetailOrgan {
    pub element: Element,
    pub head: CrownHead,
}

/// A detail as the page holds it: its head read, its arrays still bytes.
pub(crate) struct DetailPacket {
    bytes: PacketBytes,
    counts: [usize; ARRAYS.len()],
    /// Where the first array starts.
    start: usize,
    /// The leading leaves the tree also draws as `Mid`.
    pub base_count: u32,
    pub leaves: DetailLeaves,
    pub element: WireElement<Vec<u8>>,
    pub wind: WindSolver,
    pub organ: Option<DetailOrgan>,
}

/// The detail of `mesh` as a packet, for a tree whose first `base_count`
/// leaves are also drawn as `Mid`.
pub(crate) fn encode_detail(mesh: &TreeMesh, base_count: usize) -> Result<Vec<u8>> {
    let detail = HeroDetail::of(mesh, base_count);
    let bearing = mesh.organ.as_ref().zip(detail.organ.as_ref());
    let mut head = Writer::new(4096);
    let arrays: [&[u8]; ARRAY_COUNT] = [
        bytemuck::cast_slice(&detail.points),
        bytemuck::cast_slice(&detail.segments),
        bytemuck::cast_slice(&detail.placements),
        bytemuck::cast_slice(&detail.leaf_limbs),
        &detail.sky_vis,
        bytemuck::cast_slice(&detail.clusters),
        bearing.map_or(&[], |(mesh, _)| {
            bytemuck::cast_slice(&mesh.instances.leaves)
        }),
        bearing.map_or(&[], |(_, organ)| &organ.states),
        bearing.map_or(&[], |(_, organ)| bytemuck::cast_slice(&organ.limbs)),
        bearing.map_or(&[], |(_, organ)| bytemuck::cast_slice(&organ.masses)),
    ];
    for (array, (_, width, _)) in arrays.iter().zip(ARRAYS) {
        head.len(array.len() / width as usize)?;
    }
    head.u32(detail.base_count);
    head.vec3(detail.reference.min);
    head.vec3(detail.reference.extent);
    head.f32(detail.max_leaf_scale);
    write_clusters(&mut head, &detail.base_clusters);
    write_clusters(&mut head, &detail.extra_clusters);
    WireElement::write(&mut head, &mesh.foliage.element)?;
    write_array(&mut head, &detail.wind.rig())?;
    if let Some((organ, OrganDetail { head: crown, .. })) = bearing {
        write_element(&mut head, &organ.element)?;
        head.vec3(crown.reference.min);
        head.vec3(crown.reference.extent);
        head.f32(crown.overlap);
        head.f32(crown.max_leaf_scale);
        head.u8(u8::from(crown.developing));
        head.u8(u8::from(crown.fruiting));
    }
    // The card takes writes of whole words, from whole words.
    head.out.resize(head.out.len().div_ceil(4) * 4, 0);

    let size = arrays.iter().map(|a| a.len()).sum::<usize>();
    let mut w = Writer::new(PREFACE + head.out.len() + size);
    w.out.extend_from_slice(MAGIC);
    w.u32(VERSION);
    w.len(head.out.len())?;
    w.out.extend_from_slice(&head.out);
    for array in arrays {
        w.out.extend_from_slice(array);
    }
    Ok(w.out)
}

impl DetailPacket {
    /// Reads the head of a packet `encode_detail` wrote. The arrays must fill
    /// the rest exactly; what they hold is the worker's, taken as it is.
    pub(crate) fn read(bytes: PacketBytes) -> Result<Self> {
        if bytes.len() < PREFACE {
            return Err(invalid("truncated tree detail"));
        }
        let mut scratch = Vec::new();
        let length = bytes.with(0..PREFACE, &mut scratch, |b| {
            let mut r = Reader::new(b);
            if r.take(4)? != MAGIC || r.u32()? != VERSION {
                return Err(invalid("tree detail header mismatch"));
            }
            r.u32()
        })?;
        let start = PREFACE + length as usize;
        if start > bytes.len() {
            return Err(invalid("truncated tree detail"));
        }
        let mut packet = bytes.with(PREFACE..start, &mut scratch, |head| {
            Self::head(&mut Reader::new(head))
        })?;
        (packet.start, packet.bytes) = (start, bytes);
        if start + packet.size() != packet.bytes.len() {
            return Err(invalid("tree detail arrays do not fill their packet"));
        }
        Ok(packet)
    }

    fn head(r: &mut Reader<'_>) -> Result<Self> {
        let mut counts = [0; ARRAYS.len()];
        for count in &mut counts {
            *count = r.u32()? as usize;
        }
        let [points, segments, leaves, limbs, sky, _, organs, states, organ_limbs, _] = counts;
        let base_count = r.u32()?;
        if limbs != leaves
            || sky != leaves.div_ceil(4) * 4
            || base_count as usize > leaves
            || (points == 0) != (segments == 0)
            || (organ_limbs != 0 && organ_limbs != organs)
            || states % 4 != 0
        {
            return Err(invalid("tree detail counts disagree"));
        }
        let reference = Reference {
            min: r.vec3()?,
            extent: r.vec3()?,
        };
        let leaves = DetailLeaves {
            reference,
            max_leaf_scale: r.f32()?,
            base_clusters: read_clusters(r)?,
            extra_clusters: read_clusters(r)?,
        };
        let element = WireElement::read(r)?.owned();
        let wind = WindSolver::from_rig(&read_array::<u8>(r)?)?;
        let organ = (organs > 0).then(|| -> Result<_> {
            Ok(DetailOrgan {
                element: read_element(r)?,
                head: CrownHead {
                    reference: Reference {
                        min: r.vec3()?,
                        extent: r.vec3()?,
                    },
                    count: organs as u32,
                    overlap: r.f32()?,
                    max_leaf_scale: r.f32()?,
                    developing: r.u8()? != 0,
                    fruiting: r.u8()? != 0,
                },
            })
        });
        let organ = organ.transpose()?;
        Ok(Self {
            bytes: PacketBytes::Here(std::sync::Arc::from([])),
            counts,
            start: 0,
            base_count,
            leaves,
            element,
            wind,
            organ,
        })
    }

    pub(crate) fn segment_count(&self) -> u32 {
        self.counts[1] as u32
    }

    pub(crate) fn leaf_count(&self) -> u32 {
        self.counts[2] as u32
    }

    /// How many items each array holds, in order.
    pub(crate) fn counts(&self) -> [usize; ARRAYS.len()] {
        self.counts
    }

    /// The bytes of all arrays.
    pub(crate) fn size(&self) -> usize {
        self.arrays().last().map_or(0, |range| range.end)
    }

    /// Where each array lies, in order, counted from the first one's start.
    pub(crate) fn arrays(&self) -> impl Iterator<Item = Range<usize>> + '_ {
        let mut at = 0;
        self.counts.iter().zip(ARRAYS).map(move |(&count, array)| {
            let from = at;
            at += count * array.1 as usize;
            from..at
        })
    }

    /// Hands `range` of the arrays to `take` (`PacketBytes::with`).
    pub(crate) fn with<R>(
        &self,
        range: Range<usize>,
        scratch: &mut Vec<u8>,
        take: impl FnOnce(&[u8]) -> R,
    ) -> R {
        let range = self.start + range.start..self.start + range.end;
        self.bytes.with(range, scratch, take)
    }

    /// Whether it was read from this very message.
    pub(crate) fn is(&self, bytes: &PacketBytes) -> bool {
        self.bytes.same(bytes)
    }

    /// Refuses, by name, an array no buffer of `hard_limit` bytes holds.
    pub(crate) fn validate(&self, hard_limit: u64) -> Result<()> {
        for (&count, (buffer, width, most)) in self.counts.iter().zip(ARRAYS) {
            let bytes = (count as u64).saturating_mul(width);
            if count as u64 > most || bytes > hard_limit {
                return Err(RenderError::Oversize {
                    buffer,
                    bytes,
                    limit: hard_limit.min(most.saturating_mul(width)),
                });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
