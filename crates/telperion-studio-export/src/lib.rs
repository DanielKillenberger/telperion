//! Studio-only browser Wasm bindings for collision capsule inspection and GLB
//! export. Stays outside the published npm package (`crates/telperion-wasm`)
//! and outside the ordinary renderer (`crates/telperion-render`).
use serde_json::{json, Value};
use telperion_core::{
    colliders::{self, Capsule, Fit},
    mesh, params, Error, Result,
};
use telperion_export::{ExportOptions, ExportSummary, FoliageDetail, Prepared, WoodDetail};

/// Parses and validates Studio export options JSON in Rust so no unvalidated
/// option combination reaches the exporter.
pub fn parse_options(text: &str) -> Result<ExportOptions> {
    let v: Value =
        serde_json::from_str(text).map_err(|_| Error::InvalidInput("export options json"))?;
    let obj = v
        .as_object()
        .ok_or(Error::InvalidInput("export options must be an object"))?;
    let flag = |key: &'static str, default: bool| -> Result<bool> {
        match obj.get(key) {
            None => Ok(default),
            Some(Value::Bool(b)) => Ok(*b),
            Some(other) => Err(Error::InvalidValue {
                field: key,
                value: other.to_string(),
            }),
        }
    };
    let wood_detail = match obj.get("woodDetail") {
        None => WoodDetail::Full,
        Some(Value::String(s)) => match s.as_str() {
            "full" => WoodDetail::Full,
            "balanced" => WoodDetail::Balanced,
            "light" => WoodDetail::Light,
            other => {
                return Err(Error::InvalidValue {
                    field: "woodDetail",
                    value: other.to_string(),
                })
            }
        },
        Some(other) => {
            return Err(Error::InvalidValue {
                field: "woodDetail",
                value: other.to_string(),
            })
        }
    };
    let foliage_detail = match obj.get("foliageDetail") {
        None => FoliageDetail::Full,
        Some(Value::String(s)) => match s.as_str() {
            "full" => FoliageDetail::Full,
            "balanced" => FoliageDetail::Balanced,
            "light" => FoliageDetail::Light,
            other => {
                return Err(Error::InvalidValue {
                    field: "foliageDetail",
                    value: other.to_string(),
                })
            }
        },
        Some(other) => {
            return Err(Error::InvalidValue {
                field: "foliageDetail",
                value: other.to_string(),
            })
        }
    };
    Ok(ExportOptions {
        skin: flag("skin", false)?,
        foliage: flag("foliage", true)?,
        colliders: flag("colliders", true)?,
        wood_detail,
        foliage_detail,
        scaffold: Fit::default(),
    })
}

/// Packed capsule geometry (7 floats per capsule: ax, ay, az, bx, by, bz, radius)
/// and exact integer metadata arrays for zero-loss transfer to JS and WebGPU.
pub struct PackedCapsules {
    pub geometry: Vec<f32>,
    pub runs: Vec<u32>,
    pub orders: Vec<u32>,
    pub parents: Vec<u32>,
    pub max_fit_error: Option<f64>,
}

pub fn pack_capsules(capsules: &[Capsule], max_fit_error: Option<f64>) -> Result<PackedCapsules> {
    let n = capsules.len();
    let geom_len = n
        .checked_mul(7)
        .ok_or(Error::ResourceLimit("collider buffer overflow"))?;
    let mut geometry = Vec::new();
    geometry
        .try_reserve_exact(geom_len)
        .map_err(|_| Error::Memory {
            store: "collider geometry",
            needed: (geom_len as u64).saturating_mul(4),
        })?;
    let mut runs = Vec::new();
    runs.try_reserve_exact(n).map_err(|_| Error::Memory {
        store: "collider runs",
        needed: (n as u64).saturating_mul(4),
    })?;
    let mut orders = Vec::new();
    orders.try_reserve_exact(n).map_err(|_| Error::Memory {
        store: "collider orders",
        needed: (n as u64).saturating_mul(4),
    })?;
    let mut parents = Vec::new();
    parents.try_reserve_exact(n).map_err(|_| Error::Memory {
        store: "collider parents",
        needed: (n as u64).saturating_mul(4),
    })?;
    for c in capsules {
        geometry.extend_from_slice(&[
            c.a.x as f32,
            c.a.y as f32,
            c.a.z as f32,
            c.b.x as f32,
            c.b.y as f32,
            c.b.z as f32,
            c.radius as f32,
        ]);
        runs.push(c.run);
        orders.push(c.order);
        parents.push(c.parent);
    }
    Ok(PackedCapsules {
        geometry,
        runs,
        orders,
        parents,
        max_fit_error,
    })
}

fn parse_family(family_json: &str) -> Result<telperion_core::Family> {
    let value: Value =
        serde_json::from_str(family_json).map_err(|_| Error::InvalidInput("family json"))?;
    params::parse(&value)
}

/// Builds the full-detail curve via `mesh::drawn` and fits collision capsules
/// with measured maximum radial excess.
pub fn inspect_family_colliders(family_json: &str) -> Result<PackedCapsules> {
    let family = parse_family(family_json)?;
    let drawn = mesh::drawn(&family)?;
    let fit = colliders::fit_diagnosed(&drawn.curve, Fit::default())?;
    pack_capsules(&fit.capsules, fit.max_fit_error)
}

/// Serializes an `ExportSummary` to JSON for the Studio worker protocol.
pub fn summary_to_json(summary: ExportSummary) -> String {
    json!({
        "woodTriangles": summary.wood_triangles,
        "foliageTriangles": summary.foliage_triangles,
        "foliageElementTriangles": summary.foliage_element_triangles,
        "foliageInstances": summary.foliage_instances,
        "capsuleCount": summary.capsule_count,
        "maxFitErrorM": summary.max_fit_error,
        "jointCount": summary.joint_count,
        "estimatedBytes": summary.estimated_bytes,
        "estimatedPeakBytes": summary.estimated_peak_bytes,
    })
    .to_string()
}

/// Prepares a tree export from family wire JSON and options JSON.
pub fn prepare_from_json(family_json: &str, options_json: &str) -> Result<Prepared> {
    let family = parse_family(family_json)?;
    let options = parse_options(options_json)?;
    Prepared::prepare(&family, options)
}

#[cfg(target_arch = "wasm32")]
mod wasm {
    use super::*;
    use wasm_bindgen::prelude::*;

    fn js_err(error: Error) -> JsError {
        JsError::new(&error.to_string())
    }

    #[wasm_bindgen]
    pub struct ColliderInspection {
        packed: PackedCapsules,
    }

    #[wasm_bindgen]
    impl ColliderInspection {
        pub fn count(&self) -> u32 {
            self.packed.runs.len() as u32
        }

        #[wasm_bindgen(js_name = maxFitErrorM)]
        pub fn max_fit_error_m(&self) -> Option<f64> {
            self.packed.max_fit_error
        }

        #[wasm_bindgen(js_name = takeGeometry)]
        pub fn take_geometry(&mut self) -> Vec<f32> {
            std::mem::take(&mut self.packed.geometry)
        }

        #[wasm_bindgen(js_name = takeRuns)]
        pub fn take_runs(&mut self) -> Vec<u32> {
            std::mem::take(&mut self.packed.runs)
        }

        #[wasm_bindgen(js_name = takeOrders)]
        pub fn take_orders(&mut self) -> Vec<u32> {
            std::mem::take(&mut self.packed.orders)
        }

        #[wasm_bindgen(js_name = takeParents)]
        pub fn take_parents(&mut self) -> Vec<u32> {
            std::mem::take(&mut self.packed.parents)
        }
    }

    #[wasm_bindgen(js_name = inspectColliders)]
    pub fn inspect_colliders(
        family_json: &str,
    ) -> std::result::Result<ColliderInspection, JsError> {
        let packed = inspect_family_colliders(family_json).map_err(js_err)?;
        Ok(ColliderInspection { packed })
    }

    #[wasm_bindgen]
    pub struct PreparedExport {
        inner: Prepared,
        has_colliders: bool,
    }

    #[wasm_bindgen]
    impl PreparedExport {
        pub fn prepare(
            family_json: &str,
            options_json: &str,
        ) -> std::result::Result<PreparedExport, JsError> {
            let options = parse_options(options_json).map_err(js_err)?;
            let family = parse_family(family_json).map_err(js_err)?;
            let inner = Prepared::prepare(&family, options).map_err(js_err)?;
            Ok(PreparedExport {
                inner,
                has_colliders: options.colliders,
            })
        }

        #[wasm_bindgen(js_name = summaryJson)]
        pub fn summary_json(&self) -> String {
            summary_to_json(self.inner.summary())
        }

        #[wasm_bindgen(js_name = hasColliders)]
        pub fn has_colliders(&self) -> bool {
            self.has_colliders
        }

        #[wasm_bindgen(js_name = takeInspection)]
        pub fn take_inspection(&self) -> std::result::Result<ColliderInspection, JsError> {
            let packed =
                pack_capsules(self.inner.capsules(), self.inner.max_fit_error()).map_err(js_err)?;
            Ok(ColliderInspection { packed })
        }

        #[wasm_bindgen(js_name = encodeGlb)]
        pub fn encode_glb(&self) -> std::result::Result<Vec<u8>, JsError> {
            self.inner.to_glb().map_err(js_err)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::presets::Preset;

    #[test]
    fn parse_options_defaults_and_rejects_invalid_values() {
        let def = parse_options("{}").unwrap();
        assert!(!def.skin, "studio default is static wood");
        assert!(def.foliage);
        assert!(def.colliders);
        assert_eq!(def.wood_detail, WoodDetail::Full);
        assert_eq!(def.foliage_detail, FoliageDetail::Full);

        let custom = parse_options(
            r#"{"skin":true,"foliage":false,"colliders":false,"woodDetail":"light","foliageDetail":"balanced"}"#,
        )
        .unwrap();
        assert!(custom.skin);
        assert!(!custom.foliage);
        assert!(!custom.colliders);
        assert_eq!(custom.wood_detail, WoodDetail::Light);
        assert_eq!(custom.foliage_detail, FoliageDetail::Balanced);

        assert!(matches!(
            parse_options(r#"{"woodDetail":"ultra"}"#).unwrap_err(),
            Error::InvalidValue {
                field: "woodDetail",
                ..
            }
        ));
        assert!(matches!(
            parse_options(r#"{"foliageDetail":"tiny"}"#).unwrap_err(),
            Error::InvalidValue {
                field: "foliageDetail",
                ..
            }
        ));
        assert!(matches!(
            parse_options(r#"{"skin":"yes"}"#).unwrap_err(),
            Error::InvalidValue { field: "skin", .. }
        ));
    }

    #[test]
    fn inspect_and_prepare_roundtrip_wire_json() {
        let mut family = Preset::OregonWhiteOak.parameters();
        family.age = 12.0;
        let wire = params::metadata(&family).to_string();

        let inspected = inspect_family_colliders(&wire).unwrap();
        assert!(!inspected.runs.is_empty());
        assert_eq!(inspected.geometry.len(), inspected.runs.len() * 7);
        assert_eq!(inspected.orders.len(), inspected.runs.len());
        assert_eq!(inspected.parents.len(), inspected.runs.len());
        assert!(inspected.max_fit_error.is_some());

        let prepared = prepare_from_json(&wire, "{}").unwrap();
        let summary = prepared.summary();
        assert_eq!(summary.capsule_count, inspected.runs.len());
        assert_eq!(summary.max_fit_error, inspected.max_fit_error);
        let bytes = prepared.to_glb().unwrap();
        assert_eq!(&bytes[..4], b"glTF");
    }
}
