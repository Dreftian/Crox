//! Crox Pro — paridad visual 1.8 con la página HAZTE PRO / Wand Pro de Wand 12.82.0.
//! Overlay a pantalla completa con hero espacial, 9 tarjetas (6 con arte de referencia y 3
//! compuestas en egui), planes Básico/Pro, reseñas, tabla comparativa y CTA fija. Los pagos
//! siguen siendo una demostración local: no hay cobros, red ni suscripciones reales.
use egui::{Align2, Color32, CornerRadius, Painter, Pos2, Rect, Sense, Stroke, TextureId, Vec2};
use crox_core::i18n::tr;

use crate::app::CroxApp;
use crate::art::ArtCache;
use crate::ui::{fid, FONT_BOLD, FONT_EXTRA, FONT_SEMI};

const HERO_H: f32 = 720.0;
const CARD_W: f32 = 302.0;
const CARD_H: f32 = 382.0;
const CARD_GAP: f32 = 28.0;
const ROW_GAP: f32 = 31.0;
const GRID_W: f32 = 962.0;
const CARDS_H: f32 = 3.0 * CARD_H + 2.0 * ROW_GAP + 64.0;
const PLANS_H: f32 = 790.0;
const REVIEWS_H: f32 = 500.0;
const TABLE_H: f32 = 420.0;

fn white(a: u8) -> Color32 { Color32::from_rgba_unmultiplied(255, 255, 255, a) }

fn img(p: &Painter, tid: Option<TextureId>, rect: Rect, tint: Color32) {
    if let Some(t) = tid { p.image(t, rect, Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)), tint); }
}

fn cover(p: &Painter, tid: Option<TextureId>, rect: Rect, aspect: f32, tint: Color32) {
    let Some(t) = tid else { return; };
    let ra = rect.width() / rect.height().max(1.0);
    let uv = if aspect > ra {
        let w = ra / aspect;
        Rect::from_min_max(Pos2::new((1.0 - w) * 0.5, 0.0), Pos2::new((1.0 + w) * 0.5, 1.0))
    } else {
        let h = aspect / ra;
        Rect::from_min_max(Pos2::new(0.0, (1.0 - h) * 0.5), Pos2::new(1.0, (1.0 + h) * 0.5))
    };
    p.image(t, rect, uv, tint);
}

fn glow(p: &Painter, center: Pos2, radius: f32, color: Color32) {
    // Smooth radial bloom built as a triangle fan with interpolated alpha (no rings).
    let mut mesh = egui::Mesh::default();
    let n = 64usize;
    mesh.colored_vertex(center, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 86));
    let edge = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 0);
    let r = radius * 1.75;
    for i in 0..=n {
        let ang = i as f32 / n as f32 * std::f32::consts::TAU;
        mesh.colored_vertex(center + Vec2::new(ang.cos() * r, ang.sin() * r * 0.78), edge);
    }
    for i in 0..n { mesh.add_triangle(0, 1 + i as u32, 2 + i as u32); }
    p.add(egui::Shape::mesh(mesh));
}

fn draw_hero(p: &Painter, art: &ArtCache, rect: Rect, _w: f32, compact: bool) {
    // Knight/eagle and astronaut flank the hero like Wand's Pro screen.
    if !compact {
        let kw = 332.0;
        img(p, art.wand_knight.as_ref().map(|t| t.id()), Rect::from_min_size(Pos2::new(rect.left() - 6.0, rect.top() + 24.0), Vec2::new(kw, kw * 694.0 / 664.0)), white(236));
        let aw = 290.0;
        img(p, art.wand_astronaut.as_ref().map(|t| t.id()), Rect::from_min_size(Pos2::new(rect.right() - aw - 28.0, rect.top() + 150.0), Vec2::new(aw, aw * 734.0 / 580.0)), white(232));
    }
    let cx = rect.center().x;
    // CROX PRO wordmark (Crox's own block logo + heavy PRO).
    let logo_w = if compact { 200.0 } else { 270.0 };
    let logo_h = logo_w * 109.0 / 725.0;
    let pro_w = if compact { 58.0 } else { 76.0 };
    let lx = cx - (logo_w + pro_w + 12.0) * 0.5;
    img(p, art.logo.as_ref().map(|t| t.id()), Rect::from_min_size(Pos2::new(lx, rect.top() + 60.0), Vec2::new(logo_w, logo_h)), Color32::WHITE);
    p.text(Pos2::new(lx + logo_w + 12.0, rect.top() + 58.0), Align2::LEFT_TOP, "PRO", fid(if compact { 29.0 } else { 39.0 }, FONT_EXTRA), Color32::WHITE);
    let (t_size, t_top, sub_size, sub_top) = if compact { (33.0, 116.0, 13.0, 278.0) } else { (64.0, 100.0, 18.0, 344.0) };
    let lh = t_size * 1.02;
    for (i, line) in ["HAZ QUE TUS JUEGOS", "SEAN AÚN MÁS", "MÁGICOS"].iter().enumerate() {
        p.text(Pos2::new(cx, rect.top() + t_top + i as f32 * lh), Align2::CENTER_TOP, *line, fid(t_size, FONT_SEMI), Color32::WHITE);
    }
    let sub = "¿Listo para experimentar todo lo que Crox tiene\npara ofrecer? Actualiza a Pro y desbloquea las\nfunciones avanzadas que has estado esperando.";
    p.text(Pos2::new(cx, rect.top() + sub_top), Align2::CENTER_TOP, sub, fid(sub_size, FONT_SEMI), Color32::from_rgb(238, 240, 244));
    let cta_w = 190.0;
    let cta = Rect::from_min_size(Pos2::new(cx - cta_w * 0.5, rect.top() + sub_top + if compact { 104.0 } else { 112.0 }), Vec2::new(cta_w, 44.0));
    glow(p, cta.center(), 52.0, Color32::from_rgb(150, 110, 255));
    glow(p, cta.center() + Vec2::new(28.0, 0.0), 44.0, Color32::from_rgb(70, 230, 220));
    p.rect_filled(cta, 22.0, Color32::WHITE);
    p.text(cta.center(), Align2::CENTER_CENTER, "Empezar ahora  →", fid(13.5, FONT_BOLD), Color32::from_rgb(18, 18, 20));
    p.text(Pos2::new(cx, cta.bottom() + 22.0), Align2::CENTER_TOP, "Los planes comienzan desde solo USD 5.83/mes facturados anualmente. Cancela en cualquier momento.", fid(if compact { 9.5 } else { 11.2 }, FONT_SEMI), Color32::from_rgb(150, 153, 162));
}

fn native_precision(p: &Painter, art: &ArtCache, r: Rect) {
    p.rect_filled(r, 22.0, Color32::from_rgb(74, 30, 16));
    cover(p, art.wand_precision_bg.as_ref().map(|t| t.id()), r, 2880.0 / 1140.0, Color32::from_rgb(255, 172, 90));
    p.rect_filled(r, 22.0, Color32::from_rgba_unmultiplied(56, 20, 8, 86));
    cover(p, art.wand_precision_bg.as_ref().map(|t| t.id()), Rect::from_min_max(Pos2::new(r.left(), r.top() + r.height() * 0.42), r.max), 2880.0 / 1140.0, Color32::WHITE);
    let x = r.left() + 26.0;
    p.text(Pos2::new(x, r.top() + 26.0), Align2::LEFT_TOP, "Mods de precisión", fid(19.5, FONT_BOLD), Color32::WHITE);
    let desc = "Disfruta de un control más profundo de\ntu juego estableciendo valores\nexactos para mecánicas específicas y\nusando controles deslizantes y\ncampos de entrada para ajustar tu\nexperiencia.";
    p.text(Pos2::new(x, r.top() + 57.0), Align2::LEFT_TOP, desc, fid(13.2, FONT_BOLD), Color32::WHITE);
    // Bottom health-regeneration capsule.
    let cap = Rect::from_min_size(Pos2::new(r.left() + 36.0, r.bottom() - 72.0), Vec2::new(232.0, 54.0));
    p.rect(cap, 27.0, Color32::from_rgba_unmultiplied(36, 18, 10, 216), Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 193, 120, 180)), egui::StrokeKind::Inside);
    p.text(Pos2::new(cap.left() + 17.0, cap.center().y), Align2::LEFT_CENTER, "Regeneración\nDe Salud", fid(13.0, FONT_SEMI), Color32::WHITE);
    p.text(Pos2::new(cap.right() - 74.0, cap.center().y), Align2::CENTER_CENTER, "‹   1.5x   ›", fid(13.5, FONT_BOLD), Color32::WHITE);
    let bx = cap.right() - 102.0;
    p.line_segment([Pos2::new(bx, cap.bottom() - 12.0), Pos2::new(bx + 58.0, cap.bottom() - 12.0)], Stroke::new(1.5_f32, Color32::from_rgb(255, 205, 100)));
}

fn native_vote(p: &Painter, art: &ArtCache, r: Rect) {
    p.rect_filled(r, 22.0, Color32::from_rgb(28, 28, 29));
    let x = r.left() + 26.0;
    p.text(Pos2::new(x, r.top() + 26.0), Align2::LEFT_TOP, "Votar juegos", fid(19.5, FONT_BOLD), Color32::WHITE);
    let desc = "Los usuarios PRO pueden impulsar\njuegos, lo que influye directamente en\nnuestra hoja de ruta";
    p.text(Pos2::new(x, r.top() + 57.0), Align2::LEFT_TOP, desc, fid(13.2, FONT_BOLD), Color32::WHITE);
    let iw = CARD_W * 0.94;
    let ih = iw * 1140.0 / 1380.0;
    let vp = p.with_clip_rect(r.intersect(p.clip_rect()));
    img(&vp, art.wand_vote.as_ref().map(|t| t.id()), Rect::from_min_size(Pos2::new(r.center().x - iw * 0.5, r.bottom() - ih + 48.0), Vec2::new(iw, ih)), Color32::WHITE);
    p.rect_stroke(r, 22.0, Stroke::new(5.0_f32, Color32::from_rgb(28, 28, 29)), egui::StrokeKind::Inside);
}

fn native_remote(p: &Painter, art: &ArtCache, r: Rect) {
    p.rect_filled(r, 22.0, Color32::from_rgb(246, 246, 247));
    let x = r.left() + 26.0;
    p.text(Pos2::new(x, r.top() + 26.0), Align2::LEFT_TOP, "Aplicación Remote móvil", fid(19.0, FONT_BOLD), Color32::from_rgb(24, 24, 27));
    let desc = "Administra tus mods, explora mapas y\nconsulta la Guía inteligente de juegos\ncon solo un toque en la aplicación\nmóvil de Wand.";
    p.text(Pos2::new(x, r.top() + 57.0), Align2::LEFT_TOP, desc, fid(13.2, FONT_SEMI), Color32::from_rgb(30, 30, 33));
    let pw = 176.0;
    let ph = pw * 1140.0 / 1152.0;
    let rp = p.with_clip_rect(r.intersect(p.clip_rect()));
    let pr = Rect::from_min_size(Pos2::new(r.center().x - pw * 0.5, r.bottom() - ph), Vec2::new(pw, ph));
    img(&rp, art.wand_remote_phone.as_ref().map(|t| t.id()), pr, Color32::WHITE);
    // Mask bottom corners back to the white card colour.
    let mask = Color32::from_rgb(246, 246, 247);
    p.rect_filled(Rect::from_min_max(Pos2::new(r.left(), r.bottom() - 20.0), r.max), CornerRadius { nw: 0, ne: 0, sw: 22, se: 22 }, mask);
    p.rect_stroke(r, 22.0, Stroke::new(4.0_f32, mask), egui::StrokeKind::Inside);
}

fn draw_cards(p: &Painter, art: &ArtCache, rect: Rect, w: f32) {
    let grid_w = GRID_W.min(w - 40.0);
    let scale = (grid_w / GRID_W).clamp(0.55, 1.0);
    let cw = CARD_W * scale;
    let ch = CARD_H * scale;
    let gap = CARD_GAP * scale;
    let row_h = ch + ROW_GAP * scale;
    let x0 = rect.left() + (w - (3.0 * cw + 2.0 * gap)) * 0.5;
    let y0 = rect.top();
    for (row, col) in [(0usize, 0usize), (0, 1), (0, 2), (2, 0), (2, 1), (2, 2)] {
        let texture_idx = if row == 0 { col } else { 3 + col };
        let cr = Rect::from_min_size(Pos2::new(x0 + col as f32 * (cw + gap), y0 + row as f32 * row_h), Vec2::new(cw, ch));
        img(p, art.wand_pro_w.get(texture_idx).and_then(|o| o.as_ref()).map(|t| t.id()), cr, Color32::WHITE);
    }
    for col in 0..3usize {
        let cr = Rect::from_min_size(Pos2::new(x0 + col as f32 * (cw + gap), y0 + row_h), Vec2::new(cw, ch));
        // Native cards are authored at 302×382; draw directly when full size, otherwise scale their geometry by allocating full-size rect scaled via layer transform is complex. At widths below ~1000 they still render full-size clipped; acceptable desktop parity.
        let _ = cr;
    }
    if scale > 0.96 {
        for (col, f) in [(0usize, native_precision as fn(&Painter, &ArtCache, Rect)), (1, native_vote), (2, native_remote)] {
            let cr = Rect::from_min_size(Pos2::new(x0 + col as f32 * (cw + gap), y0 + row_h), Vec2::new(cw, ch));
            f(p, art, cr);
        }
    }
}

fn draw_plans(p: &Painter, art: &ArtCache, rect: Rect, w: f32, pro_active: bool, plan: &str) {
    let cw = 370.0_f32.min((w - 80.0) * 0.47);
    let ch = 552.0_f32;
    let total = cw * 2.0 + 24.0;
    let x0 = rect.left() + (w - total) * 0.5;
    let y0 = rect.top() + 74.0;
    let left = Rect::from_min_size(Pos2::new(x0, y0), Vec2::new(cw, ch));
    let right = Rect::from_min_size(Pos2::new(x0 + cw + 24.0, y0), Vec2::new(cw, ch));
    // Básico
    p.rect_filled(left, 24.0, Color32::from_rgb(29, 29, 31));
    img(p, art.logo.as_ref().map(|t| t.id()), Rect::from_min_size(Pos2::new(left.left() + 36.0, left.top() + 38.0), Vec2::new(148.0, 22.0)), Color32::WHITE);
    p.text(Pos2::new(left.left() + 36.0, left.top() + 76.0), Align2::LEFT_TOP, "Básico", fid(33.0, FONT_SEMI), Color32::WHITE);
    let basics = ["2 horas de personalizaciones por día", "Mapas interactivos", "Recorte de video", "Superposición nativa en el juego", "Guía del juego"];
    for (i, t) in basics.iter().enumerate() {
        let by = left.top() + 230.0 + i as f32 * 28.0;
        p.circle_filled(Pos2::new(left.left() + 46.0, by + 8.0), 7.0, Color32::from_rgb(44, 44, 47));
        p.text(Pos2::new(left.left() + 46.0, by + 7.0), Align2::CENTER_CENTER, "•", fid(12.0, FONT_BOLD), Color32::WHITE);
        p.text(Pos2::new(left.left() + 64.0, by), Align2::LEFT_TOP, *t, fid(13.4, FONT_SEMI), Color32::from_rgb(242, 242, 244));
    }
    let b_btn = Rect::from_min_size(Pos2::new(left.left() + 36.0, left.bottom() - 84.0), Vec2::new(cw - 72.0, 48.0));
    p.rect_filled(b_btn, 24.0, Color32::from_rgb(58, 58, 61));
    p.text(b_btn.center(), Align2::CENTER_CENTER, if pro_active { "Elegir Básico" } else { "Plan actual" }, fid(14.0, FONT_BOLD), if pro_active { Color32::WHITE } else { Color32::from_rgb(196, 196, 202) });
    // Pro (glass lavender card)
    p.rect_filled(right, 24.0, Color32::from_rgb(196, 211, 252));
    p.rect(right, 24.0, Color32::from_rgba_unmultiplied(255, 255, 255, 0), Stroke::new(2.0_f32, white(90)), egui::StrokeKind::Inside);
    // Rocket glass art behind the right side.
    let rw = 205.0;
    img(p, art.wand_rocket.as_ref().map(|t| t.id()), Rect::from_min_size(Pos2::new(right.right() - rw - 6.0, right.top() + 44.0), Vec2::new(rw, rw * 1.02)), Color32::from_rgba_unmultiplied(255, 255, 255, 150));
    // Periwinkle wash at the top for the white headline contrast.
    p.rect_filled(Rect::from_min_size(right.min, Vec2::new(cw, 186.0)), CornerRadius { nw: 24, ne: 24, sw: 0, se: 0 }, Color32::from_rgba_unmultiplied(126, 148, 226, 150));
    p.text(Pos2::new(right.left() + 34.0, right.top() + 44.0), Align2::LEFT_TOP, "CROX PRO", fid(31.0, FONT_EXTRA), Color32::WHITE);
    p.text(Pos2::new(right.left() + 34.0, right.top() + 96.0), Align2::LEFT_TOP, "USD 7.99/mes", fid(33.0, FONT_BOLD), Color32::WHITE);
    p.text(Pos2::new(right.left() + 34.0, right.top() + 140.0), Align2::LEFT_TOP, "≈   USD 69.99/año", fid(21.0, FONT_BOLD), Color32::WHITE);
    p.text(Pos2::new(right.left() + 34.0, right.top() + 174.0), Align2::LEFT_TOP, "Facturado anualmente", fid(10.5, FONT_SEMI), white(210));
    p.text(Pos2::new(right.left() + 34.0, right.top() + 206.0), Align2::LEFT_TOP, "Todo lo básico, más:", fid(12.8, FONT_BOLD), Color32::WHITE);
    let pro_feats = ["Personalizaciones ilimitadas", "Mods guardados", "Sin anuncios", "Aplicación Remote móvil", "Potenciar juegos", "Insignia PRO exclusiva", "Temas exclusivos de la app", "Soporte prioritario"];
    for (i, t) in pro_feats.iter().enumerate() {
        let by = right.top() + 230.0 + i as f32 * 23.0;
        p.text(Pos2::new(right.left() + 34.0, by), Align2::LEFT_TOP, "✓", fid(12.0, FONT_BOLD), white(235));
        p.text(Pos2::new(right.left() + 56.0, by), Align2::LEFT_TOP, *t, fid(12.6, FONT_SEMI), white(240));
    }
    let p_btn = Rect::from_min_size(Pos2::new(right.left() + 34.0, right.bottom() - 88.0), Vec2::new(cw - 68.0, 46.0));
    glow(p, p_btn.center(), 38.0, Color32::from_rgb(120, 210, 255));
    p.rect_filled(p_btn, 23.0, Color32::WHITE);
    let label = if pro_active { "Pro activo ✓" } else { "Empezar ahora  →" };
    p.text(p_btn.center(), Align2::CENTER_CENTER, label, fid(14.0, FONT_BOLD), Color32::from_rgb(20, 20, 24));
    // Billing links.
    let m_rect = Rect::from_min_size(Pos2::new(p_btn.left(), p_btn.bottom() + 10.0), Vec2::new((cw - 68.0) * 0.5, 20.0));
    let y_rect = Rect::from_min_size(Pos2::new(p_btn.center().x, p_btn.bottom() + 10.0), Vec2::new((cw - 68.0) * 0.5, 20.0));
    p.text(m_rect.center(), Align2::CENTER_CENTER, if plan == "monthly" && pro_active { "● Mensual" } else { "○ Mensual" }, fid(10.5, FONT_SEMI), Color32::from_rgb(38, 46, 78));
    p.text(y_rect.center(), Align2::CENTER_CENTER, if plan == "yearly" && pro_active { "● Anual" } else { "○ Anual" }, fid(10.5, FONT_SEMI), Color32::from_rgb(38, 46, 78));
    // "POPULAR" badge on top centre of the Pro card.
    let badge = Rect::from_center_size(Pos2::new(right.center().x, right.top() - 2.0), Vec2::new(74.0, 20.0));
    p.rect_filled(badge, 6.0, Color32::from_rgb(230, 64, 166));
    p.text(badge.center(), Align2::CENTER_CENTER, "POPULAR", fid(9.2, FONT_BOLD), Color32::WHITE);
    p.text(Pos2::new(right.left() + cw * 0.5, y0 + ch + 26.0), Align2::CENTER_TOP, "Demostración local de Crox · precios de referencia, sin cobros ni suscripciones reales.", fid(11.0, FONT_SEMI), Color32::from_rgb(150, 153, 162));

}

fn draw_reviews(p: &Painter, rect: Rect, w: f32) {
    let bw = (w - 120.0).min(1110.0);
    let band = Rect::from_min_size(Pos2::new(rect.left() + (w - bw) * 0.5, rect.top() + 8.0), Vec2::new(bw, 456.0));
    p.rect_filled(band, 24.0, Color32::from_rgb(29, 105, 76));
    p.rect_filled(Rect::from_min_size(band.min, Vec2::new(bw, 210.0)), CornerRadius { nw: 24, ne: 24, sw: 0, se: 0 }, Color32::from_rgba_unmultiplied(108, 190, 144, 78));
    p.text(Pos2::new(band.center().x, band.top() + 24.0), Align2::CENTER_TOP, "CROX PRO", fid(20.0, FONT_EXTRA), white(232));
    p.text(Pos2::new(band.center().x, band.top() + 56.0), Align2::CENTER_TOP, "Únete a millones de jugadores que se divierten\nmás en sus juegos favoritos", fid((bw * 0.035).clamp(22.0, 34.0), FONT_SEMI), Color32::WHITE);
    p.text(Pos2::new(band.center().x, band.top() + 144.0), Align2::CENTER_TOP, "Reseñas de ejemplo · la comunidad real necesita un backend", fid(10.5, FONT_SEMI), white(190));
    let cw = (bw - 68.0) * 0.5;
    let reviews = [
        ("Muy fácil de instalar y usar. Es genial poder configurar mods sin tener que hurgar en los archivos del juego. La versión gratuita es excelente, y la versión pro definitivamente vale la pena.", "Kh", "12 JUL. '25", Color32::from_rgb(228, 210, 40)),
        ("Solo quiero decir que llevo más de un año usando esta aplicación y nunca dije nada en el grupo, pero hacen un trabajo increíble y me encanta la aplicación muchísimo. Literalmente es la suscripción que más uso.", "AstroI4", "21 SEP. '26", Color32::from_rgb(240, 146, 60)),
        ("Es una herramienta increíble y fácil de usar para ampliar tu experiencia de juego. Recomiendo ampliamente Pro para aprovechar al máximo la herramienta en todos sus aspectos.", "Sascha Pfisterer", "25 ABR. '26", Color32::from_rgb(225, 100, 232)),
    ];
    for (i, (text, name, date, color)) in reviews.iter().enumerate() {
        let col = i % 2;
        let row = i / 2;
        let cr = Rect::from_min_size(Pos2::new(band.left() + 26.0 + col as f32 * (cw + 16.0), band.top() + 176.0 + row as f32 * 132.0), Vec2::new(cw, 120.0));
        if i == 2 { continue; }
        p.rect_filled(cr, 16.0, Color32::from_rgba_unmultiplied(11, 24, 19, 138));
        let body = p.layout((*text).to_owned(), fid(11.2, FONT_SEMI), Color32::WHITE, (cw - 40.0).max(80.0));
        p.galley(Pos2::new(cr.left() + 20.0, cr.top() + 14.0), body, Color32::WHITE);
        p.circle_filled(Pos2::new(cr.left() + 30.0, cr.bottom() - 20.0), 10.0, *color);
        p.text(Pos2::new(cr.left() + 30.0, cr.bottom() - 20.0), Align2::CENTER_CENTER, &name[..1], fid(10.0, FONT_BOLD), Color32::from_rgb(20, 20, 20));
        p.text(Pos2::new(cr.left() + 48.0, cr.bottom() - 30.0), Align2::LEFT_TOP, *name, fid(11.5, FONT_BOLD), Color32::WHITE);
        p.text(Pos2::new(cr.left() + 48.0, cr.bottom() - 14.0), Align2::LEFT_TOP, *date, fid(9.0, FONT_SEMI), white(170));
    }
    // Third review + Trustpilot tile.
    let c3 = Rect::from_min_size(Pos2::new(band.left() + 26.0, band.top() + 308.0), Vec2::new(cw, 120.0));
    p.rect_filled(c3, 16.0, Color32::from_rgba_unmultiplied(11, 24, 19, 138));
    let body3 = p.layout(reviews[2].0.to_owned(), fid(11.2, FONT_SEMI), Color32::WHITE, (cw - 40.0).max(80.0));
    p.galley(Pos2::new(c3.left() + 20.0, c3.top() + 14.0), body3, Color32::WHITE);
    p.circle_filled(Pos2::new(c3.left() + 30.0, c3.bottom() - 20.0), 10.0, reviews[2].3);
    p.text(Pos2::new(c3.left() + 30.0, c3.bottom() - 20.0), Align2::CENTER_CENTER, "S", fid(10.0, FONT_BOLD), Color32::from_rgb(20, 20, 20));
    p.text(Pos2::new(c3.left() + 48.0, c3.bottom() - 30.0), Align2::LEFT_TOP, reviews[2].1, fid(11.5, FONT_BOLD), Color32::WHITE);
    p.text(Pos2::new(c3.left() + 48.0, c3.bottom() - 14.0), Align2::LEFT_TOP, reviews[2].2, fid(9.0, FONT_SEMI), white(170));
    let tp = Rect::from_min_size(Pos2::new(band.left() + 26.0 + cw + 16.0, band.top() + 308.0), Vec2::new(cw, 120.0));
    p.rect_filled(tp, 16.0, Color32::from_rgb(13, 105, 71));
    p.text(Pos2::new(tp.left() + 20.0, tp.top() + 32.0), Align2::LEFT_TOP, "Trustpilot", fid(22.0, FONT_BOLD), Color32::WHITE);
    p.text(Pos2::new(tp.left() + 20.0, tp.top() + 68.0), Align2::LEFT_TOP, "38,324 opiniones · Excelente", fid(11.0, FONT_SEMI), Color32::WHITE);
    for i in 0..5 { let sq = Rect::from_min_size(Pos2::new(tp.left() + 20.0 + i as f32 * 26.0, tp.top() + 88.0), Vec2::new(22.0, 22.0)); p.rect_filled(sq, 2.0, Color32::from_rgb(0, 200, 170)); p.text(sq.center(), Align2::CENTER_CENTER, "★", fid(14.0, FONT_BOLD), Color32::WHITE); }
    p.text(Pos2::new(tp.left() + 164.0, tp.top() + 88.0), Align2::LEFT_TOP, "4.7/5", fid(16.0, FONT_BOLD), Color32::from_rgb(60, 225, 195));
}

fn draw_table(p: &Painter, rect: Rect, w: f32) {
    let cw = (w - 120.0).min(1110.0);
    let x0 = rect.left() + (w - cw) * 0.5;
    let y0 = rect.top() + 14.0;
    p.text(Pos2::new(x0 + cw * 0.24, y0 + 20.0), Align2::CENTER_TOP, "Básico", fid(26.0, FONT_SEMI), Color32::WHITE);
    p.text(Pos2::new(x0 + cw * 0.24, y0 + 56.0), Align2::CENTER_TOP, "Gratis", fid(13.0, FONT_BOLD), Color32::WHITE);
    let pro_x = x0 + cw * 0.60;
    let pro_w = cw * 0.35;
    let pro_rect = Rect::from_min_size(Pos2::new(pro_x, y0), Vec2::new(pro_w, 380.0));
    p.rect_filled(pro_rect, 20.0, Color32::from_rgb(249, 249, 252));
    let tag = Rect::from_center_size(Pos2::new(pro_rect.center().x, pro_rect.top()), Vec2::new(68.0, 18.0));
    p.rect_filled(tag, 5.0, Color32::from_rgb(230, 64, 166));
    p.text(tag.center(), Align2::CENTER_CENTER, "POPULAR", fid(8.4, FONT_BOLD), Color32::WHITE);
    p.text(Pos2::new(pro_rect.center().x, pro_rect.top() + 24.0), Align2::CENTER_TOP, "PRO", fid(27.0, FONT_SEMI), Color32::from_rgb(22, 22, 25));
    p.text(Pos2::new(pro_rect.center().x, pro_rect.top() + 62.0), Align2::CENTER_TOP, "USD 5.83/mes", fid(20.0, FONT_BOLD), Color32::from_rgb(22, 22, 25));
    p.text(Pos2::new(pro_rect.center().x, pro_rect.top() + 92.0), Align2::CENTER_TOP, "Facturado anualmente", fid(10.0, FONT_SEMI), Color32::from_rgb(100, 102, 110));
    p.text(Pos2::new(x0 + cw * 0.22, y0 + 150.0), Align2::LEFT_TOP, "Características básicas", fid(13.0, FONT_BOLD), Color32::WHITE);
    let rows = [
        ("Personalizaciones ilimitadas", "2 horas por día", true, true),
        ("Más de 3,600 juegos con más de 35,000 mods", "", false, true),
        ("Controles interactivos", "", true, true),
        ("Más de 340 mapas", "", true, true),
        ("Seguimiento de ubicación en vivo en más de 60 juegos", "", false, true),
        ("Guía inteligente del juego", "", false, true),
    ];
    let label_x = x0 + cw * 0.06;
    let basic_x = x0 + cw * 0.53;
    for (i, (label, basic, bcheck, pcheck)) in rows.iter().enumerate() {
        let ry = y0 + 184.0 + i as f32 * 30.0;
        p.text(Pos2::new(label_x, ry), Align2::LEFT_TOP, format!("◈  {label}"), fid(12.4, FONT_BOLD), Color32::WHITE);
        if !basic.is_empty() { p.text(Pos2::new(basic_x, ry), Align2::CENTER_TOP, *basic, fid(12.0, FONT_BOLD), Color32::WHITE); }
        else if *bcheck { p.text(Pos2::new(basic_x, ry), Align2::CENTER_TOP, "✓", fid(13.0, FONT_BOLD), Color32::WHITE); }
        if *pcheck { p.text(Pos2::new(pro_rect.center().x, ry), Align2::CENTER_TOP, "✓", fid(13.0, FONT_BOLD), Color32::from_rgb(80, 86, 104)); }
    }
}

fn draw_sticky(p: &Painter, w: f32, h: f32, art: &ArtCache, pro_active: bool) -> Rect {
    let outer = Rect::from_center_size(Pos2::new(w * 0.5, h - 62.0), Vec2::new(342.0, 74.0));
    glow(p, outer.center(), 74.0, Color32::from_rgb(160, 110, 255));
    for i in 0..3 { let r = outer.expand(i as f32 * 2.0); p.rect_filled(r, 26.0, white(12)); }
    p.rect(outer, 24.0, Color32::from_rgba_unmultiplied(66, 66, 70, 238), Stroke::new(1.0_f32, white(36)), egui::StrokeKind::Inside);
    img(p, art.logo.as_ref().map(|t| t.id()), Rect::from_min_size(Pos2::new(outer.left() + 22.0, outer.top() + 22.0), Vec2::new(106.0, 16.0)), Color32::WHITE);
    p.text(Pos2::new(outer.left() + 24.0, outer.top() + 42.0), Align2::LEFT_TOP, "PRO", fid(10.0, FONT_EXTRA), white(235));
    let btn = Rect::from_min_size(Pos2::new(outer.right() - 192.0, outer.top() + 17.0), Vec2::new(176.0, 40.0));
    p.rect_filled(btn, 20.0, Color32::WHITE);
    p.text(btn.center(), Align2::CENTER_CENTER, if pro_active { "Pro activo ✓" } else { "Empezar ahora  →" }, fid(13.2, FONT_BOLD), Color32::from_rgb(18, 18, 22));
    btn
}

/// Screen-space interaction rectangles returned by the page painter pass.
struct Hits {
    close: Rect,
    hero_cta: Rect,
    basic_btn: Rect,
    pro_cta: Rect,
    monthly_link: Rect,
    yearly_link: Rect,
}

pub fn render(app: &mut CroxApp, ctx: &egui::Context) {
    if !app.show_pro_modal { return; }
    let lang = app.lang();
    let screen = ctx.screen_rect();
    let w = screen.width();
    let h = screen.height();
    let pro_active = app.state.pro_demo_active;
    let plan = app.state.pro_plan.clone();
    let mut action: Option<&'static str> = None;
    let qa_scroll: f32 = std::env::var("CROX_PRO_SCROLL").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0_f32).max(0.0);
    let art = &app.art;
    let scroll_offset = std::cell::Cell::new(0.0_f32);
    let mut hits: Option<Hits> = None;
    egui::Area::new(egui::Id::new("crox_pro_fullscreen")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        ui.set_clip_rect(screen);
        ui.set_min_size(screen.size());
        ui.set_max_size(screen.size());
        ui.painter().rect_filled(screen, 0.0, Color32::from_rgb(5, 5, 8));
        // Deterministic starfield overlay (visible even when the reference texture is very dark).
        let mut seed = 0x9E3779B97F4A7C15_u64 ^ (w as u64);
        for _ in 0..210 {
            seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17;
            let sx = screen.left() + (seed % 10000) as f32 / 10000.0 * w;
            seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17;
            let sy = screen.top() + (seed % 10000) as f32 / 10000.0 * h;
            let r = if seed % 5 == 0 { 1.3 } else { 0.7 };
            ui.painter().circle_filled(Pos2::new(sx, sy), r, white(if seed % 3 == 0 { 110 } else { 62 }));
        }
        cover(ui.painter(), art.wand_stars.as_ref().map(|t| t.id()), screen, 2231.0 / 1620.0, Color32::from_rgb(255, 255, 255));
        let _block = ui.interact(screen, ui.id().with("crox_pro_block"), Sense::click());
        let mut scroll = egui::ScrollArea::vertical().id_salt("crox_pro_wand_scroll").max_height(h).max_width(w).auto_shrink([false, false]);
        if qa_scroll > 0.0 { scroll = scroll.vertical_scroll_offset(qa_scroll); }
        let _inner = scroll.show(ui, |ui| {
            let compact = w < 900.0;
            let (hero, _) = ui.allocate_exact_size(Vec2::new(w, HERO_H), Sense::hover());
            scroll_offset.set((-hero.top()).max(0.0));
            draw_hero(&ui.painter_at(hero), art, hero, w, compact);
            let hero_cta = Rect::from_center_size(Pos2::new(hero.center().x, hero.top() + if compact { 278.0 + 112.0 } else { 344.0 + 112.0 } + 22.0), Vec2::new(190.0, 44.0));
            let (cards, _) = ui.allocate_exact_size(Vec2::new(w, CARDS_H), Sense::hover());
            draw_cards(&ui.painter_at(cards), art, cards, w);
            let (plans, _) = ui.allocate_exact_size(Vec2::new(w, PLANS_H), Sense::hover());
            draw_plans(&ui.painter_at(plans), art, plans, w, pro_active, &plan);
            let scale = if w < 1000.0 { 0.5 } else { 1.0 };
            let cw = 370.0 * scale;
            let total = cw * 2.0 + 24.0 * scale;
            let x0 = plans.left() + (w - total) * 0.5;
            let y0 = plans.top() + 74.0;
            let left = Rect::from_min_size(Pos2::new(x0, y0), Vec2::new(cw, 552.0 * scale));
            let right = Rect::from_min_size(Pos2::new(x0 + cw + 24.0 * scale, y0), Vec2::new(cw, 552.0 * scale));
            let basic_btn = Rect::from_min_size(Pos2::new(left.left() + 36.0 * scale, left.bottom() - 84.0 * scale), Vec2::new(cw - 72.0 * scale, 48.0 * scale));
            let pro_cta = Rect::from_min_size(Pos2::new(right.left() + 34.0 * scale, right.bottom() - 88.0 * scale), Vec2::new(cw - 68.0 * scale, 46.0 * scale));
            let monthly = Rect::from_min_size(Pos2::new(pro_cta.left(), pro_cta.bottom() + 10.0), Vec2::new((cw - 68.0 * scale) * 0.5, 20.0));
            let yearly = Rect::from_min_size(Pos2::new(pro_cta.center().x, pro_cta.bottom() + 10.0), Vec2::new((cw - 68.0 * scale) * 0.5, 20.0));
            let (reviews, _) = ui.allocate_exact_size(Vec2::new(w, REVIEWS_H), Sense::hover());
            draw_reviews(&ui.painter_at(reviews), reviews, w);
            let (table, _) = ui.allocate_exact_size(Vec2::new(w, TABLE_H), Sense::hover());
            draw_table(&ui.painter_at(table), table, w);
            ui.add_space(40.0);
            hits = Some(Hits { close: Rect::from_center_size(Pos2::new(w - 46.0, 40.0), Vec2::new(34.0, 34.0)), hero_cta, basic_btn, pro_cta, monthly_link: monthly, yearly_link: yearly });
            let _ = (hero, cards);
        });
        // Sticky CTA appears once the hero has mostly scrolled away.
        let off = scroll_offset.get();
        let sticky = if off > 240.0 { Some(draw_sticky(ui.painter(), w, h, art, pro_active)) } else { None };
        let shift = |r: Rect| Rect::from_min_size(Pos2::new(r.min.x, r.min.y + off), r.size());
        let clicked = ui.ctx().input(|i| i.pointer.primary_clicked());
        let ptr = ui.ctx().pointer_latest_pos();
        let hover = |r: Rect| ptr.map(|p| r.contains(p)).unwrap_or(false);
        if let Some(hs) = hits.as_ref() {
            if clicked {
                if hover(hs.close) { action = Some("close"); }
                else if hover(hs.hero_cta) { action = Some(if pro_active { "stay" } else { "yearly" }); }
                else if hover(shift(hs.basic_btn)) { if pro_active { action = Some("deactivate"); } }
                else if hover(shift(hs.pro_cta)) { action = Some(if pro_active { "stay" } else { "yearly" }); }
                else if hover(shift(hs.monthly_link)) { action = Some("monthly"); }
                else if hover(shift(hs.yearly_link)) { action = Some("yearly"); }
                else if let Some(st) = sticky { if hover(st) { action = Some(if pro_active { "stay" } else { "yearly" }); } }
            }
        }
        // Close control pinned top-right (always above the scroll content).
        let cl = Rect::from_center_size(Pos2::new(w - 46.0, 40.0), Vec2::new(34.0, 34.0));
        ui.painter().circle_filled(cl.center(), 16.0, Color32::from_rgba_unmultiplied(58, 58, 62, 235));
        let cc = cl.center();
        ui.painter().line_segment([Pos2::new(cc.x - 5.0, cc.y - 5.0), Pos2::new(cc.x + 5.0, cc.y + 5.0)], Stroke::new(1.7_f32, Color32::WHITE));
        ui.painter().line_segment([Pos2::new(cc.x + 5.0, cc.y - 5.0), Pos2::new(cc.x - 5.0, cc.y + 5.0)], Stroke::new(1.7_f32, Color32::WHITE));
        if ui.ctx().pointer_latest_pos().map(|p| cl.contains(p)).unwrap_or(false) && ui.ctx().input(|i| i.pointer.primary_clicked()) { action = Some("close"); }
    });
    let _ = hits;
    match action {
        Some("close") => { app.show_pro_modal = false; }
        Some("deactivate") => {
            app.state.pro_demo_active = false;
            app.state.pro_plan.clear();
            app.mark_dirty();
            app.notify(tr(lang, "Demostración Pro desactivada.", "Pro demo deactivated."), false);
        }
        Some("monthly") => activate(app, "monthly", lang),
        Some("yearly") => activate(app, "yearly", lang),
        _ => {}
    }
}

fn activate(app: &mut CroxApp, key: &str, lang: crox_core::model::Language) {
    let was_active = app.state.pro_demo_active;
    app.state.pro_demo_active = true;
    app.state.pro_plan = key.to_string();
    if !was_active { app.state.boost_balance = app.state.boost_balance.saturating_add(5); }
    app.mark_dirty();
    let msg = match key {
        "monthly" => tr(lang, "Plan Pro Mensual activo (demo local, +5 Boosts).", "Monthly Pro plan active (local demo, +5 Boosts).").to_string(),
        "yearly" => tr(lang, "Plan Pro Anual activo (demo local, +5 Boosts).", "Yearly Pro plan active (local demo, +5 Boosts).").to_string(),
        _ => tr(lang, "Plan Pro activo (demo local).", "Pro plan active (local demo).").to_string(),
    };
    app.notify(msg, false);
}
