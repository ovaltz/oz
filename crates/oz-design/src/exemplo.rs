//! Documento de exemplo (Arquivo › Abrir exemplo): um cartaz 1080×1350 feito só com comandos do
//! motor, para experimentar as ferramentas sem começar do zero.

use serde_json::json;

use crate::documento::{Documento, Resultado};

pub fn cartaz() -> Resultado<Documento> {
    let mut d = Documento::novo("Exemplo", 1080.0, 1350.0)?;
    let forma = |d: &mut Documento, comando: &str, params: serde_json::Value, cor: &str, nome: &str| -> Resultado<()> {
        let id = d.executar(comando, params)?["id"].clone();
        d.executar("paint.setFill", json!({"color": cor, "ids": [id]}))?;
        d.executar("paint.setStroke", json!({"none": true, "ids": [id]}))?;
        d.executar("layer.setProps", json!({"ids": [id], "name": nome}))?;
        Ok(())
    };
    forma(&mut d, "shape.rectangle", json!({"x": 0, "y": 0, "width": 1080, "height": 1350}), "#111111", "Fundo")?;
    forma(&mut d, "shape.ellipse", json!({"x": 190, "y": 220, "width": 700, "height": 700}), "#ff3b30", "Sol")?;
    forma(&mut d, "shape.star", json!({"cx": 540, "cy": 570, "radius1": 210, "radius2": 90}), "#ffffff", "Estrela")?;
    forma(&mut d, "shape.rectangle", json!({"x": 90, "y": 1060, "width": 900, "height": 8}), "#ffffff", "Linha")?;
    let titulo = d.executar("text.create", json!({"x": 540, "y": 1190, "text": "OZ DESIGN", "size": 120, "color": "#ffffff", "justify": "center"}))?["id"].clone();
    d.executar("layer.setProps", json!({"ids": [titulo], "name": "Título"}))?;
    d.executar("select.none", json!({}))?;
    d.executar("edit.clearHistory", json!({}))?;
    d.marcar_salvo();
    Ok(d)
}

#[cfg(test)]
mod tests {
    #[test]
    fn exemplo_tem_as_camadas_com_nome() {
        let d = super::cartaz().unwrap();
        let nomes: Vec<_> = d.camadas()[0].filhos.iter().map(|n| n.rotulo()).collect();
        assert_eq!(nomes, ["Título", "Linha", "Estrela", "Sol", "Fundo"]);
        assert!(!d.sujo());
    }
}
