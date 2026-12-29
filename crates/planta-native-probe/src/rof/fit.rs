//! Retain a QuickLZ-1 prefix, terminating with literals. No change to ROF
//! group offsets. A partial last match keeps the same dictionary key.
use super::*;
pub(super) fn fit(src: &[u8], data: &[u8], budget: usize) -> Option<Vec<u8>> {
    if src.len() + 15 >= budget || src.first()? & 15 != 7 || data.len() > 8 * MIB {
        return None;
    }
    let mut pos = 9;
    let mut i = 0;
    while i < data.len() {
        let control = pos;
        let word = u32at(src, pos).ok()?;
        pos += 4;
        for bit in 0..31 {
            if i == data.len() {
                break;
            }
            let is_match = word & (1 << bit) != 0;
            let (size, len) = if is_match {
                let n = (*src.get(pos)? & 15) as usize;
                if n == 0 {
                    (3, *src.get(pos + 2)? as usize)
                } else {
                    (2, n + 2)
                }
            } else {
                (1, 1)
            };
            if len == 0 || i + len > data.len() {
                return None;
            }
            let suffix = |n: usize| {
                let remaining = data.len() - i - n;
                let lit = 31 - bit - usize::from(n > 0);
                pos + match n {
                    0 => 0,
                    1..=17 => 2,
                    _ => 3,
                } + remaining
                    + 4 * remaining.saturating_sub(lit).div_ceil(31)
            };
            if suffix(0) < budget.saturating_sub(15) {
                return None;
            }
            if suffix(len) > budget && is_match {
                pos += size;
                i += len;
                continue;
            }
            if is_match {
                for n in (0..=len).filter(|&x| x == 0 || x >= 3) {
                    let total = suffix(n);
                    if total > budget || total + 15 < budget {
                        continue;
                    }
                    let mut out = src.get(..pos)?.to_vec();
                    let ctrl = (word & ((1 << bit) - 1)) | (1 << 31) | (usize::from(n > 0) << bit);
                    out[control..control + 4].copy_from_slice(&(ctrl as u32).to_le_bytes());
                    if n != 0 {
                        out.push((src[pos] & 0xf0) | if n <= 17 { n as u8 - 2 } else { 0 });
                        out.push(src[pos + 1]);
                        if n > 17 {
                            out.push(n as u8)
                        }
                    }
                    let mut used = bit + usize::from(n > 0);
                    for &v in &data[i + n..] {
                        if used == 31 {
                            out.extend(0x80000000u32.to_le_bytes());
                            used = 0
                        }
                        out.push(v);
                        used += 1;
                    }
                    if out.len() != total {
                        return None;
                    }
                    out[1..5].copy_from_slice(&(total as u32).to_le_bytes());
                    if chunk(&out, data.len()).ok()?.as_slice() == data {
                        return Some(out);
                    }
                    return None;
                }
            }
            pos += size;
            i += len;
        }
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tail() {
        let data = (0..10000).map(|i| (i % 41) as u8).collect::<Vec<_>>();
        let v = compress(&data, Lvl1);
        for k in [24, 360, 980, 1500] {
            let w = fit(&v, &data, v.len() + k).unwrap();
            assert_eq!(chunk(&w, data.len()).unwrap(), data);
            assert!((v.len() + k - 15..=v.len() + k).contains(&w.len()));
        }
    }
}
