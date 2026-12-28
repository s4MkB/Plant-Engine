//! Exporta o projecto para ArchLang (.arch), linguagem de plantas em texto (MIT, github.com/ChanMeng666/archlang).
//! Milímetros, origem em cima à esquerda, y para baixo: a frente (rua) fica em baixo.
use crate::{Projecto, Vao};
use std::fmt::Write;

fn mm(v: f64) -> i64 { (v * 1000.0).round() as i64 }
fn id(s: &str) -> String { let t: String = s.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect(); format!("r_{t}") }
fn uso(t: &str) -> &'static str { match t { "sala" => "living", "cozinha" => "kitchen", "quarto" => "bedroom", "wc" => "bath", "corredor" => "circulation", "escada" => "circulation", "despensa" => "storage", "lavandaria" => "utility", _ => "living" } }

pub fn exportar(p: &Projecto) -> String {
    let ymax = p.todas_divisoes().map(|d| d.y + d.p).fold(0.0, f64::max);
    let x0 = p.todas_divisoes().map(|d| d.x).fold(f64::MAX, f64::min);
    let mut s = format!("plan \"{}\" {{\n  units mm\n  grid 50\n  paper A3 landscape\n  dims auto all\n", p.nome.replace('"', "'"));
    let pisos = p.pisos_todos();
    for (k, q) in pisos.iter().enumerate() {
        if pisos.len() > 1 { let _ = writeln!(s, "  level {k} \"{}\" height 3000 {{", if k == 0 { "Res-do-chao".into() } else { format!("Andar {k}") }); }
        for d in q.divisoes.iter().filter(|d| d.tipo != "varanda") {
            let _ = writeln!(s, "    room id={} at ({},{}) size {}x{} label \"{}\" uses {}", id(&d.id), mm(d.x - x0), mm(ymax - d.y - d.p), mm(d.l), mm(d.p), d.nome, uso(&d.tipo));
        }
        s.push_str("    walls from rooms exterior 150 partition 150\n");
        // posição do centro do vão medida do extremo de menor x ou y do desenho
        let vao = |v: &Vao| -> Option<(String, &'static str, i64)> {
            let d = q.divisoes.iter().find(|d| d.id == v.de && d.tipo != "varanda")?;
            let meio = v.pos + v.largura / 2.0;
            let (lado, c) = match v.lado.as_str() { "frente" => ("bottom", meio), "fundo" => ("top", meio), "esq" => ("left", d.p - meio), _ => ("right", d.p - meio) };
            Some((id(&d.id), lado, mm(c)))
        };
        for (i, porta) in q.portas.iter().enumerate() {
            // entre duas divisões a posição conta-se desde o início do troço de parede comum
            let par = (q.divisoes.iter().find(|d| d.id == porta.de), q.divisoes.iter().find(|d| d.id == porta.para && d.tipo != "varanda"));
            if let (Some(a), Some(b)) = par {
                let meio = porta.pos + porta.largura / 2.0;
                // o ArchLang exige 10 cm de ombreira até à face da parede vizinha: ajusta a posição (ou a largura)
                let horizontal = porta.lado == "frente" || porta.lado == "fundo";
                let linha = match porta.lado.as_str() { "frente" => a.y, "fundo" => a.y + a.p, "esq" => a.x, _ => a.x + a.l };
                let centro = if horizontal { a.x + meio } else { a.y + meio };
                let (mut e0, mut e1) = (f64::MIN, f64::MAX);
                for d in q.divisoes.iter().filter(|d| d.tipo != "varanda") {
                    let (t0, t1, l0, l1) = if horizontal { (d.y, d.y + d.p, d.x, d.x + d.l) } else { (d.x, d.x + d.l, d.y, d.y + d.p) };
                    if linha < t0 - 1e-6 || linha > t1 + 1e-6 { continue; }
                    for e in [l0, l1] { if e <= centro { e0 = e0.max(e) } else { e1 = e1.min(e) } }
                }
                let largura = porta.largura.min(e1 - e0 - 0.40);
                let centro = centro.clamp(e0 + 0.2 + largura / 2.0, (e1 - 0.2 - largura / 2.0).max(e0 + 0.2 + largura / 2.0));
                let c = if horizontal { centro - a.x.max(b.x) } else { (a.y + a.p).min(b.y + b.p) - centro };
                let _ = writeln!(s, "    door id=p{k}_{i} between {} and {} at {} from start width {}", id(&a.id), id(&b.id), mm((c * 20.0).round() / 20.0), mm((largura * 20.0).floor() / 20.0));
                continue;
            }
            if let Some((r, lado, c)) = vao(&Vao { de: porta.de.clone(), lado: porta.lado.clone(), pos: porta.pos, largura: porta.largura, tipo: None }) {
                let _ = writeln!(s, "    door id=p{k}_{i} on {r}.{lado} at {c} from start width {}", mm(porta.largura));
            }
        }
        for (i, j) in q.janelas.iter().enumerate() {
            if let Some((r, lado, c)) = vao(j) { let _ = writeln!(s, "    window id=j{k}_{i} on {r}.{lado} at {c} from start width {} sill 900 head 2100", mm(j.largura)); }
        }
        if pisos.len() > 1 {
            if let Some(d) = q.divisoes.iter().find(|d| d.tipo == "escada") {
                let _ = writeln!(s, "    stair id=esc at ({},{}) size {}x{} dir {}", mm(d.x - x0 + 0.1), mm(ymax - d.y - d.p + 0.1), mm(d.l - 0.2), mm(d.p - 0.2), if k + 1 < pisos.len() { "up" } else { "down" });
            }
            s.push_str("  }\n");
        }
    }
    s.push_str("}\n");
    s
}
