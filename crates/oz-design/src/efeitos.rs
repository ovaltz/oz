//! Efeitos ao vivo (os do VectorCraft, como no menu Efeito do Illustrator): nomes em português,
//! favoritos e o editor de parâmetros que se monta pelo tipo de cada valor.

use serde_json::Value;

/// Os mais usados, no topo do "+ Efeito": (id do motor, nome).
pub const FAVORITOS: [(&str, &str); 10] = [
    ("stylize.dropShadow", "Sombra projetada"),
    ("stylize.outerGlow", "Brilho externo"),
    ("stylize.innerGlow", "Brilho interno"),
    ("blur.gaussian", "Desfoque gaussiano"),
    ("stylize.feather", "Bordas suaves"),
    ("stylize.roundCorners", "Arredondar cantos"),
    ("distort.roughen", "Áspero"),
    ("distort.zigZag", "Zigue-zague"),
    ("warp.arc", "Deformar em arco"),
    ("threeD.extrude", "3D: extrusão e chanfro"),
];

/// Nome em português de um efeito (o do motor, sem as reticências, quando não há tradução).
pub fn nome(id: &str, rotulo_motor: &str) -> String {
    if let Some((_, n)) = FAVORITOS.iter().find(|(i, _)| *i == id) {
        return n.to_string();
    }
    let pt = match id {
        "threeD.revolve" => "3D: revolução",
        "threeD.inflate" => "3D: inflar",
        "threeD.rotate" => "3D: girar",
        "convertToShape.rectangle" => "Virar retângulo",
        "convertToShape.roundedRectangle" => "Virar retângulo arredondado",
        "convertToShape.ellipse" => "Virar elipse",
        "distort.freeDistort" => "Distorção livre",
        "distort.puckerBloat" => "Franzir e inchar",
        "distort.transform" => "Transformar (cópias)",
        "distort.tweak" => "Ajustar pontos",
        "distort.twist" => "Torcer",
        "path.offsetPath" => "Deslocar contorno",
        "path.outlineObject" => "Contornar objeto",
        "path.outlineStroke" => "Contorno vira forma",
        "stylize.scribble" => "Rabisco",
        "blur.radial" => "Desfoque radial",
        "blur.smart" => "Desfoque inteligente",
        "warp.arcLower" => "Deformar: arco embaixo",
        "warp.arcUpper" => "Deformar: arco em cima",
        "warp.arch" => "Deformar: arcada",
        "warp.bulge" => "Deformar: bojo",
        "warp.shellLower" => "Deformar: concha embaixo",
        "warp.shellUpper" => "Deformar: concha em cima",
        "warp.flag" => "Deformar: bandeira",
        "warp.wave" => "Deformar: onda",
        "warp.fish" => "Deformar: peixe",
        "warp.rise" => "Deformar: subir",
        "warp.fisheye" => "Deformar: olho de peixe",
        "warp.inflate" => "Deformar: inflar",
        "warp.squeeze" => "Deformar: apertar",
        "warp.twist" => "Deformar: torcer",
        _ => "",
    };
    if pt.is_empty() { rotulo_motor.trim_end_matches('…').to_string() } else { pt.to_string() }
}

/// Nome em português do grupo do menu de efeitos do motor.
pub fn grupo(menu: &str) -> &str {
    match menu {
        "3D and Materials" => "3D",
        "Convert to Shape" => "Converter em forma",
        "Distort & Transform" => "Distorcer e transformar",
        "Path" => "Caminho",
        "Stylize" => "Estilizar",
        "Blur" => "Desfoque",
        "Warp" => "Deformar",
        "Artistic" => "Artístico",
        "Brush Strokes" => "Pinceladas",
        "Distort" => "Distorcer (pixels)",
        "Sharpen" => "Nitidez",
        "Sketch" => "Esboço",
        "Pixelate" => "Pixelizar",
        "Texture" => "Textura",
        "Video" => "Vídeo",
        "Adjust" | "Adjustments" | "Color Adjustments" => "Ajustes de cor",
        "Pathfinder" => "Combinar formas (ao vivo)",
        "Effect" => "Outros",
        outro => outro,
    }
}

/// Nome em português de um parâmetro.
pub fn parametro(chave: &str) -> String {
    let pt = match chave {
        "opacity" => "Opacidade",
        "x" => "Deslocamento X",
        "y" => "Deslocamento Y",
        "blur" => "Desfoque",
        "color" => "Cor",
        "darkness" => "Escuridão",
        "mode" => "Mesclagem",
        "shade" => "Sombra com",
        "radius" => "Raio",
        "source" => "Origem",
        "size" => "Tamanho",
        "detail" => "Detalhe",
        "points" => "Pontos",
        "relative" => "Relativo",
        "seed" => "Variação",
        "ridges" => "Ondas",
        "angle" => "Ângulo",
        "amount" => "Intensidade",
        "bend" => "Curvatura",
        "horizontal" => "Distorção horizontal",
        "vertical" => "Distorção vertical",
        "orientation" => "Direção",
        "offset" => "Distância",
        "joins" => "Cantos",
        "miterLimit" => "Limite do canto",
        "depth" => "Profundidade",
        "width" => "Largura",
        "height" => "Altura",
        "spacing" => "Espaçamento",
        "strokeWidth" => "Espessura",
        "copies" => "Cópias",
        "rotate" => "Rotação",
        "scaleH" => "Escala horizontal",
        "scaleV" => "Escala vertical",
        "moveH" => "Mover na horizontal",
        "moveV" => "Mover na vertical",
        _ => "",
    };
    if pt.is_empty() { chave.to_string() } else { pt.to_string() }
}

/// Escolhas conhecidas de um parâmetro de texto: (valor do motor, nome).
pub fn opcoes(chave: &str) -> Option<&'static [(&'static str, &'static str)]> {
    Some(match chave {
        "mode" => &[
            ("normal", "Normal"),
            ("multiply", "Multiplicação"),
            ("screen", "Tela"),
            ("overlay", "Sobrepor"),
            ("darken", "Escurecer"),
            ("lighten", "Clarear"),
            ("softLight", "Luz indireta"),
            ("hardLight", "Luz direta"),
            ("difference", "Diferença"),
        ],
        "shade" => &[("color", "Cor"), ("darkness", "Escurecer o objeto")],
        "source" => &[("edge", "Borda"), ("center", "Centro")],
        "points" => &[("smooth", "Suaves"), ("corner", "Cantos")],
        "orientation" => &[("horizontal", "Horizontal"), ("vertical", "Vertical")],
        "joins" => &[("miter", "Vivos"), ("round", "Redondos"), ("bevel", "Chanfrados")],
        _ => return None,
    })
}

/// Um efeito aplicado no objeto.
#[derive(Clone, Debug, PartialEq)]
pub struct Efeito {
    pub id: String,
    pub parametros: Value,
    pub visivel: bool,
}

/// Faixa razoável para arrastar um número.
pub fn faixa(chave: &str) -> std::ops::RangeInclusive<f64> {
    match chave {
        "opacity" | "darkness" => 0.0..=100.0,
        "blur" | "radius" | "size" | "detail" | "spacing" | "strokeWidth" | "depth" => 0.0..=1000.0,
        "ridges" | "copies" => 0.0..=100.0,
        _ => -10000.0..=10000.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nomes_em_portugues() {
        assert_eq!(nome("stylize.dropShadow", "Drop Shadow…"), "Sombra projetada");
        assert_eq!(nome("warp.flag", "Flag…"), "Deformar: bandeira");
        assert_eq!(nome("artistic.cutout", "Cutout…"), "Cutout", "sem tradução: o nome do motor, sem reticências");
        assert_eq!(parametro("opacity"), "Opacidade");
        assert_eq!(grupo("Stylize"), "Estilizar");
        assert!(opcoes("mode").unwrap().iter().any(|(v, _)| *v == "multiply"));
    }
}
