//! Converte os quadros dos motores em imagens que a tela mostra.
//! Os dois motores entregam RGBA linear pré-multiplicado; a tela quer sRGB de 8 bits.

use egui::ColorImage;
use filmcraft_color::linear_to_srgb_u8;
use filmcraft_engine::render::Image;
use filmcraft_frame::{PixelData, VideoFrame};

/// Quadro do vídeo completo (já opaco: o FilmCraft compõe sobre preto).
pub fn do_programa(img: &Image) -> ColorImage {
    ColorImage::from_rgba_unmultiplied([img.w, img.h], &img.over_black_rgba8())
}

/// Quadro de um motion sozinho, sobre o xadrez que indica transparência.
pub fn do_motion_sobre_xadrez(f: &VideoFrame) -> ColorImage {
    let (w, h) = (f.width as usize, f.height as usize);
    let PixelData::RgbaF32(px) = &f.data else { return ColorImage::filled([w.max(1), h.max(1)], egui::Color32::BLACK) };
    let mut out = Vec::with_capacity(w * h * 4);
    let casa = (h / 24).max(4);
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            // xadrez em linear: #1C1C1C e #151515 do protótipo
            let fundo = if ((x / casa) + (y / casa)) % 2 == 0 { 0.0116 } else { 0.0075 };
            let a = px[i + 3];
            for c in 0..3 {
                out.push(linear_to_srgb_u8(px[i + c] + fundo * (1.0 - a)));
            }
            out.push(255);
        }
    }
    ColorImage::from_rgba_unmultiplied([w, h], &out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motion_transparente_mostra_o_xadrez_e_opaco_mostra_a_cor() {
        // 2×1: um pixel transparente, um branco opaco
        let f = VideoFrame::rgba_f32(2, 1, vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]);
        let img = do_motion_sobre_xadrez(&f);
        assert_eq!(img.size, [2, 1]);
        let [t, b] = [img.pixels[0], img.pixels[1]];
        assert!(t.r() > 0 && t.r() < 40, "xadrez escuro: {t:?}");
        assert_eq!((b.r(), b.g(), b.b()), (255, 255, 255));
    }
}
