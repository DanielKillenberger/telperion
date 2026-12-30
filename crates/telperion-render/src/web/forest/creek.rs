//! The creek is a second planting on the same walkable terrain.
use super::{js_val, landscape, parsed, stand_name, WebForestRenderer};
use landscape::creek;
use serde_json::json;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl WebForestRenderer {
    #[wasm_bindgen(js_name = creekHeight)]
    pub fn creek_height(x: f64, z: f64) -> f64 {
        creek::height(x, z)
    }

    #[wasm_bindgen(js_name = creekPlanting)]
    pub fn creek_planting() -> String {
        let trees = creek::trees();
        let neighbors = landscape::landscape_competition_neighbors(&trees, 25., 8);
        let rows: Vec<_> = trees.iter().map(|tree| {
            let p = tree.position;
            json!({"x":p.x, "y":p.y, "z":p.z, "yaw":tree.yaw, "age":tree.age as u32,
                "seed":tree.seed, "stand":stand_name(tree.stand), "safeRootReachM":tree.safe_root_reach_m()})
        }).collect();
        json!({"trees":rows,"neighbors":neighbors}).to_string()
    }

    #[wasm_bindgen(js_name = loadCreekGround)]
    pub fn load_creek_ground(&self, families: Vec<String>, scale: f32) -> Result<(), JsValue> {
        let blades = families
            .iter()
            .map(|s| parsed(s).map(|f| f.element).map_err(JsValue::from))
            .collect::<Result<Vec<_>, _>>()?;
        let trees = creek::trees();
        let mut floor = landscape::landscape_undergrowth(&trees);
        // The near bank uses individually grown ground plants.
        floor.fronds.clear();
        floor.tufts.retain_mut(|tuft| {
            let [x, _, z, _] = tuft.pos_scale;
            tuft.pos_scale[3] *= scale;
            (x - 24.).hypot(z - 43.) < 85.
        });
        let centre = [29.12, 54.0];
        for rock in &mut floor.stones {
            let [x, y, z, size] = rock.pos_scale;
            if (x - centre[0] as f32).hypot(z - centre[1] as f32) < 4.5
                && z > 49.5
                && size > 0.28
                && y > 0.5
            {
                let radius = size * 0.62;
                rock.pos_scale[3] = radius;
                rock.pos_scale[1] = creek::height(x.into(), z.into()) as f32 - 0.61 * radius;
            }
        }
        let mut live = self.borrow()?;
        let forest = &mut live.forest;
        forest
            .set_terrain(Some(&landscape::landscape_terrain(&trees)))
            .map_err(js_val)?;
        forest.set_ground_height(Some(Box::new(landscape::terrain_height)));
        forest
            .set_woodland_floor_with_trees(floor, centre, &blades, &trees)
            .map_err(js_val)
    }
}
