//! Perfis de normas. Cada perfil é uma família coerente: nunca se misturam coeficientes entre perfis.
//! Para acrescentar uma norma: novo perfil aqui, caso de teste calculado à mão e registo em NORMAS.md.

#[derive(Clone, Copy, PartialEq)]
pub enum Familia { RsaRebap, Eurocodigo }

#[derive(Clone, Copy)]
pub struct Norma {
    pub familia: Familia,
    pub nome: &'static str,
    pub betao: &'static str,
    pub aco: &'static str,
    pub gama_g: f64,
    pub gama_q: f64,
    /// tensão do bloco rectangular comprimido (kPa)
    pub sigma_c: f64,
    /// valor de cálculo do aço (kPa)
    pub fyd: f64,
    /// sobrecarga em cobertura não acessível (kN/m²)
    pub q_cobertura: f64,
    /// percentagem mínima de armadura de flexão
    pub rho_min: f64,
    /// módulo de elasticidade, tracção média e aderência do betão (kPa)
    pub ecm: f64,
    pub fctm: f64,
    pub fbd: f64,
}

pub const RSA_REBAP: Norma = Norma { familia: Familia::RsaRebap, nome: "RSA e REBAP", betao: "B25", aco: "A400",
    gama_g: 1.5, gama_q: 1.5, sigma_c: 0.85 * 13.3e3, fyd: 348e3, q_cobertura: 1.0, rho_min: 0.0015,
    ecm: 30.5e6, fctm: 2.2e3, fbd: 2.25 * 1.07e3 };

/// EN 1990/1991/1992-1-1 (1.ª geração), valores recomendados, alfa_cc = 0,85; sem Anexo Nacional.
pub const EUROCODIGO: Norma = Norma { familia: Familia::Eurocodigo, nome: "Eurocódigos (EN 1990, 1991, 1992-1-1)", betao: "C25/30", aco: "B500",
    gama_g: 1.35, gama_q: 1.5, sigma_c: 0.85 * 25.0e3 / 1.5, fyd: 500e3 / 1.15, q_cobertura: 0.4, rho_min: 0.00135,
    ecm: 31.0e6, fctm: 2.6e3, fbd: 2.25 * 1.2e3 };

pub fn escolher(id: &str) -> Result<Norma, String> {
    match id {
        "" | "rsa-rebap" => Ok(RSA_REBAP),
        "eurocodigo" => Ok(EUROCODIGO),
        _ => Err(format!("norma \"{id}\" ainda não implementada (disponíveis: rsa-rebap, eurocodigo)")),
    }
}

impl Norma {
    /// Resistência ao esforço transverso sem contribuição de estribos (kN).
    pub fn vrd_c(&self, bw: f64, d: f64, as_: f64) -> f64 {
        match self.familia {
            Familia::RsaRebap => 0.65e3 * bw * d, // tau1 = 0,6 fctd (art. 53)
            Familia::Eurocodigo => {
                let k = (1.0 + (0.2 / d).sqrt()).min(2.0);
                let v = (0.12 * k * (100.0 * (as_ / (bw * d)).min(0.02) * 25.0f64).cbrt()).max(0.035 * k.powf(1.5) * 5.0);
                v * 1e3 * bw * d
            }
        }
    }
    /// Esforço transverso máximo (esmagamento das bielas), kN.
    pub fn vrd_max(&self, bw: f64, d: f64) -> f64 {
        match self.familia { Familia::RsaRebap => 0.3 * 13.3e3 * bw * d, Familia::Eurocodigo => 0.243 * self.sigma_c * bw * d }
    }
    /// Espaçamento de estribos Ø6 de 2 ramos (m).
    pub fn estribos(&self, vsd: f64, bw: f64, d: f64, as_: f64, asw: f64) -> f64 {
        let vc = self.vrd_c(bw, d, as_);
        let (asw_s, smax) = match self.familia {
            // REBAP art. 94: o espaçamento máximo aperta com o esforço transverso
            Familia::RsaRebap => (((vsd - vc) / (0.9 * d * self.fyd)).max(0.001 * bw), {
                let v = self.vrd_max(bw, d);
                if vsd <= v / 6.0 { (0.9 * d).min(0.30) } else if vsd <= v * 2.0 / 3.0 { (0.5 * d).min(0.25) } else { (0.3 * d).min(0.20) } }),
            // bielas a 45 graus (conservativo); os estribos resistem a todo o esforço se Vsd > VRd,c
            Familia::Eurocodigo => ((if vsd > vc { vsd / (0.9 * d * self.fyd) } else { 0.0 }).max(0.0008 * bw), 0.75 * d),
        };
        ((asw / asw_s).min(smax) / 0.025).floor() * 0.025
    }
    pub fn cintas(&self, lado: f64, fi: u32) -> f64 {
        let s = match self.familia { Familia::RsaRebap => (0.012 * fi as f64).min(lado).min(0.30), Familia::Eurocodigo => (0.020 * fi as f64).min(lado).min(0.40) };
        (s / 0.025 + 1e-9).floor() * 0.025
    }
    pub fn as_min_pilar(&self, ac: f64, nsd: f64) -> f64 {
        match self.familia { Familia::RsaRebap => 0.006 * ac, Familia::Eurocodigo => (0.10 * nsd / self.fyd).max(0.002 * ac) }
    }
}
