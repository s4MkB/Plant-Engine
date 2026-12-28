//! Cobertura geométrica de rectângulos alinhados, sem amostragem discreta.
//! Não certifica apoio resistente, apenas cobertura em planta. Coordenadas em metros.
use crate::Divisao;

#[derive(Clone, Copy, Debug)]
struct Rect { x0: f64, y0: f64, x1: f64, y1: f64 }
impl Rect {
    fn from_div(d: &Divisao) -> Option<Self> {
        let r = Self { x0: d.x, y0: d.y, x1: d.x + d.l, y1: d.y + d.p };
        ([r.x0,r.y0,r.x1,r.y1].iter().all(|v| v.is_finite()) && r.x1 > r.x0 && r.y1 > r.y0).then_some(r)
    }
    fn intersection(self, b: Self) -> Option<Self> {
        let r = Self { x0: self.x0.max(b.x0), y0: self.y0.max(b.y0), x1: self.x1.min(b.x1), y1: self.y1.min(b.y1) };
        (r.x1 > r.x0 && r.y1 > r.y0).then_some(r)
    }
}
/// Union of clipped rectangles, measured by disjoint x-slabs. No double counting.
fn uncovered(target: Rect, covers: &[Rect]) -> f64 {
    let clipped: Vec<_> = covers.iter().filter_map(|r| target.intersection(*r)).collect();
    let mut xs = vec![target.x0, target.x1];
    for r in &clipped { xs.extend([r.x0, r.x1]); }
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    let mut gap = 0.0;
    for w in xs.windows(2) {
        let dx = w[1] - w[0];
        if dx <= 0.0 { continue; }
        let mut ys: Vec<_> = clipped.iter().filter(|r| r.x0 <= w[0] && r.x1 >= w[1]).map(|r| (r.y0,r.y1)).collect();
        ys.sort_by(|a,b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut end = target.y0;
        let mut missing = 0.0;
        for (a,b) in ys { if a > end { missing += a-end; } end = end.max(b); }
        missing += (target.y1-end).max(0.0);
        gap += dx * missing;
    }
    gap
}
/// None: geometria inválida; Some: área sem cobertura, em m².
pub(crate) fn area_sem_cobertura(d: &Divisao, piso_inferior: &[Divisao]) -> Option<f64> {
    let target = Rect::from_div(d)?;
    let covers = piso_inferior.iter().map(Rect::from_div).collect::<Option<Vec<_>>>()?;
    let area = uncovered(target, &covers);
    area.is_finite().then_some(area)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn r(x0:f64,y0:f64,x1:f64,y1:f64)->Rect { Rect{x0,y0,x1,y1} }
    #[test] fn cobertura_integral() { assert_eq!(uncovered(r(0.,0.,10.,10.), &[r(0.,0.,5.,10.),r(5.,0.,10.,10.)]), 0.); }
    #[test] fn vazio_entre_pontos_da_grelha() { assert!((uncovered(r(0.,0.,10.,10.), &[r(0.,0.,1.8,10.),r(2.2,0.,10.,10.)])-4.).abs()<1e-9); }
    #[test] fn sobreposicao_nao_conta_duas_vezes() { assert_eq!(uncovered(r(0.,0.,10.,10.), &[r(0.,0.,6.,10.),r(3.,0.,8.,10.)]),20.); }
    #[test] fn sem_cobertura() { assert_eq!(uncovered(r(0.,0.,10.,10.), &[]),100.); }
    #[test] fn recorta_fora_do_alvo() { assert_eq!(uncovered(r(0.,0.,10.,10.), &[r(-2.,-2.,12.,12.)]),0.); }
    #[test] fn dimensoes_invalidas() { let d=Divisao{id:"x".into(),nome:"x".into(),tipo:"sala".into(),x:0.,y:0.,l:0.,p:1.}; assert!(area_sem_cobertura(&d,&[]).is_none()); }
}
