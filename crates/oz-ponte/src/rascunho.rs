//! Modo rascunho da prévia (o "Draft" / "Fast Previews" do After): o visor desenha os motions
//! sem desfoque de movimento e sem os efeitos pesados (desfoque de lente, partículas, brilhos…),
//! para o play ficar leve. **Nunca** vale na exportação: enquanto uma exportação está andando o
//! rascunho fica desligado para todo mundo (o motion é a mesma fonte na prévia e na exportação).

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use effectcraft_project::Project as EcProject;

static PREVIA: AtomicBool = AtomicBool::new(false);

fn exportacoes() -> &'static Mutex<HashSet<u64>> {
    static E: OnceLock<Mutex<HashSet<u64>>> = OnceLock::new();
    E.get_or_init(Default::default)
}

/// Liga ou desliga o rascunho na prévia (o app chama a cada quadro com a escolha da pessoa).
pub fn definir_previa(ligado: bool) {
    PREVIA.store(ligado, Ordering::Relaxed);
}

pub fn previa_ligada() -> bool {
    PREVIA.load(Ordering::Relaxed)
}

/// Uma exportação começou: até ela acabar, nada sai em rascunho.
pub fn exportacao_comecou(job: u64) {
    exportacoes().lock().unwrap_or_else(|e| e.into_inner()).insert(job);
}

/// A exportação acabou (pronta, falhou ou cancelada).
pub fn exportacao_terminou(job: u64) {
    exportacoes().lock().unwrap_or_else(|e| e.into_inner()).remove(&job);
}

/// A exportação `job` ainda conta como andando.
pub fn exportando(job: u64) -> bool {
    exportacoes().lock().unwrap_or_else(|e| e.into_inner()).contains(&job)
}

fn alguma_exportacao() -> bool {
    !exportacoes().lock().unwrap_or_else(|e| e.into_inner()).is_empty()
}

/// A regra: rascunho só quando a pessoa pediu E não há exportação andando.
pub fn vale(previa: bool, exportando_algo: bool) -> bool {
    previa && !exportando_algo
}

/// O rascunho vale agora para os motions desenhados?
pub fn ativo() -> bool {
    vale(previa_ligada(), alguma_exportacao())
}

/// Efeitos que pesam muito para o play (pelo nome do After). Ficam desligados no rascunho.
pub const PESADOS: &[&str] = &[
    "Camera Lens Blur",
    "Compound Blur",
    "Glow",
    "Radial Blur",
    "CC Radial Fast Blur",
    "CC Particle World",
    "CC Particle Systems II",
    "Particle Playground",
    "Shatter",
    "Card Dance",
    "Echo",
    "Pixel Motion Blur",
    "CC Force Motion Blur",
];

/// O efeito `id` (do EffectCraft) é pesado?
pub fn eh_pesado(id: &str) -> bool {
    effectcraft_effects::find(id).is_some_and(|s| PESADOS.contains(&s.name))
}

/// Cópia do projeto para a prévia em rascunho: sem desfoque de movimento em nenhuma composição e
/// com os efeitos pesados desligados.
pub fn versao_rascunho(p: &EcProject) -> EcProject {
    let mut r = p.clone();
    let ids: Vec<_> = r.comps().map(|(id, _)| *id).collect();
    for id in ids {
        let Some(c) = r.comp_mut(id) else { continue };
        c.enable_motion_blur = false;
        for l in &mut c.layers {
            let Some(fx) = l.props.sub_mut("effects") else { continue };
            for n in &mut fx.children {
                if let Some(g) = n.as_group_mut() {
                    let id = match &g.kind {
                        effectcraft_project::props::GroupKind::Effect { effect } => effect.clone(),
                        _ => g.match_id.clone(),
                    };
                    if eh_pesado(&id) {
                        g.enabled = false;
                    }
                }
            }
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regra_rascunho_nunca_na_exportacao() {
        assert!(vale(true, false));
        assert!(!vale(true, true), "exportando: sai tudo em qualidade total");
        assert!(!vale(false, false));
        exportacao_comecou(987_654);
        assert!(exportando(987_654));
        assert!(!ativo(), "com exportação andando o rascunho não vale");
        exportacao_terminou(987_654);
        assert!(!exportando(987_654));
    }

    #[test]
    fn versao_rascunho_tira_desfoque_de_movimento_e_pesados() {
        let (mut p, comp) = crate::criar::motion_texto(320, 180, (30, 1), 1.0, "oz");
        let brilho = effectcraft_effects::all().into_iter().find(|s| s.name == "Glow").map(|s| s.id).expect("Glow existe");
        let leve = effectcraft_effects::all().into_iter().find(|s| s.name == "Tint").map(|s| s.id).expect("Tint existe");
        crate::efeitos::adicionar(&mut p, comp, 0, brilho).unwrap();
        crate::efeitos::adicionar(&mut p, comp, 0, leve).unwrap();
        p.comp_mut(comp).unwrap().enable_motion_blur = true;
        let r = versao_rascunho(&p);
        assert!(!r.comp(comp).unwrap().enable_motion_blur);
        assert!(p.comp(comp).unwrap().enable_motion_blur, "o original não muda");
        let mapa = crate::timeline_motion::MapaTempo { inicio_clipe: filmcraft_time::Tick(0), corte_inicio: filmcraft_time::Tick(0), duracao: filmcraft_time::Tick(effectcraft_time::TICKS_PER_SECOND) };
        let fx = crate::efeitos::listar(&r, comp, 0, &mapa, filmcraft_time::Tick(0));
        assert_eq!(fx.iter().map(|e| (e.nome_after.as_str(), e.ligado)).collect::<Vec<_>>(), vec![("Glow", false), ("Tint", true)]);
    }
}
