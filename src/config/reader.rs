use crate::config::layout::{Dir, LayoutIntent, Rect, WMSlot};

use std::fs::read_to_string;
use std::path::Path;

use rhai::{Dynamic, Engine};

#[allow(dead_code)]
pub fn load_config<P: AsRef<Path>>(config: P) -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = Engine::new();
    engine
        .register_type_with_name::<Dir>("Dir")
        .register_type_with_name::<LayoutIntent>("LayoutIntent")
        .register_type_with_name::<Rect>("Rect")
        .register_type_with_name::<WMSlot>("WMSlot")
        .register_fn("compute", WMSlot::compute)
        .register_fn("split", Rect::split)
        .register_fn("subdiv", Rect::subdiv)
        .register_fn("rect", |x: i64, y: i64, w: i64, h: i64| {
            Rect { x: x as i32,
                   y: y as i32,
                   w: w as u32,
                   h: h as u32,
            }
        });


    let file = read_to_string(config)?;

    let result: Dynamic = engine.eval(&file)?;
    let map = result.cast::<rhai::Map>();
    // let gaps = map.get("gaps").unwrap().clone().cast::<i64>();
    // dbg!(gaps);
    dbg!(map);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_a_rhai_config() {
        let config = "ftrc.rhai";
        let res = load_config(config);
        assert!(res.is_ok(), "Expected a config but got {:?}", res.err());
    }
}

