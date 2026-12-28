//! Restricted IFC2x3 comparison for the two Backcountry exports.
//! Only explicit 3D placements with vertical Z, mm or declared inch units.
//! Never infer the scale from the apparent size of a building.
use super::R;
use std::collections::HashMap;
pub struct Step<'a> {
    rows: HashMap<&'a str, &'a str>,
    pub scale: f64,
}
fn body<'a>(row: &'a str, kind: &str) -> Option<&'a str> {
    row.strip_prefix(kind)?
        .strip_prefix('(')?
        .strip_suffix(");")
}
fn xyz(row: &str, kind: &str) -> Option<[f64; 3]> {
    let mut it = body(row, kind)?
        .strip_prefix('(')?
        .strip_suffix(')')?
        .split(',');
    let a = [
        it.next()?.parse::<f64>().ok()?,
        it.next()?.parse().ok()?,
        it.next()?.parse().ok()?,
    ];
    (it.next().is_none() && a.iter().all(|v| v.is_finite())).then_some(a)
}
impl<'a> Step<'a> {
    pub fn parse(text: &'a str) -> R<Self> {
        let mut rows = HashMap::new();
        let mut set = None;
        for line in text.lines() {
            let Some((id, rhs)) = line.trim().split_once('=') else {
                continue;
            };
            if !id.starts_with('#') {
                continue;
            }
            let rhs = rhs.trim();
            if rows.len() >= 400000 || rows.insert(id.trim(), rhs).is_some() {
                return Err("Tabela STEP excessiva ou duplicada".into());
            }
            if let Some(list) = body(rhs, "IFCUNITASSIGNMENT") {
                if set.replace(list).is_some() {
                    return Err("Mais de um sistema de unidades".into());
                }
            }
        }
        let mut scale = None;
        for id in set
            .ok_or("Sem unidades")?
            .trim_matches(['(', ')'])
            .split(',')
        {
            let r = *rows.get(id).ok_or("Unidade não resolvida")?;
            if !r.contains(".LENGTHUNIT.") {
                continue;
            }
            if scale.is_some() {
                return Err("Comprimento ambíguo".into());
            }
            if r == "IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);" {
                scale = Some(0.001)
            } else if let Some(s) = body(r, "IFCCONVERSIONBASEDUNIT") {
                let (_, num) = s
                    .split_once(",.LENGTHUNIT.,'INCH',")
                    .ok_or("Escala desconhecida")?;
                let unit = rows
                    .get(num)
                    .and_then(|r| body(r, "IFCMEASUREWITHUNIT"))
                    .and_then(|s| s.strip_prefix("IFCPOSITIVELENGTHMEASURE(0.0254),"))
                    .and_then(|id| rows.get(id));
                if unit == Some(&"IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);") {
                    scale = Some(0.0254)
                }
            }
        }
        Ok(Self {
            rows,
            scale: scale.ok_or("Unidade fora do perfil")?,
        })
    }
    pub fn beam(&self, rhs: &str) -> Option<[f64; 4]> {
        let at = body(rhs, "IFCBEAM")?.rsplit(',').nth(2)?;
        self.world(at, 0)
    }
    // XY origin in metres and unit vector along local X.
    fn world(&self, id: &str, depth: u8) -> Option<[f64; 4]> {
        if depth > 12 {
            return None;
        }
        let (parent, rel) = body(self.rows.get(id)?, "IFCLOCALPLACEMENT")?.split_once(',')?;
        let mut args = body(self.rows.get(rel)?, "IFCAXIS2PLACEMENT3D")?.split(',');
        let [x, y, _] = xyz(self.rows.get(args.next()?)?, "IFCCARTESIANPOINT")?;
        let vertical = xyz(self.rows.get(args.next()?)?, "IFCDIRECTION")?;
        let [dx, dy, z] = xyz(self.rows.get(args.next()?)?, "IFCDIRECTION")?;
        if vertical != [0., 0., 1.] || z.abs() > 1e-8 || args.next().is_some() {
            return None;
        }
        let d = dx.hypot(dy);
        if d < 1e-10 {
            return None;
        }
        let [px, py, a, b] = if parent == "$" {
            [0., 0., 1., 0.]
        } else {
            self.world(parent, depth + 1)?
        };
        Some([
            px + self.scale * (a * x - b * y),
            py + self.scale * (b * x + a * y),
            (a * dx - b * dy) / d,
            (a * dy + b * dx) / d,
        ])
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rotation_and_scale() {
        let t=Step::parse("#1=IFCUNITASSIGNMENT((#2));\n#2=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);\n#3=IFCLOCALPLACEMENT($,#4);\n#4=IFCAXIS2PLACEMENT3D(#5,#6,#7);\n#5=IFCCARTESIANPOINT((1000.,0.,0.));\n#6=IFCDIRECTION((0.,0.,1.));\n#7=IFCDIRECTION((0.,1.,0.));\n#8=IFCLOCALPLACEMENT(#3,#4);").unwrap();
        assert_eq!(t.world("#8", 0), Some([1., 1., -1., 0.]));
        assert!(t.world("#1", 0).is_none());
    }
}
