//! Read-only Graphisoft JSON Interface. Only the explicit local instance.
//! Exercise on a disposable open project. No network access in the writer.
use super::{input, R};
use serde_json::{json, Value};
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, TcpStream},
    path::Path,
    time::Duration,
};
fn call(port: u16, msg: Value) -> R<Value> {
    if !(19723..=19743).contains(&port) {
        return Err("Porta Archicad inválida".into());
    }
    let t = Duration::from_secs(12);
    let mut s = TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, port).into(), t)?;
    s.set_read_timeout(Some(t))?;
    s.set_write_timeout(Some(t))?;
    let body = serde_json::to_vec(&msg)?;
    write!(s,"POST / HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",body.len())?;
    s.write_all(&body)?;
    let mut raw = Vec::new();
    s.take(8 * 1024 * 1024 + 1).read_to_end(&mut raw)?;
    if raw.len() > 8 * 1024 * 1024 {
        return Err("Resposta excessiva".into());
    }
    let (header, b) = std::str::from_utf8(&raw)?
        .split_once("\r\n\r\n")
        .ok_or("Resposta HTTP incompleta")?;
    if header.split_whitespace().nth(1) != Some("200") {
        return Err("Erro HTTP Archicad".into());
    }
    let reply: Value = serde_json::from_str(b)?;
    if reply["succeeded"] != true {
        return Err("Comando Archicad recusado".into());
    }
    Ok(reply["result"].clone())
}
fn standard(g: &str) -> R<String> {
    if g.len() != 32 || !g.bytes().all(|v| v.is_ascii_hexdigit()) {
        return Err("GUID inválido".into());
    }
    let mut k = u128::from_str_radix(g, 16)?.to_be_bytes();
    k[..4].reverse();
    k[4..6].reverse();
    k[6..8].reverse();
    Ok(format!("{:032x}", u128::from_be_bytes(k)))
}
fn verify(r: &Value, mut request: impl FnMut(Value) -> R<Value>) -> R<Value> {
    if r["schema"] != "planta.wall-insert/1" {
        return Err("Recibo incompatível".into());
    }
    let id = standard(r["guid"].as_str().ok_or("Sem GUID")?)?;
    let info = request(json!({"command":"API.GetProductInfo"}))?;
    if info["version"] != 28 {
        return Err("Ensaio limitado à versão 28".into());
    }
    let list =
        request(json!({"command":"API.GetElementsByType","parameters":{"elementType":"Wall"}}))?;
    let items = list["elements"].as_array().ok_or("Sem lista de paredes")?;
    let found: Vec<_> = items
        .iter()
        .filter(|v| {
            v["elementId"]["guid"]
                .as_str()
                .is_some_and(|g| g.replace('-', "").eq_ignore_ascii_case(&id))
        })
        .collect();
    if found.len() != 1 {
        return Err("Parede não reconhecida uma única vez".into());
    }
    let res = request(json!({"command":"API.Get3DBoundingBoxes","parameters":{"elements":found}}))?;
    let bb = &res["boundingBoxes3D"][0]["boundingBox3D"];
    let mut spans = vec![];
    for a in ["x", "y", "z"] {
        let bound = |s: &str| bb[format!("{a}{s}")].as_f64().ok_or("Sem dimensão");
        let span = bound("Max")? - bound("Min")?;
        if span <= 0. {
            return Err("Extensão inválida".into());
        }
        spans.push(span);
    }
    let prism = &r["geometria_local"]["prismas"][0];
    let pts = prism["xy"]
        .as_array()
        .filter(|p| p.len() == 4)
        .ok_or("Sem prisma")?;
    let mut expected = vec![];
    for i in 0..2 {
        let mut v = pts
            .iter()
            .map(|p| p[i].as_f64().ok_or("Coordenada"))
            .collect::<Result<Vec<_>, _>>()?;
        v.sort_by(f64::total_cmp);
        expected.push(v[3] - v[0])
    }
    expected.push(prism["z"][1].as_f64().ok_or("Z")? - prism["z"][0].as_f64().ok_or("Z")?);
    let consistent = spans
        .iter()
        .zip(&expected)
        .all(|(x, y)| (x - y).abs() <= 0.001);
    Ok(
        json!({"produto":info,"guid_api":id,"paredes_visiveis_api":items.len(),"dimensoes_m":spans,"previstas_m":expected,"dimensoes_conferem_1mm":consistent,"edicao_e_reabertura":"nao_verificadas","ficheiro_activo_nao_autenticado":true}),
    )
}
pub fn check(p: &Path, port: u16) -> R<Value> {
    verify(&serde_json::from_slice(&input(p)?)?, |msg| call(port, msg))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mock_graphisoft() {
        let receipt = json!({"schema":"planta.wall-insert/1","guid":"26f051f381605681adcc82c16d3ea88b","geometria_local":{"prismas":[{"xy":[[0,0],[4,0],[4,0.2],[0,0.2]],"z":[0,3]}]}});
        let reply = |req: Value| {
            Ok(match req["command"].as_str().unwrap() {
                "API.GetProductInfo" => json!({"version":28}),
                "API.GetElementsByType" => {
                    json!({"elements":[{"elementId":{"guid":"F351F026-6081-8156-ADCC-82C16D3EA88B"}}]})
                }
                "API.Get3DBoundingBoxes" => {
                    json!({"boundingBoxes3D":[{"boundingBox3D":{"xMin":0,"xMax":4,"yMin":0,"yMax":0.2,"zMin":0,"zMax":3}}]})
                }
                _ => panic!(),
            })
        };
        assert_eq!(
            verify(&receipt, reply).unwrap()["dimensoes_conferem_1mm"],
            true
        );
        assert!(verify(&receipt, |_| Ok(json!({"version":29}))).is_err());
    }
}
