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
struct TableRow {
    label: &'static str,
    basic: Option<&'static str>,
    basic_check: bool,
    pro_check: bool,
    tag: Option<&'static str>,
}
struct TableSection {
    title: &'static str,
    rows: &'static [TableRow],
}
const TABLE_SECTIONS: &[TableSection] = &[
    TableSection {
        title: "Características básicas",
        rows: &[
            TableRow { label: "Personalizaciones ilimitadas", basic: Some("2 horas por día"), basic_check: false, pro_check: true, tag: None },
            TableRow { label: "Más de 3500 juegos con más de 35 000 mods", basic: None, basic_check: true, pro_check: true, tag: None },
            TableRow { label: "Controles interactivos", basic: None, basic_check: false, pro_check: true, tag: None },
            TableRow { label: "Más de 340 mapas", basic: None, basic_check: false, pro_check: true, tag: None },
            TableRow { label: "Seguimiento de ubicación en vivo en más de 60 juegos", basic: None, basic_check: true, pro_check: true, tag: None },
            TableRow { label: "Recorte de vídeo en más de 100 juegos", basic: None, basic_check: true, pro_check: true, tag: Some("NUEVO") },
        ],
    },
    TableSection {
        title: "Recompensas exclusivas",
        rows: &[
            TableRow { label: "Discord Nitro", basic: Some("1 mes gratis"), basic_check: false, pro_check: true, tag: Some("NUEVO") },
        ],
    },
    TableSection {
        title: "Juega de manera más inteligente",
        rows: &[
            TableRow { label: "Superposición en el juego", basic: None, basic_check: true, pro_check: true, tag: None },
            TableRow { label: "Mods guardados", basic: None, basic_check: false, pro_check: true, tag: Some("POPULAR") },
            TableRow { label: "Aplicación Remote móvil", basic: None, basic_check: false, pro_check: true, tag: None },
            TableRow { label: "Mods anclados", basic: None, basic_check: false, pro_check: true, tag: None },
            TableRow { label: "Controles de mod precisos", basic: None, basic_check: false, pro_check: true, tag: None },
        ],
    },
    TableSection {
        title: "Domina los desafíos",
        rows: &[
            TableRow { label: "Teletransportación con 1 clic en más de 50 juegos", basic: None, basic_check: true, pro_check: true, tag: None },
            TableRow { label: "Guía del juego", basic: None, basic_check: true, pro_check: true, tag: None },
            TableRow { label: "Votar por juegos", basic: None, basic_check: false, pro_check: true, tag: None },
        ],
    },
    TableSection {
        title: "Sin distracciones",
        rows: &[
            TableRow { label: "Temas personalizados", basic: None, basic_check: false, pro_check: true, tag: None },
            TableRow { label: "Sin anuncios", basic: None, basic_check: false, pro_check: true, tag: None },
            TableRow { label: "Soporte prioritario", basic: None, basic_check: false, pro_check: true, tag: None },
            TableRow { label: "Rol especial en Discord", basic: None, basic_check: false, pro_check: true, tag: None },
        ],
    },
];
const TABLE_ROWS_H: f32 = 28.0;
const TABLE_SECTION_HEADER_H: f32 = 26.0;
const TABLE_SECTION_GAP: f32 = 12.0;
fn table_content_height() -> f32 {
    let mut h = 0.0_f32;
    for sec in TABLE_SECTIONS {
        h += TABLE_SECTION_HEADER_H + sec.rows.len() as f32 * TABLE_ROWS_H + TABLE_SECTION_GAP;
    }
    h
}
const TABLE_H: f32 = 1004.0;

const FAQS: &[(&str, &str)] = &[
    ("¿Qué es Crox PRO?", "Crox PRO es la suscripción premium de Crox (basada en Wand PRO). Desbloquea personalizaciones ilimitadas, mods guardados, sin anuncios, aplicación remota móvil, temas personalizados y soporte prioritario."),
    ("¿Dónde puedo suscribirme a Crox Pro?", "Desde la tarjeta PRO de esta página. En esta compilación local los botones «Empezar ahora» activan una demostración sin cobros ni suscripciones reales."),
    ("¿Qué son los Impulsos?", "Los Impulsos (Boosts) son votos que los usuarios PRO pueden dar a juegos de Pulse para influir en la hoja de ruta. Con la demo Pro recibes +5 Boosts."),
    ("¿Cómo funciona Crox Pro?", "Al activar Pro se desbloquean todas las funciones de la tabla comparativa. En esta build el estado Pro es una demo local guardada en tu configuración."),
    ("¿Crox Pro incluye Discord Nitro?", "Wand PRO incluye 1 mes de Discord Nitro gratis. Crox muestra la referencia, pero esta compilación local no puede canjear ni vincular Discord Nitro."),
    ("¿Puedo cancelar Crox Pro en cualquier momento?", "Sí. Puedes elegir «Elegir Básico» en la tarjeta Básico o desactivar la demo cuando quieras; no hay cargos reales."),
    ("¿Necesito PRO para usar Crox?", "No. El plan Básico es gratuito e incluye 2 horas de personalizaciones al día, mapas interactivos, recorte de vídeo, superposición nativa y guía del juego."),
];
const FAQ_HEADER_H: f32 = 92.0;
const FAQ_ITEM_H: f32 = 54.0;
const FAQ_ANSWER_H: f32 = 84.0;
const FAQ_H: f32 = FAQ_HEADER_H + FAQ_ITEMS_COUNT as f32 * (FAQ_ITEM_H + 8.0) + 20.0;
const FAQ_ITEMS_COUNT: usize = 7;
const FINAL_CTA_H: f32 = 280.0;
const STICKY_FOOTER_H: f32 = 74.0;

fn white(a: u8) -> Color32 { Color32::from_rgba_unmultiplied(255, 255, 255, a) }

fn lerp_rgba(a: [u8; 4], b: [u8; 4], t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(
        ch(a[0], b[0]),
        ch(a[1], b[1]),
        ch(a[2], b[2]),
        ch(a[3], b[3]),
    )
}

fn rounded_vertical_gradient(p: &Painter, rect: Rect, radius: f32, top: [u8; 4], bottom: [u8; 4]) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 { return; }
    let r = radius.clamp(0.0, rect.width().min(rect.height()) * 0.5);
    let segs = 12usize;
    let mut ring: Vec<Pos2> = Vec::with_capacity(4 * (segs + 1));
    let corners = [
        (Pos2::new(rect.right() - r, rect.top() + r), -std::f32::consts::FRAC_PI_2, 0.0),
        (Pos2::new(rect.right() - r, rect.bottom() - r), 0.0, std::f32::consts::FRAC_PI_2),
        (Pos2::new(rect.left() + r, rect.bottom() - r), std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
        (Pos2::new(rect.left() + r, rect.top() + r), std::f32::consts::PI, 3.0 * std::f32::consts::FRAC_PI_2),
    ];
    for (c, a0, a1) in corners {
        if r <= 0.5 {
            ring.push(c);
        } else {
            for i in 0..=segs {
                let a = a0 + (a1 - a0) * (i as f32 / segs as f32);
                ring.push(Pos2::new(c.x + a.cos() * r, c.y + a.sin() * r));
            }
        }
    }
    let mut mesh = egui::Mesh::default();
    let h = rect.height().max(1.0);
    let color_at = |pt: Pos2| lerp_rgba(top, bottom, (pt.y - rect.top()) / h);
    let center = rect.center();
    mesh.colored_vertex(center, color_at(center));
    for &pt in &ring {
        mesh.colored_vertex(pt, color_at(pt));
    }
    let n = ring.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    p.add(egui::Shape::mesh(mesh));
}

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
    p.text(Pos2::new(x, r.top() + 26.0), Align2::LEFT_TOP, "Votar por juegos", fid(19.5, FONT_BOLD), Color32::WHITE);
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
    let desc = "Administra tus mods, explora mapas y\nconsulta la Guía inteligente de juegos\ncon solo un toque en la aplicación\nmóvil de Crox (demo).";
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

struct PlansHits {
    basic_btn: Rect,
    pro_cta: Rect,
    monthly_link: Rect,
    yearly_link: Rect,
}

fn draw_plans(p: &Painter, art: &ArtCache, rect: Rect, w: f32, pro_active: bool, plan: &str) -> PlansHits {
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
    let basics = ["2 horas de personalizaciones por día", "Mapas interactivos", "Recorte de vídeo", "Superposición en el juego", "Guía del juego"];
    for (i, t) in basics.iter().enumerate() {
        let by = left.top() + 230.0 + i as f32 * 28.0;
        p.circle_filled(Pos2::new(left.left() + 46.0, by + 8.0), 7.0, Color32::from_rgb(44, 44, 47));
        p.text(Pos2::new(left.left() + 46.0, by + 7.0), Align2::CENTER_CENTER, "•", fid(12.0, FONT_BOLD), Color32::WHITE);
        p.text(Pos2::new(left.left() + 64.0, by), Align2::LEFT_TOP, *t, fid(13.4, FONT_SEMI), Color32::from_rgb(242, 242, 244));
    }
    let b_btn = Rect::from_min_size(Pos2::new(left.left() + 36.0, left.bottom() - 84.0), Vec2::new(cw - 72.0, 48.0));
    p.rect_filled(b_btn, 24.0, Color32::from_rgb(58, 58, 61));
    p.text(b_btn.center(), Align2::CENTER_CENTER, if pro_active { "Elegir Básico" } else { "Plan actual" }, fid(14.0, FONT_BOLD), if pro_active { Color32::WHITE } else { Color32::from_rgb(196, 196, 202) });
    // Pro (gradiente índigo unificado con alto contraste para texto blanco)
    rounded_vertical_gradient(p, right, 24.0, [68, 76, 172, 255], [38, 42, 116, 255]);
    p.rect(right, 24.0, Color32::from_rgba_unmultiplied(255, 255, 255, 0), Stroke::new(2.0_f32, white(90)), egui::StrokeKind::Inside);
    // Rocket glass art behind the right side.
    let rw = 152.0;
    img(p, art.wand_rocket.as_ref().map(|t| t.id()), Rect::from_min_size(Pos2::new(right.right() - rw - 8.0, right.top() + 46.0), Vec2::new(rw, rw * 1.02)), Color32::from_rgba_unmultiplied(255, 255, 255, 78));
    p.text(Pos2::new(right.left() + 34.0, right.top() + 44.0), Align2::LEFT_TOP, "CROX PRO", fid(31.0, FONT_EXTRA), Color32::WHITE);
    let is_monthly = plan == "monthly" && pro_active;
    // Mostrar SIEMPRE ambos precios ("USD 7.99/mes - O - USD 69.99/año"); el primero es el del plan seleccionado.
    let (price_big, price_sub, bill_note) = if is_monthly {
        ("USD 7.99/mes", "- O -  USD 69.99/año", "Facturado mensualmente")
    } else {
        ("USD 5.83/mes", "- O -  USD 69.99/año", "Facturado anualmente")
    };
    p.text(Pos2::new(right.left() + 34.0, right.top() + 96.0), Align2::LEFT_TOP, price_big, fid(27.0, FONT_BOLD), Color32::WHITE);
    p.text(Pos2::new(right.left() + 34.0, right.top() + 138.0), Align2::LEFT_TOP, price_sub, fid(14.5, FONT_BOLD), Color32::WHITE);
    p.text(Pos2::new(right.left() + 34.0, right.top() + 168.0), Align2::LEFT_TOP, bill_note, fid(10.5, FONT_SEMI), white(210));
    p.text(Pos2::new(right.left() + 34.0, right.top() + 206.0), Align2::LEFT_TOP, "Todo lo básico, más:", fid(12.8, FONT_BOLD), Color32::WHITE);
    let pro_feats = ["Personalizaciones ilimitadas", "Mods guardados", "Sin anuncios", "Aplicación Remote móvil", "Impulsar juegos", "Insignia PRO exclusiva", "Temas exclusivos", "Soporte prioritario"];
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
    let monthly_on = plan == "monthly" && pro_active;
    let yearly_on = plan == "yearly" && pro_active;
    p.text(m_rect.center(), Align2::CENTER_CENTER, if monthly_on { "● Mensual" } else { "○ Mensual" }, fid(10.5, FONT_SEMI), if monthly_on { Color32::WHITE } else { white(205) });
    p.text(y_rect.center(), Align2::CENTER_CENTER, if yearly_on { "● Anual" } else { "○ Anual" }, fid(10.5, FONT_SEMI), if yearly_on { Color32::WHITE } else { white(205) });
    // "POPULAR" badge on top centre of the Pro card.
    let badge = Rect::from_center_size(Pos2::new(right.center().x, right.top() - 2.0), Vec2::new(74.0, 20.0));
    p.rect_filled(badge, 6.0, Color32::from_rgb(230, 64, 166));
    p.text(badge.center(), Align2::CENTER_CENTER, "POPULAR", fid(9.2, FONT_BOLD), Color32::WHITE);
    p.text(Pos2::new(right.left() + cw * 0.5, y0 + ch + 26.0), Align2::CENTER_TOP, "Demostración local de Crox · precios de referencia, sin cobros ni suscripciones reales.", fid(11.0, FONT_SEMI), Color32::from_rgb(150, 153, 162));
    PlansHits { basic_btn: b_btn, pro_cta: p_btn, monthly_link: m_rect, yearly_link: y_rect }

}

fn draw_reviews(p: &Painter, rect: Rect, w: f32) {
    let bw = (w - 120.0).min(1110.0);
    let band = Rect::from_min_size(Pos2::new(rect.left() + (w - bw) * 0.5, rect.top() + 8.0), Vec2::new(bw, 456.0));
    // Single smooth unified green gradient across the entire rounded reviews card (no horizontal split).
    rounded_vertical_gradient(p, band, 24.0, [44, 134, 96, 255], [18, 78, 56, 255]);
    p.rect_stroke(band, 24.0, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(120, 220, 168, 44)), egui::StrokeKind::Inside);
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
        p.rect(cr, 16.0, Color32::from_rgba_unmultiplied(10, 26, 20, 196), Stroke::new(1.0_f32, white(20)), egui::StrokeKind::Inside);
        let body = p.layout((*text).to_owned(), fid(11.2, FONT_SEMI), Color32::WHITE, (cw - 40.0).max(80.0));
        p.galley(Pos2::new(cr.left() + 20.0, cr.top() + 14.0), body, Color32::WHITE);
        p.circle_filled(Pos2::new(cr.left() + 30.0, cr.bottom() - 20.0), 10.0, *color);
        p.text(Pos2::new(cr.left() + 30.0, cr.bottom() - 20.0), Align2::CENTER_CENTER, &name[..1], fid(10.0, FONT_BOLD), Color32::from_rgb(20, 20, 20));
        p.text(Pos2::new(cr.left() + 48.0, cr.bottom() - 30.0), Align2::LEFT_TOP, *name, fid(11.5, FONT_BOLD), Color32::WHITE);
        p.text(Pos2::new(cr.left() + 48.0, cr.bottom() - 14.0), Align2::LEFT_TOP, *date, fid(9.0, FONT_SEMI), white(170));
    }
    // Third review + Trustpilot tile.
    let c3 = Rect::from_min_size(Pos2::new(band.left() + 26.0, band.top() + 308.0), Vec2::new(cw, 120.0));
    p.rect(c3, 16.0, Color32::from_rgba_unmultiplied(10, 26, 20, 196), Stroke::new(1.0_f32, white(20)), egui::StrokeKind::Inside);
    let body3 = p.layout(reviews[2].0.to_owned(), fid(11.2, FONT_SEMI), Color32::WHITE, (cw - 40.0).max(80.0));
    p.galley(Pos2::new(c3.left() + 20.0, c3.top() + 14.0), body3, Color32::WHITE);
    p.circle_filled(Pos2::new(c3.left() + 30.0, c3.bottom() - 20.0), 10.0, reviews[2].3);
    p.text(Pos2::new(c3.left() + 30.0, c3.bottom() - 20.0), Align2::CENTER_CENTER, "S", fid(10.0, FONT_BOLD), Color32::from_rgb(20, 20, 20));
    p.text(Pos2::new(c3.left() + 48.0, c3.bottom() - 30.0), Align2::LEFT_TOP, reviews[2].1, fid(11.5, FONT_BOLD), Color32::WHITE);
    p.text(Pos2::new(c3.left() + 48.0, c3.bottom() - 14.0), Align2::LEFT_TOP, reviews[2].2, fid(9.0, FONT_SEMI), white(170));
    let tp = Rect::from_min_size(Pos2::new(band.left() + 26.0 + cw + 16.0, band.top() + 308.0), Vec2::new(cw, 120.0));
    p.rect(tp, 16.0, Color32::from_rgba_unmultiplied(12, 82, 58, 228), Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(70, 220, 180, 62)), egui::StrokeKind::Inside);
    p.text(Pos2::new(tp.left() + 20.0, tp.top() + 32.0), Align2::LEFT_TOP, "Trustpilot", fid(22.0, FONT_BOLD), Color32::WHITE);
    p.text(Pos2::new(tp.left() + 20.0, tp.top() + 68.0), Align2::LEFT_TOP, "38,324 opiniones · Excelente", fid(11.0, FONT_SEMI), Color32::WHITE);
    for i in 0..5 { let sq = Rect::from_min_size(Pos2::new(tp.left() + 20.0 + i as f32 * 26.0, tp.top() + 88.0), Vec2::new(22.0, 22.0)); p.rect_filled(sq, 2.0, Color32::from_rgb(0, 200, 170)); p.text(sq.center(), Align2::CENTER_CENTER, "★", fid(14.0, FONT_BOLD), Color32::WHITE); }
    p.text(Pos2::new(tp.left() + 164.0, tp.top() + 88.0), Align2::LEFT_TOP, "4.7/5", fid(16.0, FONT_BOLD), Color32::from_rgb(60, 225, 195));
}

fn draw_table_check(p: &Painter, c: Pos2, ink: Color32) {
    p.line_segment([Pos2::new(c.x - 4.2, c.y + 0.2), Pos2::new(c.x - 1.2, c.y + 3.2)], Stroke::new(1.8_f32, ink));
    p.line_segment([Pos2::new(c.x - 1.2, c.y + 3.2), Pos2::new(c.x + 4.4, c.y - 3.4)], Stroke::new(1.8_f32, ink));
}
fn draw_table_cross(p: &Painter, c: Pos2, ink: Color32) {
    p.line_segment([Pos2::new(c.x - 3.2, c.y - 3.2), Pos2::new(c.x + 3.2, c.y + 3.2)], Stroke::new(1.5_f32, ink));
    p.line_segment([Pos2::new(c.x + 3.2, c.y - 3.2), Pos2::new(c.x - 3.2, c.y + 3.2)], Stroke::new(1.5_f32, ink));
}

fn draw_table(p: &Painter, rect: Rect, w: f32) -> Rect {
    let cw = (w - 120.0).min(1110.0);
    let x0 = rect.left() + (w - cw) * 0.5;
    let y0 = rect.top() + 14.0;
    let basic_x = x0 + cw * 0.53;
    p.text(Pos2::new(basic_x, y0 + 20.0), Align2::CENTER_TOP, "Básico", fid(26.0, FONT_SEMI), Color32::WHITE);
    p.text(Pos2::new(basic_x, y0 + 56.0), Align2::CENTER_TOP, "Gratis", fid(13.0, FONT_BOLD), Color32::WHITE);
    let pro_x = x0 + cw * 0.60;
    let pro_w = cw * 0.35;
    let content_h = table_content_height();
    let pro_rect = Rect::from_min_size(Pos2::new(pro_x, y0), Vec2::new(pro_w, 154.0 + content_h - 24.0));
    p.rect_filled(pro_rect, 20.0, Color32::from_rgb(249, 249, 252));
    let tag = Rect::from_center_size(Pos2::new(pro_rect.center().x, pro_rect.top()), Vec2::new(68.0, 18.0));
    p.rect_filled(tag, 5.0, Color32::from_rgb(230, 64, 166));
    p.text(tag.center(), Align2::CENTER_CENTER, "POPULAR", fid(8.4, FONT_BOLD), Color32::WHITE);
    p.text(Pos2::new(pro_rect.center().x, pro_rect.top() + 24.0), Align2::CENTER_TOP, "PRO", fid(27.0, FONT_SEMI), Color32::from_rgb(22, 22, 25));
    p.text(Pos2::new(pro_rect.center().x, pro_rect.top() + 62.0), Align2::CENTER_TOP, "USD 5.83/mes", fid(20.0, FONT_BOLD), Color32::from_rgb(22, 22, 25));
    p.text(Pos2::new(pro_rect.center().x, pro_rect.top() + 92.0), Align2::CENTER_TOP, "Facturado anualmente", fid(10.0, FONT_SEMI), Color32::from_rgb(100, 102, 110));
    let label_x = x0 + cw * 0.06;
    let mut y = y0 + 152.0;
    for sec in TABLE_SECTIONS {
        p.text(Pos2::new(label_x, y), Align2::LEFT_TOP, sec.title, fid(13.4, FONT_BOLD), Color32::WHITE);
        y += TABLE_SECTION_HEADER_H;
        for row in sec.rows {
            let dc = Pos2::new(label_x + 4.5, y + 7.5);
            p.add(egui::Shape::convex_polygon(
                vec![
                    dc + Vec2::new(0.0, -4.0),
                    dc + Vec2::new(4.0, 0.0),
                    dc + Vec2::new(0.0, 4.0),
                    dc + Vec2::new(-4.0, 0.0),
                ],
                Color32::from_rgb(130, 210, 255),
                Stroke::NONE,
            ));
            let galley = p.layout_no_wrap(row.label.to_owned(), fid(12.4, FONT_BOLD), Color32::WHITE);
            let tw = galley.size().x;
            p.galley(Pos2::new(label_x + 15.0, y), galley, Color32::WHITE);
            if let Some(t) = row.tag {
                let tag_w = if t == "NUEVO" { 48.0 } else { 62.0 };
                let tr = Rect::from_min_size(Pos2::new(label_x + 15.0 + tw + 8.0, y - 1.0), Vec2::new(tag_w, 16.0));
                let bg = if t == "NUEVO" { Color32::from_rgb(40, 196, 206) } else { Color32::from_rgb(230, 64, 166) };
                p.rect_filled(tr, 4.0, bg);
                p.text(tr.center(), Align2::CENTER_CENTER, t, fid(7.6, FONT_BOLD), if t == "NUEVO" { Color32::from_rgb(8, 28, 32) } else { Color32::WHITE });
            }
            let row_cy = y + 8.0;
            if let Some(txt) = row.basic {
                p.text(Pos2::new(basic_x, row_cy), Align2::CENTER_CENTER, txt, fid(12.0, FONT_BOLD), Color32::WHITE);
            } else if row.basic_check {
                draw_table_check(p, Pos2::new(basic_x, row_cy), Color32::WHITE);
            } else {
                draw_table_cross(p, Pos2::new(basic_x, row_cy), Color32::from_rgb(130, 134, 146));
            }
            if row.pro_check {
                draw_table_check(p, Pos2::new(pro_rect.center().x, row_cy), Color32::from_rgb(80, 86, 104));
            } else {
                draw_table_cross(p, Pos2::new(pro_rect.center().x, row_cy), Color32::from_rgb(80, 86, 104));
            }
            y += TABLE_ROWS_H;
        }
        y += TABLE_SECTION_GAP;
    }
    let btn_w = 220.0;
    let cta = Rect::from_center_size(Pos2::new(x0 + cw * 0.5, y + 30.0), Vec2::new(btn_w, 44.0));
    glow(p, cta.center(), 34.0, Color32::from_rgb(120, 110, 255));
    p.rect_filled(cta, 22.0, Color32::WHITE);
    p.text(cta.center(), Align2::CENTER_CENTER, "Empezar ahora  →", fid(13.6, FONT_BOLD), Color32::from_rgb(18, 18, 22));
    cta
}

fn draw_faq(p: &Painter, rect: Rect, w: f32, open: i32) -> Vec<Rect> {
    let cw = (w - 140.0).min(960.0);
    let x0 = rect.left() + (w - cw) * 0.5;
    let mut y = rect.top() + 8.0;
    p.text(Pos2::new(x0, y), Align2::LEFT_TOP, "Preguntas frecuentes", fid(22.0, FONT_BOLD), Color32::WHITE);
    y += 44.0;
    let mut rects = Vec::with_capacity(FAQS.len());
    for (i, (q, ans)) in FAQS.iter().enumerate() {
        let is_open = open == i as i32;
        let item_h = FAQ_ITEM_H + if is_open { FAQ_ANSWER_H } else { 0.0 };
        let r = Rect::from_min_size(Pos2::new(x0, y), Vec2::new(cw, item_h));
        rects.push(Rect::from_min_size(Pos2::new(x0, y), Vec2::new(cw, FAQ_ITEM_H)));
        p.rect_filled(r, 14.0, Color32::from_rgb(24, 25, 31));
        p.rect_stroke(r, 14.0, Stroke::new(1.0_f32, white(18)), egui::StrokeKind::Inside);
        p.text(Pos2::new(x0 + 22.0, y + 18.0), Align2::LEFT_TOP, *q, fid(14.0, FONT_SEMI), Color32::WHITE);
        // Chevron vectorial (arriba si está abierto, abajo si está cerrado).
        let cx = x0 + cw - 28.0;
        let cy = y + 24.0;
        let dy = if is_open { -3.2_f32 } else { 3.2_f32 };
        p.line_segment([Pos2::new(cx - 5.0, cy - dy), Pos2::new(cx, cy + dy)], Stroke::new(1.7_f32, white(210)));
        p.line_segment([Pos2::new(cx, cy + dy), Pos2::new(cx + 5.0, cy - dy)], Stroke::new(1.7_f32, white(210)));
        if is_open {
            let galley = p.layout(ans.to_string(), fid(12.8, FONT_SEMI), Color32::from_rgb(196, 200, 210), cw - 44.0);
            p.galley(Pos2::new(x0 + 22.0, y + FAQ_ITEM_H - 4.0), galley, Color32::from_rgb(196, 200, 210));
        }
        y += item_h + 8.0;
    }
    rects
}

fn draw_final_cta(p: &Painter, rect: Rect, w: f32) -> Rect {
    let y = rect.top() + 34.0;
    p.text(Pos2::new(rect.center().x, y), Align2::CENTER_TOP, "¿A qué estás esperando?", fid(34.0, FONT_BOLD), Color32::WHITE);
    p.text(Pos2::new(rect.center().x, y + 58.0), Align2::CENTER_TOP, "Los planes comienzan desde solo USD 5.83/mes facturados anualmente. Cancela en cualquier momento.", fid(12.2, FONT_SEMI), Color32::from_rgb(170, 174, 186));
    let cta = Rect::from_center_size(Pos2::new(rect.center().x, y + 132.0), Vec2::new(212.0, 46.0));
    glow(p, cta.center(), 46.0, Color32::from_rgb(150, 110, 255));
    glow(p, cta.center() + Vec2::new(26.0, 0.0), 40.0, Color32::from_rgb(70, 230, 220));
    p.rect_filled(cta, 23.0, Color32::WHITE);
    p.text(cta.center(), Align2::CENTER_CENTER, "Empezar ahora  →", fid(13.8, FONT_BOLD), Color32::from_rgb(18, 18, 20));
    let _ = w;
    cta
}

fn draw_sticky(p: &Painter, footer_rect: Rect, art: &ArtCache, pro_active: bool) -> Rect {
    let fp = p.with_clip_rect(footer_rect);
    fp.rect_filled(footer_rect, 0.0, Color32::from_rgb(7, 7, 11));
    fp.line_segment([footer_rect.left_top(), footer_rect.right_top()], Stroke::new(1.0_f32, white(20)));
    let pill_w = 342.0_f32.min((footer_rect.width() - 32.0).max(240.0));
    let outer = Rect::from_center_size(footer_rect.center(), Vec2::new(pill_w, 52.0));
    glow(&fp, outer.center(), 56.0, Color32::from_rgb(160, 110, 255));
    fp.rect(outer, 26.0, Color32::from_rgba_unmultiplied(54, 54, 60, 244), Stroke::new(1.0_f32, white(40)), egui::StrokeKind::Inside);
    img(&fp, art.logo.as_ref().map(|t| t.id()), Rect::from_min_size(Pos2::new(outer.left() + 20.0, outer.center().y - 14.0), Vec2::new(102.0, 15.3)), Color32::WHITE);
    fp.text(Pos2::new(outer.left() + 22.0, outer.center().y + 4.0), Align2::LEFT_TOP, "PRO", fid(9.5, FONT_EXTRA), white(235));
    let btn_w = 172.0_f32.min((pill_w - 150.0).max(116.0));
    let btn = Rect::from_min_size(Pos2::new(outer.right() - btn_w - 10.0, outer.center().y - 18.0), Vec2::new(btn_w, 36.0));
    fp.rect_filled(btn, 18.0, Color32::WHITE);
    fp.text(btn.center(), Align2::CENTER_CENTER, if pro_active { "Pro activo ✓" } else { "Empezar ahora  →" }, fid(12.8, FONT_BOLD), Color32::from_rgb(18, 18, 22));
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
    table_cta: Rect,
    final_cta: Rect,
    faq_items: Vec<Rect>,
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
    let faq_id = egui::Id::new("crox_pro_faq_open");
    let mut faq_open: i32 = ctx.data(|d| d.get_temp::<i32>(faq_id)).unwrap_or(-1);
    let faq_h = FAQ_H + if faq_open >= 0 { FAQ_ANSWER_H } else { 0.0 };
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
        let off_id = egui::Id::new("crox_pro_scroll_offset");
        let off_hint = if qa_scroll > 0.0 { qa_scroll } else { ui.ctx().data(|d| d.get_temp::<f32>(off_id)).unwrap_or(0.0) };
        let show_sticky = off_hint > 240.0;
        let scroll_h = if show_sticky { (h - STICKY_FOOTER_H).max(120.0) } else { h };
        let scroll_rect = Rect::from_min_size(screen.min, Vec2::new(w, scroll_h));
        let mut scroll = egui::ScrollArea::vertical().id_salt("crox_pro_wand_scroll").max_height(scroll_h).max_width(w).auto_shrink([false, false]);
        if qa_scroll > 0.0 { scroll = scroll.vertical_scroll_offset(qa_scroll); }
        let _inner = scroll.show(ui, |ui| {
            let compact = w < 900.0;
            let (hero, _) = ui.allocate_exact_size(Vec2::new(w, HERO_H), Sense::hover());
            scroll_offset.set((screen.top() - hero.top()).max(0.0));
            draw_hero(&ui.painter_at(hero), art, hero, w, compact);
            let hero_cta = Rect::from_center_size(Pos2::new(hero.center().x, hero.top() + if compact { 278.0 + 104.0 } else { 344.0 + 112.0 } + 22.0), Vec2::new(190.0, 44.0));
            let (cards, _) = ui.allocate_exact_size(Vec2::new(w, CARDS_H), Sense::hover());
            draw_cards(&ui.painter_at(cards), art, cards, w);
            let (plans, _) = ui.allocate_exact_size(Vec2::new(w, PLANS_H), Sense::hover());
            let plan_hits = draw_plans(&ui.painter_at(plans), art, plans, w, pro_active, &plan);
            let (reviews, _) = ui.allocate_exact_size(Vec2::new(w, REVIEWS_H), Sense::hover());
            draw_reviews(&ui.painter_at(reviews), reviews, w);
            let (table, _) = ui.allocate_exact_size(Vec2::new(w, TABLE_H), Sense::hover());
            let table_cta = draw_table(&ui.painter_at(table), table, w);
            let (faq, _) = ui.allocate_exact_size(Vec2::new(w, faq_h), Sense::hover());
            let faq_items = draw_faq(&ui.painter_at(faq), faq, w, faq_open);
            let (final_rect, _) = ui.allocate_exact_size(Vec2::new(w, FINAL_CTA_H), Sense::hover());
            let final_cta = draw_final_cta(&ui.painter_at(final_rect), final_rect, w);
            ui.add_space(72.0);
            hits = Some(Hits {
                close: Rect::from_center_size(Pos2::new(screen.right() - 46.0, screen.top() + 40.0), Vec2::new(34.0, 34.0)),
                hero_cta,
                basic_btn: plan_hits.basic_btn,
                pro_cta: plan_hits.pro_cta,
                monthly_link: plan_hits.monthly_link,
                yearly_link: plan_hits.yearly_link,
                table_cta,
                final_cta,
                faq_items,
            });
            let _ = (hero, cards);
        });
        // Sticky CTA docks cleanly in a dedicated non-overlapping footer below the scroll area.
        let off = scroll_offset.get();
        ui.ctx().data_mut(|d| d.insert_temp(off_id, off));
        ui.ctx().data_mut(|d| d.insert_temp(faq_id, faq_open));
        let footer_rect = Rect::from_min_max(Pos2::new(screen.left(), screen.bottom() - STICKY_FOOTER_H), screen.max);
        let sticky = if show_sticky { Some(draw_sticky(ui.painter(), footer_rect, art, pro_active)) } else { None };
        let clicked = ui.ctx().input(|i| i.pointer.primary_clicked());
        let ptr = ui.ctx().pointer_latest_pos();
        let hover = |r: Rect| ptr.map(|p| r.contains(p)).unwrap_or(false);
        let in_scroll = ptr.map(|p| scroll_rect.contains(p)).unwrap_or(false);
        if let Some(hs) = hits.as_ref() {
            if clicked {
                if hover(hs.close) { action = Some("close"); }
                else if let Some(st) = sticky { if hover(st) { action = Some(if pro_active { "stay" } else { "yearly" }); } }
                if action.is_none() && in_scroll {
                    if hover(hs.hero_cta) || hover(hs.table_cta) || hover(hs.final_cta) { action = Some(if pro_active { "stay" } else { "yearly" }); }
                    else if hover(hs.basic_btn) { if pro_active { action = Some("deactivate"); } }
                    else if hover(hs.pro_cta) { action = Some(if pro_active { "stay" } else { "yearly" }); }
                    else if let Some((idx, _)) = hs.faq_items.iter().enumerate().find(|(_, r)| hover(**r)) { faq_open = if faq_open == idx as i32 { -1 } else { idx as i32 }; }
                    else if hs.faq_items.iter().any(|r| hover(*r)) { /* consumido por el acordeón */ }
                    else if hover(hs.monthly_link) { action = Some("monthly"); }
                    else if hover(hs.yearly_link) { action = Some("yearly"); }
                }
            }
        }
        // Persistir el estado del acordeón DESPUÉS de procesar clics para que el siguiente frame lo lea.
        ui.ctx().data_mut(|d| d.insert_temp(faq_id, faq_open));
        // Close control pinned top-right (always above the scroll content).
        let cl = Rect::from_center_size(Pos2::new(screen.right() - 46.0, screen.top() + 40.0), Vec2::new(34.0, 34.0));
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
