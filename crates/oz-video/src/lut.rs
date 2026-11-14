//! LUT no formato .cube (Adobe/Resolve): leitura do arquivo (1D e 3D), aplicação numa cor e a
//! pasta de LUTs do usuário (%APPDATA%/oz-video/luts).
//!
//! O FilmCraft aplica a LUT no clipe (Lumetri ▸ Creative ▸ Look LUT, que vai junto na
//! exportação); este leitor serve para conferir o arquivo antes de carregar (mensagem clara em
//! vez de erro do motor) e para desenhar a miniatura de cada LUT da lista.

use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Lut {
    pub titulo: String,
    /// Tabela 1D (uma curva por canal), `tamanho_1d` entradas RGB.
    pub tabela_1d: Vec<[f32; 3]>,
    /// Cubo 3D, `tamanho_3d`³ entradas RGB, com o vermelho variando mais rápido (ordem do .cube).
    pub cubo: Vec<[f32; 3]>,
    pub tamanho_3d: usize,
    pub minimo: [f32; 3],
    pub maximo: [f32; 3],
}

/// Lê o texto de um .cube. Aceita LUT_1D_SIZE, LUT_3D_SIZE, DOMAIN_MIN/MAX, TITLE e comentários.
pub fn ler_cube(texto: &str) -> Result<Lut, String> {
    let mut lut = Lut { titulo: String::new(), tabela_1d: Vec::new(), cubo: Vec::new(), tamanho_3d: 0, minimo: [0.0; 3], maximo: [1.0; 3] };
    let (mut n1, mut n3) = (0usize, 0usize);
    let mut valores: Vec<[f32; 3]> = Vec::new();
    let tres = |partes: &[&str], linha: usize| -> Result<[f32; 3], String> {
        if partes.len() < 3 {
            return Err(format!("linha {linha}: esperava 3 números"));
        }
        let mut v = [0.0f32; 3];
        for k in 0..3 {
            v[k] = partes[k].parse::<f32>().map_err(|_| format!("linha {linha}: \"{}\" não é número", partes[k]))?;
            if !v[k].is_finite() {
                return Err(format!("linha {linha}: número inválido"));
            }
        }
        Ok(v)
    };
    for (i, bruta) in texto.lines().enumerate() {
        let linha = bruta.split('#').next().unwrap_or("").trim();
        if linha.is_empty() {
            continue;
        }
        let partes: Vec<&str> = linha.split_whitespace().collect();
        match partes[0].to_ascii_uppercase().as_str() {
            "TITLE" => lut.titulo = linha[5..].trim().trim_matches('"').to_string(),
            "LUT_1D_SIZE" => n1 = partes.get(1).and_then(|v| v.parse().ok()).filter(|n| (2..=65536).contains(n)).ok_or(format!("linha {}: LUT_1D_SIZE inválido", i + 1))?,
            "LUT_3D_SIZE" => n3 = partes.get(1).and_then(|v| v.parse().ok()).filter(|n| (2..=256).contains(n)).ok_or(format!("linha {}: LUT_3D_SIZE inválido", i + 1))?,
            "DOMAIN_MIN" => lut.minimo = tres(&partes[1..], i + 1)?,
            "DOMAIN_MAX" => lut.maximo = tres(&partes[1..], i + 1)?,
            "LUT_1D_INPUT_RANGE" | "LUT_3D_INPUT_RANGE" => {
                let a: f32 = partes.get(1).and_then(|v| v.parse().ok()).ok_or(format!("linha {}: faixa inválida", i + 1))?;
                let b: f32 = partes.get(2).and_then(|v| v.parse().ok()).ok_or(format!("linha {}: faixa inválida", i + 1))?;
                lut.minimo = [a; 3];
                lut.maximo = [b; 3];
            }
            p if p.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '.' || c == '+') => valores.push(tres(&partes, i + 1)?),
            // palavras-chave de outros programas: ignora
            _ => {}
        }
    }
    if n1 == 0 && n3 == 0 {
        return Err("o arquivo não diz o tamanho da LUT (LUT_3D_SIZE ou LUT_1D_SIZE)".into());
    }
    let esperado = n1 + n3 * n3 * n3;
    if valores.len() != esperado {
        return Err(format!("a LUT deveria ter {esperado} linhas de cor e tem {}", valores.len()));
    }
    if (0..3).any(|k| lut.maximo[k] <= lut.minimo[k]) {
        return Err("DOMAIN_MAX precisa ser maior que DOMAIN_MIN".into());
    }
    lut.tabela_1d = valores[..n1].to_vec();
    lut.cubo = valores[n1..].to_vec();
    lut.tamanho_3d = n3;
    Ok(lut)
}

pub fn ler_arquivo(caminho: &Path) -> Result<Lut, String> {
    let texto = std::fs::read_to_string(caminho).map_err(|e| format!("não deu para abrir: {e}"))?;
    ler_cube(&texto)
}

impl Lut {
    /// Aplica a LUT numa cor (0–1): 1D por canal (linear), depois 3D (trilinear).
    pub fn aplicar(&self, c: [f32; 3]) -> [f32; 3] {
        let mut v = [0.0f32; 3];
        for k in 0..3 {
            v[k] = ((c[k] - self.minimo[k]) / (self.maximo[k] - self.minimo[k])).clamp(0.0, 1.0);
        }
        if !self.tabela_1d.is_empty() {
            let n = self.tabela_1d.len();
            for k in 0..3 {
                let x = v[k] * (n - 1) as f32;
                let i = (x.floor() as usize).min(n - 2);
                let f = x - i as f32;
                v[k] = self.tabela_1d[i][k] * (1.0 - f) + self.tabela_1d[i + 1][k] * f;
            }
        }
        if self.tamanho_3d >= 2 {
            let n = self.tamanho_3d;
            let pos = |x: f32| {
                let x = x.clamp(0.0, 1.0) * (n - 1) as f32;
                let i = (x.floor() as usize).min(n - 2);
                (i, x - i as f32)
            };
            let ((r0, fr), (g0, fg), (b0, fb)) = (pos(v[0]), pos(v[1]), pos(v[2]));
            let at = |r: usize, g: usize, b: usize| self.cubo[r + g * n + b * n * n];
            let mut out = [0.0f32; 3];
            for k in 0..3 {
                let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
                let c00 = l(at(r0, g0, b0)[k], at(r0 + 1, g0, b0)[k], fr);
                let c10 = l(at(r0, g0 + 1, b0)[k], at(r0 + 1, g0 + 1, b0)[k], fr);
                let c01 = l(at(r0, g0, b0 + 1)[k], at(r0 + 1, g0, b0 + 1)[k], fr);
                let c11 = l(at(r0, g0 + 1, b0 + 1)[k], at(r0 + 1, g0 + 1, b0 + 1)[k], fr);
                out[k] = l(l(c00, c10, fg), l(c01, c11, fg), fb);
            }
            v = out;
        }
        v
    }
}

/// %APPDATA%/oz-video/luts (criada se não existir).
pub fn pasta_luts() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    let p = base.join("oz-video").join("luts");
    let _ = std::fs::create_dir_all(&p);
    Some(p)
}

/// Os .cube de uma pasta, em ordem de nome.
pub fn listar(pasta: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(pasta)
        .map(|it| it.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("cube"))).collect())
        .unwrap_or_default();
    v.sort();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identidade_3d(n: usize) -> String {
        let mut s = String::from("TITLE \"Identidade\"\n# comentário\nLUT_3D_SIZE ");
        s.push_str(&format!("{n}\n"));
        for b in 0..n {
            for g in 0..n {
                for r in 0..n {
                    let f = |x: usize| x as f32 / (n - 1) as f32;
                    s.push_str(&format!("{} {} {}\n", f(r), f(g), f(b)));
                }
            }
        }
        s
    }

    #[test]
    fn le_3d_e_identidade_nao_muda_a_cor() {
        let l = ler_cube(&identidade_3d(5)).unwrap();
        assert_eq!(l.titulo, "Identidade");
        assert_eq!(l.tamanho_3d, 5);
        for c in [[0.1, 0.5, 0.9], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [0.33, 0.66, 0.2]] {
            let o = l.aplicar(c);
            for k in 0..3 {
                assert!((o[k] - c[k]).abs() < 1e-5, "{c:?} -> {o:?}");
            }
        }
    }

    #[test]
    fn ordem_do_cubo_vermelho_mais_rapido() {
        // LUT 2³ que troca vermelho e azul
        let mut s = String::from("LUT_3D_SIZE 2\n");
        for b in 0..2 {
            for g in 0..2 {
                for r in 0..2 {
                    s.push_str(&format!("{b} {g} {r}\n"));
                }
            }
        }
        let l = ler_cube(&s).unwrap();
        assert_eq!(l.aplicar([1.0, 0.0, 0.0]), [0.0, 0.0, 1.0]);
        let o = l.aplicar([0.25, 0.5, 0.75]);
        assert!((o[0] - 0.75).abs() < 1e-5 && (o[2] - 0.25).abs() < 1e-5);
    }

    #[test]
    fn le_1d_e_dominio() {
        let s = "LUT_1D_SIZE 2\nDOMAIN_MIN 0 0 0\nDOMAIN_MAX 2 2 2\n1 1 1\n0 0 0\n";
        let l = ler_cube(s).unwrap();
        assert!(l.cubo.is_empty());
        // 1D invertida, domínio 0–2: 1.0 está no meio
        let o = l.aplicar([1.0, 0.0, 2.0]);
        assert!((o[0] - 0.5).abs() < 1e-5 && (o[1] - 1.0).abs() < 1e-5 && o[2].abs() < 1e-5);
    }

    #[test]
    fn erros_claros() {
        assert!(ler_cube("").unwrap_err().contains("tamanho"));
        assert!(ler_cube("LUT_3D_SIZE 2\n0 0 0\n").unwrap_err().contains("8"));
        assert!(ler_cube("LUT_3D_SIZE 2\n0 0 x\n").unwrap_err().contains("não é número"));
        assert!(ler_cube("LUT_3D_SIZE 1\n").is_err());
    }

    #[test]
    fn lista_so_cube() {
        let d = std::env::temp_dir().join(format!("oz-luts-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("b.cube"), identidade_3d(2)).unwrap();
        std::fs::write(d.join("a.CUBE"), identidade_3d(2)).unwrap();
        std::fs::write(d.join("x.txt"), "").unwrap();
        let v = listar(&d);
        assert_eq!(v.iter().map(|p| p.file_name().unwrap().to_string_lossy().to_string()).collect::<Vec<_>>(), ["a.CUBE", "b.cube"]);
        let _ = std::fs::remove_dir_all(&d);
    }
}
