//! Modelo 3D (z para cima) gerado a partir do projecto, e exportação GLB.
use crate::comum::*;
use crate::{fechada, segmento, Divisao, Projecto};
use crate::escada::PISO;

pub type V = [f32; 3];
pub const CORES: [(u8, u8, u8); 16] = [(236,234,230),(190,187,182),(32,34,38),(70,100,125),(135,85,50),(188,183,175),(105,135,55),(245,245,242),(60,120,40),(170,160,145),
    (52,55,60),(68,71,76),(82,85,90),(98,101,106),(120,84,56),(60,62,66)];
pub const BR: u8 = 0; const CZ: u8 = 1; const ESC: u8 = 2; const VID: u8 = 3; const MAD: u8 = 4; const PAV: u8 = 5; const REL: u8 = 6;
const CLA: u8 = 7; const FOL: u8 = 8; const TER: u8 = 9; const PED: u8 = 10; const PORTA: u8 = 14;
const P: f64 = 0.3; const H: f64 = 2.8; const E: f64 = 0.15;

pub struct Casa { pub tris: Vec<(u8, [V; 3])>, pub cores: [(u8, u8, u8); 16], semente: u64 }

impl Casa {
    fn quad(&mut self, m: u8, a: V, b: V, c: V, d: V) { self.tris.push((m, [a, b, c])); self.tris.push((m, [a, c, d])); }
    fn bloco(&mut self, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64, m: u8) {
        if x1 - x0 < 1e-4 || y1 - y0 < 1e-4 || z1 - z0 < 1e-4 { return; }
        let v = |i: usize| -> V { [(if i & 4 != 0 { x1 } else { x0 }) as f32, (if i & 2 != 0 { y1 } else { y0 }) as f32, (if i & 1 != 0 { z1 } else { z0 }) as f32] };
        for q in [[0,1,3,2],[4,6,7,5],[0,4,5,1],[2,3,7,6],[0,2,6,4],[1,5,7,3]] { self.quad(m, v(q[0]), v(q[1]), v(q[2]), v(q[3])); }
    }
    fn acaso(&mut self) -> f64 { self.semente = self.semente.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (self.semente >> 33) as f64 / (1u64 << 31) as f64 }
    /// Caixa definida ao longo de uma face: u = ao longo, d = para fora.
    fn face(&mut self, lado: &str, pos: f64, u: (f64, f64), d: (f64, f64), z: (f64, f64), m: u8) {
        match lado {
            "frente" => self.bloco(u.0, u.1, pos - d.1, pos - d.0, z.0, z.1, m),
            "fundo" => self.bloco(u.0, u.1, pos + d.0, pos + d.1, z.0, z.1, m),
            "esq" => self.bloco(pos - d.1, pos - d.0, u.0, u.1, z.0, z.1, m),
            _ => self.bloco(pos + d.0, pos + d.1, u.0, u.1, z.0, z.1, m),
        }
    }
    fn pedra(&mut self, lado: &str, pos: f64, a0: f64, a1: f64, z0: f64, z1: f64) {
        let mut z = z0;
        while z < z1 - 0.02 {
            let h = (0.06 + 0.05 * self.acaso()).min(z1 - z);
            let mut a = a0;
            while a < a1 - 0.02 {
                let w = (0.18 + 0.27 * self.acaso()).min(a1 - a);
                let d = 0.02 + 0.05 * self.acaso();
                let m = PED + (self.acaso() * 3.999) as u8;
                self.face(lado, pos, (a, a + w - 0.008), (0.0, d), (z, z + h - 0.008), m);
                a += w;
            }
            z += h;
        }
    }
    fn vaso(&mut self, x: f64, y: f64) {
        let n = 20;
        let pt = |i: usize, r: f64, z: f64| -> V { let a = i as f64 / n as f64 * std::f64::consts::TAU; [(x + r * a.cos()) as f32, (y + r * a.sin()) as f32, z as f32] };
        for i in 0..n { self.quad(CLA, pt(i, 0.17, 0.0), pt(i + 1, 0.17, 0.0), pt(i + 1, 0.24, 0.6), pt(i, 0.24, 0.6)); }
        for _ in 0..90 {
            let (a, r, z) = (self.acaso() * std::f64::consts::TAU, self.acaso().sqrt() * 0.34, 0.62 + self.acaso() * 0.5);
            let (cx, cy, g) = (x + r * a.cos(), y + r * a.sin(), self.acaso() * std::f64::consts::TAU);
            let (dx, dy, t) = (g.cos(), g.sin(), (self.acaso() - 0.5) * 0.1);
            let v = |u: f64, w: f64, h: f64| -> V { [(cx + u * dx - w * dy) as f32, (cy + u * dy + w * dx) as f32, (z + h) as f32] };
            self.quad(FOL, v(-0.11, 0.0, -t), v(0.0, -0.05, 0.02), v(0.11, 0.0, t), v(0.0, 0.05, 0.02));
        }
    }
    /// Parede frontal do alpendre com vão circular.
    fn biombo(&mut self, x0: f64, x1: f64, y: f64, z0: f64, z1: f64) {
        let (cx, cz) = ((x0 + x1) / 2.0, z0 + (z1 - z0) * 0.54);
        let r = ((x1 - x0) * 0.33).min(0.42);
        let n = 72;
        let pts = |i: usize| {
            let a = i as f64 / n as f64 * std::f64::consts::TAU;
            let (c, s) = (a.cos(), a.sin());
            let tx = if c > 1e-9 { (x1 - cx) / c } else if c < -1e-9 { (x0 - cx) / c } else { 1e9 };
            let tz = if s > 1e-9 { (z1 - cz) / s } else if s < -1e-9 { (z0 - cz) / s } else { 1e9 };
            let t = tx.min(tz);
            ((cx + r * c, cz + r * s), (cx + t * c, cz + t * s))
        };
        for i in 0..n {
            let ((a, b), (c, d)) = (pts(i), pts(i + 1));
            for yy in [y, y + 0.2] {
                let v = |q: (f64, f64)| -> V { [q.0 as f32, yy as f32, q.1 as f32] };
                self.quad(BR, v(a), v(b), v(d), v(c));
            }
            self.quad(CZ, [a.0 as f32, y as f32, a.1 as f32], [c.0 as f32, y as f32, c.1 as f32], [c.0 as f32, (y + 0.2) as f32, c.1 as f32], [a.0 as f32, (y + 0.2) as f32, a.1 as f32]);
        }
        self.bloco(x0, x0 + 0.02, y, y + 0.2, z0, z1, BR);
        self.bloco(x1 - 0.02, x1, y, y + 0.2, z0, z1, BR);
    }

    /// GLB (glTF 2.0 binário), y para cima.
    pub fn glb(&self) -> Vec<u8> {
        let (mut bin, mut views, mut acc, mut prims, mut mats) = (Vec::<u8>::new(), vec![], vec![], vec![], vec![]);
        for (m, &(r, g, b)) in self.cores.iter().enumerate() {
            let tris: Vec<_> = self.tris.iter().filter(|t| t.0 as usize == m).collect();
            if tris.is_empty() { continue; }
            let (mut pos, mut nor) = (Vec::new(), Vec::new());
            let (mut mi, mut ma) = ([f32::MAX; 3], [f32::MIN; 3]);
            for (_, t) in &tris {
                let q: Vec<V> = t.iter().map(|v| [v[0], v[2], -v[1]]).collect();
                let n = crate::render::normalizar(crate::render::cruz(crate::render::menos(q[1], q[0]), crate::render::menos(q[2], q[0])));
                for v in q { for k in 0..3 { mi[k] = mi[k].min(v[k]); ma[k] = ma[k].max(v[k]); } pos.push(v); nor.push(n); }
            }
            let first = acc.len();
            for (dados, lim) in [(&pos, true), (&nor, false)] {
                let ini = bin.len();
                for v in dados.iter() { for c in v { bin.extend_from_slice(&c.to_le_bytes()); } }
                views.push(serde_json::json!({"buffer":0,"byteOffset":ini,"byteLength":bin.len()-ini,"target":34962}));
                let mut a = serde_json::json!({"bufferView":views.len()-1,"componentType":5126,"count":dados.len(),"type":"VEC3"});
                if lim { a["min"] = serde_json::json!(mi); a["max"] = serde_json::json!(ma); }
                acc.push(a);
            }
            let lin = |c: u8| crate::render::linear(c);
            mats.push(serde_json::json!({"doubleSided":true,"pbrMetallicRoughness":{"baseColorFactor":[lin(r),lin(g),lin(b),1.0],"metallicFactor":0.0,"roughnessFactor":0.8}}));
            prims.push(serde_json::json!({"attributes":{"POSITION":first,"NORMAL":first+1},"material":mats.len()-1}));
        }
        let mut js = serde_json::json!({"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],"meshes":[{"primitives":prims}],
            "materials":mats,"accessors":acc,"bufferViews":views,"buffers":[{"byteLength":bin.len()}]}).to_string().into_bytes();
        while js.len() % 4 != 0 { js.push(b' '); }
        let mut out = b"glTF".to_vec();
        for v in [2u32, (28 + js.len() + bin.len()) as u32, js.len() as u32, 0x4E4F534A] { out.extend_from_slice(&v.to_le_bytes()); }
        out.extend(js);
        out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
        out.extend_from_slice(&0x004E4942u32.to_le_bytes());
        out.extend(bin);
        out
    }
}

struct Abertura { a: f64, b: f64, z0: f64, z1: f64, porta: bool, exterior: bool, tipo: &'static crate::biblioteca::Tipo }

pub fn construir(p: &Projecto) -> Casa {
    let est = crate::biblioteca::estilo(&p.estilo);
    let mut cores = CORES;
    cores[BR as usize] = est.parede;
    cores[ESC as usize] = est.caixilho;
    let moderno = est.id == "moderno";
    let mut c = Casa { tris: Vec::new(), cores, semente: 7 };
    let (x0, y0, x1, y1) = envolvente(p);
    let pisos = p.pisos_todos();
    let nn = pisos.len();
    let topo = P + H; // tecto do rés-do-chão
    let alto = topo + PISO * (nn - 1) as f64; // tecto do último piso
    let t = &p.terreno;
    c.bloco(x0 - 25.0, x1 + 25.0, y0 - 25.0, y1 + 25.0, -0.3, -0.06, TER);
    c.bloco(-p.casa.x, t.largura - p.casa.x, -p.casa.y, t.profundidade - p.casa.y, -0.06, 0.0, PAV);
    c.bloco(x0 - 0.8, x1 - 0.8, -p.casa.y + 0.6, y0 - 3.4, 0.0, 0.02, REL);

    for (k, piso) in pisos.iter().enumerate() {
        let zb = P + PISO * k as f64;
        let teto = zb + H;
        // há piso fechado por cima deste ponto?
        let coberto = |x: f64, y: f64| k + 1 < nn && pisos[k + 1].divisoes.iter().any(|d| fechada(d) && x > d.x && x < d.x + d.l && y > d.y && y < d.y + d.p);
        // paredes reais com vãos
        for d in piso.divisoes.iter().filter(|d| fechada(d)) {
            if k == 0 { c.bloco(d.x, d.x + d.l, d.y, d.y + d.p, 0.0, P, CZ); }
            let chao = if d.tipo == "wc" || d.tipo == "cozinha" { CLA } else { MAD };
            if d.tipo != "escada" || k == 0 { c.bloco(d.x + 0.02, d.x + d.l - 0.02, d.y + 0.02, d.y + d.p - 0.02, zb, zb + 0.01, chao); }
            // o vão da escada fica aberto na laje intermédia
            if d.tipo != "escada" || k + 1 == nn { c.bloco(d.x, d.x + d.l, d.y, d.y + d.p, teto, teto + 0.2, BR); }
            for lado in ["frente", "fundo", "esq", "dir"] { paredes(piso, &mut c, d, lado, zb, &p.estilo); }
        }
        if k + 1 < nn {
            for d in piso.divisoes.iter().filter(|d| d.tipo == "escada") {
                if let Ok(e) = crate::escada::dimensionar(d) {
                    for (u0, u1, v0, v1, z) in e.degraus() {
                        let (a, b) = (e.xy(u0, v0), e.xy(u1, v1));
                        c.bloco(a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1), zb + z - 0.2, zb + z, CZ);
                    }
                }
            }
        }
        // platibanda nas paredes exteriores sem piso por cima
        for d in piso.divisoes.iter().filter(|d| fechada(d)) {
            for lado in ["frente", "fundo", "esq", "dir"] {
                let ini = if lado == "esq" || lado == "dir" { d.y } else { d.x };
                let pos = match lado { "frente" => d.y, "fundo" => d.y + d.p, "esq" => d.x, _ => d.x + d.l };
                for (a, b) in livres(piso, d, lado) {
                    let m = ini + (a + b) / 2.0;
                    let (mx, my) = match lado { "frente" => (m, d.y + 0.2), "fundo" => (m, d.y + d.p - 0.2), "esq" => (d.x + 0.2, m), _ => (d.x + d.l - 0.2, m) };
                    if coberto(mx, my) { continue; }
                    c.face(lado, pos, (ini + a, ini + b), (-0.15, 0.0), (teto + 0.2, teto + 0.65), BR);
                    c.face(lado, pos, (ini + a - 0.03, ini + b + 0.03), (-0.18, 0.03), (teto + 0.65, teto + 0.72), CZ);
                    if est.beiral > 0.0 { c.face(lado, pos, (ini + a - est.beiral * 0.5, ini + b + est.beiral * 0.5), (0.0, est.beiral), (teto + 0.08, teto + 0.2), if est.beiral >= 0.5 { MAD } else { CLA }); }
                }
            }
        }
        // varandas dos andares: pavimento e guarda
        if k > 0 {
            for v in piso.divisoes.iter().filter(|d| d.tipo == "varanda") {
                let (a, b, f, t) = (v.x, v.x + v.l, v.y, v.y + v.p);
                c.bloco(a, b, f, t, zb - 0.2, zb + 0.01, MAD);
                c.bloco(a - 0.05, b, f - 0.08, f + 0.02, zb - 0.25, zb + 0.05, BR);
                for (x0, x1, y0, y1) in [(a, b, f, f + 0.03), (a, a + 0.03, f, t), (b - 0.03, b, f, t)] {
                    c.bloco(x0, x1, y0, y1, zb + 0.08, zb + 0.95, VID);
                    c.bloco(x0 - 0.01, x1 + 0.01, y0 - 0.01, y1 + 0.01, zb + 0.95, zb + 1.03, ESC);
                }
            }
        }
    }
    if let Some(d) = p.divisoes.iter().find(|d| d.tipo == "quarto" && nn == 1 && moderno) {
        c.bloco(d.x + 0.8, d.x + d.l - 0.4, d.y + 0.3, d.y + d.p + 1.0, topo + 0.2, topo + 1.05, BR);
        c.bloco(d.x + 0.74, d.x + d.l - 0.34, d.y + 0.24, d.y + d.p + 1.06, topo + 1.05, topo + 1.13, CZ);
    }

    // alpendre: deck, degraus, pala, biombo com círculo, lâminas e pilar de pedra
    let varanda = p.divisoes.iter().find(|d| d.tipo == "varanda");
    if nn > 1 && moderno { composicao(&mut c, &pisos, p, y0, alto); }
    // varanda simples nos outros estilos
    if let Some(v) = varanda.filter(|_| !moderno) {
        let (a, b, f, fim) = (v.x, v.x + v.l, v.y, v.y + v.p);
        c.bloco(a, b, f, fim, 0.0, P, CZ);
        c.bloco(a - 0.1, b + 0.1, f - 0.1 - est.beiral * 0.5, fim, topo - 0.05, topo + 0.12, if est.beiral >= 0.5 { MAD } else { BR });
        let n = ((b - a) / 1.6).ceil().max(1.0) as usize;
        for i in 0..=n { let x = a + (b - a - 0.15) * i as f64 / n as f64; c.bloco(x, x + 0.15, f, f + 0.15, P, topo - 0.05, if est.beiral >= 0.5 { MAD } else { BR }); }
    }
    if let Some(v) = varanda.filter(|_| nn == 1 && moderno) {
        let (a, b, f) = (v.x, v.x + v.l, v.y);
        let fim = v.y + v.p;
        let esquerda = a + b <= x0 + x1; // extremo livre
        c.bloco(a, b, f, fim, 0.0, P - 0.02, CZ);
        let mut x = a + 0.02;
        while x < b - 0.03 { c.bloco(x, (x + 0.14).min(b), f, fim, P - 0.02, P + 0.012, MAD); x += 0.15; }
        c.bloco(a - 0.05, b, f - 0.1, fim + 0.05, topo - 0.1, topo + 0.24, BR);
        c.bloco(a - 0.08, b, f - 0.13, fim + 0.05, topo + 0.24, topo + 0.3, CZ);
        let porta = p.portas.iter().find(|q| q.para == "fora" && q.lado == "frente").map(|q| div(p, &q.de).x + q.pos).unwrap_or((a + b) / 2.0);
        c.bloco(porta, porta + 1.3, f - 0.35, f, 0.0, 0.2, CLA);
        c.bloco(porta, porta + 1.3, f - 0.65, f - 0.35, 0.0, 0.1, CLA);
        let larg = (porta - a - 0.65).clamp(0.9, 1.35);
        let (bx0, bx1, lam) = if esquerda { (a - 0.05, a + larg, a + larg + 0.12) } else { (b - larg, b + 0.05, b - larg - 0.55) };
        c.biombo(bx0, bx1, f - 0.05, P, topo - 0.1);
        for k in 0..3 { let x = lam + k as f64 * 0.22; c.bloco(x, x + 0.11, f - 0.2, f + 0.05, 0.0, topo + 0.65, CZ); }
        let junta = if esquerda { b } else { a };
        let (px0, px1) = (junta - 0.65, junta + 0.6);
        let ptopo = if nn == 1 { topo + 1.5 } else { alto + 0.9 };
        c.bloco(px0, px1, v.y + v.p - 0.2, v.y + v.p + 0.8, 0.0, ptopo, PED + 1);
        c.pedra("frente", fim - 0.2, px0, px1, 0.0, ptopo);
        c.pedra("esq", px0, fim - 0.2, fim + 0.8, 0.0, ptopo);
        c.pedra("dir", px1, fim - 0.2, fim + 0.8, 0.0, ptopo);
        c.pedra("fundo", fim + 0.8, px0, px1, topo + 0.2, ptopo);
        c.bloco(px0 - 0.05, px1 + 0.05, fim - 0.3, fim + 0.85, ptopo, ptopo + 0.08, CZ);
        c.vaso(junta - 0.45, fim - 0.65); c.vaso(junta + 0.2, fim - 0.65);
        c.vaso(if esquerda { a - 0.35 } else { b + 0.35 }, f - 0.4);
        // pórtico no volume da frente sem alpendre
        let (i, j) = if esquerda { (px1 - 0.05, x1 + 0.3) } else { (x0 - 0.3, px0 + 0.05) };
        if nn == 1 {
        c.bloco(i, j, y0 - 1.0, y0 + 0.05, topo + 0.2, topo + 0.62, CZ);
        c.bloco(i - 0.03, j + 0.03, y0 - 1.03, y0 + 0.05, topo + 0.62, topo + 0.68, CLA);
        let (ca, cb) = if esquerda { (j - 0.25, j) } else { (i, i + 0.25) };
        c.bloco(ca, cb, y0 - 1.0, y0 + 0.05, 0.0, topo + 0.2, CZ);
        }
    }
    // faixas de pedra no maior pano cego de cada fachada lateral e posterior
    for (lado, pos, ini, fim) in [("esq", x0, y0, y1), ("dir", x1, y0, y1), ("fundo", y1, x0, x1)].into_iter().filter(|_| moderno) {
        let mut ocup: Vec<(f64, f64)> = p.janelas.iter().map(|j| (j.de.clone(), j.lado.clone(), j.pos, j.largura))
            .chain(p.portas.iter().map(|q| (q.de.clone(), q.lado.clone(), q.pos, q.largura)))
            .filter(|v| v.1 == lado).filter_map(|v| segmento(div(p, &v.0), &v.1, v.2, v.3))
            .filter(|s| (if lado == "fundo" { s.1 } else { s.0 } - pos).abs() < 1e-6)
            .map(|s| if lado == "fundo" { (s.0, s.2) } else { (s.1, s.3) }).collect();
        ocup.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut ant, mut melhor) = (ini, (0.0, 0.0));
        for (a, b) in ocup.into_iter().chain([(fim, fim)]) { if a - ant > melhor.1 - melhor.0 { melhor = (ant, a); } ant = ant.max(b); }
        if melhor.1 - melhor.0 >= 1.5 { let m = (melhor.0 + melhor.1) / 2.0; c.pedra(lado, pos, m - 0.5, m + 0.5, 0.0, if nn == 1 { topo + 0.2 } else { topo }); }
    }
    c
}

/// Fachada principal das casas com andares: alpendre, moldura no volume avançado, ripado e lâmina de pedra.
fn composicao(c: &mut Casa, pisos: &[Projecto], p: &Projecto, y0: f64, alto: f64) {
    let topo = P + H;
    if let Some(v) = p.divisoes.iter().find(|d| d.tipo == "varanda") {
        let (a, b, f, fim) = (v.x, v.x + v.l, v.y, v.y + v.p);
        c.bloco(a, b, f, fim, 0.0, P - 0.02, CZ);
        let mut x = a + 0.02;
        while x < b - 0.03 { c.bloco(x, (x + 0.14).min(b), f, fim, P - 0.02, P + 0.012, MAD); x += 0.15; }
        // pala fina e dois prumos
        c.bloco(a - 0.1, b, f - 0.1, fim, topo - 0.02, topo + 0.2, BR);
        for x in [a, b - 0.12] { c.bloco(x, x + 0.12, f, f + 0.12, 0.0, topo, ESC); }
        let porta = p.portas.iter().find(|q| q.para == "fora" && q.lado == "frente").map(|q| div(p, &q.de).x + q.pos).unwrap_or((a + b) / 2.0);
        c.bloco(porta - 0.1, porta + 1.2, f - 0.35, f, 0.0, 0.2, CLA);
        c.bloco(porta - 0.1, porta + 1.2, f - 0.7, f - 0.35, 0.0, 0.1, CLA);
        c.vaso(a + 0.45, f - 0.35); c.vaso(b - 0.45, f - 0.35);
    }
    for (k, piso) in pisos.iter().enumerate().skip(1) {
        let zb = P + PISO * k as f64;
        for d in piso.divisoes.iter().filter(|d| fechada(d) && (d.y - y0).abs() < 1e-6) {
            let (a, b) = (d.x, d.x + d.l);
            // moldura saliente
            c.face("frente", y0, (a - 0.08, b + 0.08), (0.0, 0.5), (zb + H, zb + H + 0.72), BR);
            c.face("frente", y0, (a - 0.08, b + 0.08), (0.0, 0.5), (zb - 0.25, zb), BR);
            for x in [a - 0.08, b - 0.12] { c.face("frente", y0, (x, x + 0.2), (0.0, 0.5), (zb, zb + H), BR); }
            // ripado de madeira no maior pano sem janela
            let mut vaos: Vec<(f64, f64)> = piso.janelas.iter().filter(|j| j.de == d.id && j.lado == "frente").map(|j| (a + j.pos, a + j.pos + j.largura)).collect();
            vaos.sort_by(|x, y| x.0.total_cmp(&y.0));
            let (mut ant, mut melhor) = (a + 0.12, (0.0, 0.0));
            for (i, j) in vaos.into_iter().chain([(b - 0.12, b)]) { if i - ant > melhor.1 - melhor.0 { melhor = (ant, i); } ant = ant.max(j); }
            let mut x = melhor.0 + 0.08;
            while x < melhor.1 - 0.14 { c.face("frente", y0, (x, x + 0.06), (0.02, 0.1), (zb, zb + H), MAD); x += 0.13; }
            // lâmina de pedra que sobe do terreno e passa a cobertura
            let (l0, l1) = (a - 0.45, a - 0.08);
            c.bloco(l0, l1, y0 - 0.55, y0 + 0.05, 0.0, alto + 1.25, PED + 1);
            c.pedra("frente", y0 - 0.55, l0, l1, 0.0, alto + 1.25);
            c.pedra("esq", l0, y0 - 0.55, y0 + 0.05, 0.0, alto + 1.25);
            c.pedra("dir", l1, y0 - 0.55, y0 + 0.05, 0.0, alto + 1.25);
            c.bloco(l0 - 0.04, l1 + 0.04, y0 - 0.6, y0 + 0.08, alto + 1.25, alto + 1.33, CZ);
        }
    }
}

/// `base` é a cota do pavimento deste piso.
fn paredes(p: &Projecto, c: &mut Casa, d: &Divisao, lado: &str, base: f64, est: &str) {
    let vert = lado == "esq" || lado == "dir";
    let (ini, comp) = if vert { (d.y, d.p) } else { (d.x, d.l) };
    let pos = match lado { "frente" => d.y, "fundo" => d.y + d.p, "esq" => d.x, _ => d.x + d.l };
    let ext = livres(p, d, lado);
    // vãos desta parede, mesmo que declarados na divisão vizinha
    let mut ab: Vec<Abertura> = Vec::new();
    let todos = p.janelas.iter().map(|j| (&j.de, &j.lado, j.pos, j.largura, false, &j.tipo, true)).chain(p.portas.iter().map(|q| (&q.de, &q.lado, q.pos, q.largura, true, &q.tipo, q.para == "fora")));
    for (de, l, u, w, porta, pedido, fora) in todos {
        let o = div(p, de);
        let Some(s) = segmento(o, l, u, w) else { continue };
        let (sv, fixo, a, b) = if (s.0 - s.2).abs() < 1e-6 { (true, s.0, s.1, s.3) } else { (false, s.1, s.0, s.2) };
        if sv != vert || (fixo - pos).abs() > 1e-6 || b <= ini || a >= ini + comp { continue; }
        let exterior = ext.iter().any(|&(i, j)| a >= ini + i - 1e-6 && b <= ini + j + 1e-6);
        let na_varanda = p.divisoes.iter().any(|v| v.tipo == "varanda" && lado == "frente" && a >= v.x && b <= v.x + v.l && (v.y + v.p - pos).abs() < 1e-6);
        let z0 = if porta { 0.0 } else if o.tipo == "wc" { 1.6 } else if na_varanda { 0.9 } else { 1.0 };
        ab.push(Abertura { a: a.max(ini), b: b.min(ini + comp), z0, z1: 2.2, porta, exterior, tipo: crate::biblioteca::tipo(porta, pedido, est, fora, o.tipo == "wc") });
    }
    ab.sort_by(|x, y| x.a.total_cmp(&y.a));
    let mut cur = ini;
    let parede = |c: &mut Casa, a: f64, b: f64, z0: f64, z1: f64| c.face(lado, pos, (a, b), (-E / 2.0 - 0.0, 0.0), (z0, z1), BR);
    for o in &ab {
        parede(c, cur, o.a, base, base + H);
        parede(c, o.a, o.b, base, base + o.z0);
        parede(c, o.a, o.b, base + o.z1, base + H);
        cur = o.b;
        if !o.exterior { continue; }
        let (z0, z1) = (base + o.z0, base + o.z1);
        let arco = |c: &mut Casa| {
            if !o.tipo.arco { return; }
            let (m, r) = ((o.a + o.b) / 2.0, (o.b - o.a) / 2.0);
            let flecha = r.min(0.6);
            const N: usize = 24;
            for i in 0..N {
                let (u0, u1) = (o.a + 2.0 * r * i as f64 / N as f64, o.a + 2.0 * r * (i + 1) as f64 / N as f64);
                let x = ((u0 + u1) / 2.0 - m) / r;
                let z = z1 - flecha + flecha * (1.0 - x * x).max(0.0).sqrt();
                c.face(lado, pos, (u0, u1), (-E / 2.0, 0.0), (z, z1), BR);
                c.face(lado, pos, (u0, u1), (-0.02, 0.04), (z, z + 0.07), CLA);
            }
        };
        if o.porta && !o.tipo.vidro {
            c.face(lado, pos, (o.a, o.b), (-0.1, -0.05), (z0, z1), PORTA + 1);
            for (k0, k1) in [(0.15, 0.95), (1.1, 1.95)] { c.face(lado, pos, (o.a + 0.18, o.b - 0.18), (-0.05, -0.03), (z0 + k0, z0 + k1), ESC); }
            if o.tipo.folhas > 1 { let m = (o.a + o.b) / 2.0; c.face(lado, pos, (m - 0.01, m + 0.01), (-0.05, -0.02), (z0, z1), ESC); }
            c.face(lado, pos, (o.b - 0.14, o.b - 0.09), (-0.05, 0.0), (z0 + 0.95, z0 + 1.15), CLA);
            arco(c);
            continue;
        }
        c.face(lado, pos, (o.a, o.b), (-0.09, -0.075), (z0, z1), VID);
        for (a, b, k0, k1) in [(o.a, o.b, z0, z0 + 0.06), (o.a, o.b, z1 - 0.06, z1), (o.a, o.a + 0.06, z0, z1), (o.b - 0.06, o.b, z0, z1)] { c.face(lado, pos, (a, b), (-0.09, -0.03), (k0, k1), ESC); }
        if o.tipo.abre == crate::biblioteca::Abre::Laminas {
            let mut z = z0 + 0.12;
            while z < z1 - 0.1 { c.face(lado, pos, (o.a, o.b), (-0.08, -0.02), (z, z + 0.02), ESC); z += 0.12; }
        }
        for k in 1..o.tipo.folhas { let m = o.a + (o.b - o.a) * k as f64 / o.tipo.folhas as f64; c.face(lado, pos, (m - 0.03, m + 0.03), (-0.09, -0.035), (z0, z1), ESC); }
        arco(c);
        if o.porta { continue; }
        c.face(lado, pos, (o.a - 0.05, o.b + 0.05), (-0.05, 0.09), (z0 - 0.07, z0), CZ);
        if lado != "frente" && o.z0 < 1.5 { c.face(lado, pos, (o.a - 0.2, o.b + 0.2), (0.0, 0.45), (z1 + 0.12, z1 + 0.22), CZ); }
    }
    parede(c, cur, ini + comp, base, base + H);
}
