//! Original Crox Pro showcase page: cosmic hero, demo plans, real feature banners and an
//! honest list of local vs. demonstrative benefits. No network calls, purchases or Wand art.
use crox_core::i18n::tr;
use egui::{Align, Color32, CornerRadius, CursorIcon, Layout, Margin, Rect, RichText, Sense, Stroke, Vec2};

use crate::app::CroxApp;
use crate::ui::{col, fid, FONT_BOLD, FONT_EXTRA, FONT_SEMI};

struct Plan {
    key: &'static str,
    es: &'static str,
    en: &'static str,
    price: &'static str,
    period_es: &'static str,
    period_en: &'static str,
    save_es: &'static str,
    save_en: &'static str,
    popular: bool,
}

const PLANS: [Plan; 3] = [
    Plan { key: "monthly", es: "Mensual", en: "Monthly", price: "5,99 USD", period_es: "al mes", period_en: "per month", save_es: "", save_en: "", popular: false },
    Plan { key: "quarterly", es: "Trimestral", en: "Quarterly", price: "14,99 USD", period_es: "cada 3 meses", period_en: "every 3 months", save_es: "Ahorra un 16 %", save_en: "Save 16%", popular: false },
    Plan { key: "yearly", es: "Anual", en: "Yearly", price: "39,99 USD", period_es: "al año", period_en: "per year", save_es: "Ahorra un 44 %", save_en: "Save 44%", popular: true },
];

enum ProAction { Trial, Plan(String), Deactivate, Close }

const SKY: Color32 = Color32::from_rgb(86, 232, 240);
const SOFT_TEXT: Color32 = Color32::from_rgb(207, 218, 234);
const MUTED: Color32 = Color32::from_rgb(150, 162, 184);
const CARD: Color32 = Color32::from_rgb(16, 21, 34);
const BORDER: Color32 = Color32::from_rgb(45, 56, 80);

fn plan_name(app: &CroxApp, lang: crox_core::model::Language) -> String {
    match app.state.pro_plan.as_str() {
        "monthly" => tr(lang, "Mensual", "Monthly").to_string(),
        "quarterly" => tr(lang, "Trimestral", "Quarterly").to_string(),
        "yearly" => tr(lang, "Anual", "Yearly").to_string(),
        "trial" => tr(lang, "Prueba de 7 días", "7-day trial").to_string(),
        _ => tr(lang, "Sin plan", "No plan").to_string(),
    }
}

fn pro_button(ui: &mut egui::Ui, label: &str, primary: bool, accent: Color32, accent_text: Color32) -> bool {
    let btn = if primary {
        egui::Button::new(RichText::new(label).color(accent_text).strong().size(13.5)).fill(accent).stroke(Stroke::NONE)
    } else {
        egui::Button::new(RichText::new(label).color(Color32::WHITE).strong().size(13.0))
            .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 24))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 80)))
    };
    ui.add(btn.corner_radius(CornerRadius::same(20)).min_size(Vec2::new(176.0, 40.0))).clicked()
}

fn draw_featured_card(ui: &mut egui::Ui, tid: Option<egui::TextureId>, es_title: &str, en_title: &str, es_desc: &str, en_desc: &str, card_w: f32, lang: crox_core::model::Language) {
    ui.allocate_ui_with_layout(egui::vec2(card_w, 0.0), Layout::top_down(Align::Min), |ui| {
        ui.set_width(card_w);
        let img_h = (card_w * 240.0 / 520.0).min(215.0);
        let img_size = egui::vec2(card_w, img_h);
        let (r, _) = ui.allocate_exact_size(img_size, Sense::hover());
        if let Some(tid) = tid {
            egui::Image::new(egui::load::SizedTexture::new(tid, img_size)).fit_to_exact_size(img_size).corner_radius(CornerRadius::same(16)).paint_at(ui, r);
        } else {
            ui.painter().rect_filled(r, 16.0, Color32::from_rgb(20, 30, 54));
        }
        ui.add_space(9.0);
        ui.label(RichText::new(tr(lang, es_title, en_title)).font(fid(15.5, FONT_BOLD)).color(Color32::WHITE));
        ui.add_space(3.0);
        ui.add(egui::Label::new(RichText::new(tr(lang, es_desc, en_desc)).font(fid(12.0, FONT_SEMI)).color(SOFT_TEXT)).wrap());
    });
}

fn draw_plan_card(ui: &mut egui::Ui, plan: &Plan, card_w: f32, wide_grid: bool, active: bool, active_plan: &str, lang: crox_core::model::Language, accent: Color32, accent_text: Color32) -> Option<ProAction> {
    let is_current = active && active_plan == plan.key;
    let mut clicked = None;
    egui::Frame::new()
        .fill(if is_current || plan.popular { Color32::from_rgb(18, 26, 46) } else { CARD })
        .stroke(Stroke::new(1.2_f32, if is_current { SKY } else if plan.popular { Color32::from_rgb(110, 124, 232) } else { BORDER }))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::same(if wide_grid { 18 } else { 16 }))
        .show(ui, |ui| {
            ui.vertical(|ui| {
            let inner_w = card_w - if wide_grid { 36.0 } else { 32.0 };
            ui.set_width(inner_w);
            ui.set_min_height(if wide_grid { 158.0 } else { 0.0 });
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr(lang, plan.es, plan.en)).font(fid(15.0, FONT_BOLD)).color(Color32::WHITE));
                if plan.popular {
                    ui.add_space(6.0);
                    egui::Frame::new().fill(Color32::from_rgb(104, 82, 220)).corner_radius(CornerRadius::same(4)).inner_margin(Margin::symmetric(7, 2)).show(ui, |ui| {
                        ui.label(RichText::new(tr(lang, "MÁS POPULAR", "MOST POPULAR")).size(9.5).strong().color(Color32::WHITE));
                    });
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(plan.price).font(fid(27.0, FONT_EXTRA)).color(Color32::WHITE));
                ui.add_space(4.0);
                ui.label(RichText::new(tr(lang, plan.period_es, plan.period_en)).size(11.5).color(MUTED));
            });
            ui.add_space(3.0);
            let save = tr(lang, plan.save_es, plan.save_en);
            ui.label(RichText::new(if save.is_empty() { " " } else { save }).size(11.8).strong().color(SKY));
            ui.add_space(if wide_grid { 10.0 } else { 8.0 });
            let label = if is_current { tr(lang, "Plan activo ✓", "Active plan ✓").to_string() } else if active { tr(lang, "Cambiar a este plan", "Switch to this plan").to_string() } else { tr(lang, "Elegir plan", "Choose plan").to_string() };
            let btn = egui::Button::new(RichText::new(label).color(if is_current { SKY } else { accent_text }).strong().size(12.5))
                .fill(if is_current { Color32::from_rgb(22, 42, 58) } else { accent })
                .stroke(if is_current { Stroke::new(1.0_f32, SKY) } else { Stroke::NONE })
                .corner_radius(CornerRadius::same(10)).min_size(Vec2::new(inner_w, 34.0));
            if ui.add(btn).clicked() { clicked = Some(ProAction::Plan(plan.key.to_string())); }
            });
        });
    clicked
}

pub fn render(app: &mut CroxApp, ctx: &egui::Context) {
    let p = app.palette();
    let lang = app.lang();
    let screen = ctx.screen_rect();
    let accent = col(p.accent);
    let accent_text = col(p.accent_text);
    let hero_tid = app.art.pro_hero.as_ref().map(|t| t.id());
    let overlay_tid = app.art.pro_overlay.as_ref().map(|t| t.id());
    let remote_tid = app.art.pro_remote.as_ref().map(|t| t.id());
    let themes_tid = app.art.pro_themes.as_ref().map(|t| t.id());
    let unlimited_tid = app.art.pro_unlimited.as_ref().map(|t| t.id());
    let noads_tid = app.art.pro_noads.as_ref().map(|t| t.id());
    let organize_tid = app.art.pro_organize.as_ref().map(|t| t.id());
    let nitro_tid = app.art.pro_nitro.as_ref().map(|t| t.id());
    let active = app.state.pro_demo_active;
    let active_plan = app.state.pro_plan.clone();
    let boosts = app.state.boost_balance;
    let mut action: Option<ProAction> = None;

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        action = Some(ProAction::Close);
    }

    egui::Area::new(egui::Id::new("crox_pro_overlay"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            ui.painter().rect_filled(screen, 0.0, Color32::from_rgb(7, 10, 19));
            // Soft tinted strip behind the page title to separate it from the cosmic hero.
            let band = Rect::from_min_size(screen.min, egui::vec2(screen.width(), 260.0));
            ui.painter().rect_filled(band, 0.0, Color32::from_rgba_unmultiplied(15, 20, 42, 190));
            ui.set_width(screen.width());
            ui.set_height(screen.height());
            ui.allocate_ui_with_layout(egui::vec2(screen.width(), 56.0), Layout::left_to_right(Align::Center), |ui| {
                ui.add_space(28.0);
                egui::Frame::new().fill(Color32::from_rgb(14, 22, 40)).stroke(Stroke::new(1.0_f32, SKY.gamma_multiply(0.7))).corner_radius(CornerRadius::same(14)).inner_margin(Margin::symmetric(14, 6)).show(ui, |ui| {
                    ui.label(RichText::new("C R O X   P R O").font(fid(14.0, FONT_EXTRA)).color(Color32::WHITE));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(22.0);
                    let close = egui::Button::new(RichText::new(tr(lang, "Cerrar (Esc)", "Close (Esc)")).size(12.0).strong().color(Color32::from_rgb(230, 236, 246)))
                        .fill(Color32::from_rgb(29, 35, 51)).stroke(Stroke::new(1.0_f32, Color32::from_rgb(70, 80, 104))).corner_radius(CornerRadius::same(16)).min_size(Vec2::new(104.0, 32.0));
                    if ui.add(close).on_hover_cursor(CursorIcon::PointingHand).clicked() { action = Some(ProAction::Close); }
                    ui.add_space(10.0);
                    let pill = if active { format!("{}{}", tr(lang, "PRO ACTIVO · ", "PRO ACTIVE · "), plan_name(app, lang)) } else { tr(lang, "Demostración local · sin cobros", "Local demo · no charges").to_string() };
                    egui::Frame::new().fill(if active { Color32::from_rgb(18, 40, 44) } else { Color32::from_rgb(20, 25, 39) }).corner_radius(CornerRadius::same(12)).inner_margin(Margin::symmetric(12, 5)).show(ui, |ui| {
                        ui.label(RichText::new(pill).size(11.0).color(if active { SKY } else { MUTED }));
                    });
                });
            });

            let scroll_h = (screen.height() - 56.0).max(100.0);
            // QA hook (same spirit as CROX_WINDOW_SIZE): start the page at a fixed offset for
            // repeatable screenshots at different sizes. Unset in normal use.
            let qa_scroll: f32 = std::env::var("CROX_PRO_SCROLL").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0_f32).max(0.0);
            let mut scroll = egui::ScrollArea::vertical().id_salt("crox_pro_scroll").max_height(scroll_h).auto_shrink([false, false]);
            if qa_scroll > 0.0 { scroll = scroll.vertical_scroll_offset(qa_scroll); }
            scroll.show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                ui.add_space(10.0);
                let content_w = (screen.width() - 64.0).clamp(320.0, 1120.0);
                let side = ((screen.width() - content_w) * 0.5).max(16.0);
                ui.horizontal(|ui| {
                    ui.add_space(side);
                    ui.vertical(|ui| {
                        ui.set_width(content_w);
                        // ---------- Cosmic hero ----------
                        let hero_h = (content_w * 0.3067).clamp(204.0, 352.0);
                        let hero_size = egui::vec2(content_w, hero_h);
                        let (hero_rect, _) = ui.allocate_exact_size(hero_size, Sense::hover());
                        if let Some(tid) = hero_tid {
                            egui::Image::new(egui::load::SizedTexture::new(tid, hero_size))
                                .fit_to_exact_size(hero_size).corner_radius(CornerRadius::same(22)).paint_at(ui, hero_rect);
                        }
                        let compact_hero = content_w < 760.0;
                        let t_size = if content_w >= 960.0 { 46.0 } else if compact_hero { 25.0 } else { 35.0 };
                        let inset = if compact_hero { 24.0 } else { 42.0 };
                        let text_rect = Rect::from_min_size(hero_rect.min + egui::vec2(inset, if compact_hero { 20.0 } else { 30.0 }), egui::vec2(hero_rect.width() * 0.72, hero_rect.height() - 36.0));
                        let mut hero_ui = ui.new_child(egui::UiBuilder::new().max_rect(text_rect).layout(Layout::top_down(Align::Min)));
                        hero_ui.set_width(text_rect.width());
                        {
                            let ui = &mut hero_ui;
                            egui::Frame::new().fill(Color32::from_rgba_unmultiplied(8, 16, 34, 175)).stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(120, 236, 246, 165))).corner_radius(CornerRadius::same(20)).inner_margin(Margin::symmetric(13, 5)).show(ui, |ui| {
                                ui.label(RichText::new("CROX PRO").font(fid(13.0, FONT_EXTRA)).color(Color32::WHITE));
                            });
                            ui.add_space(if compact_hero { 8.0 } else { 14.0 });
                            let title = if compact_hero { tr(lang, "HAZ QUE TUS JUEGOS\nBRILLEN MÁS", "MAKE YOUR GAMES\nSHINE BRIGHTER") } else { tr(lang, "HAZ QUE TUS JUEGOS\nSEAN MÁS ÉPICOS", "MAKE YOUR GAMES\nEVEN MORE EPIC") };
                            ui.add(egui::Label::new(RichText::new(title).font(fid(t_size, FONT_EXTRA)).color(Color32::WHITE).line_height(Some(t_size * 1.12))).wrap());
                            ui.add_space(if compact_hero { 6.0 } else { 10.0 });
                            if !compact_hero || content_w >= 460.0 {
                                ui.add(egui::Label::new(RichText::new(tr(lang, "Más control, más estilo y más formas de disfrutar cada partida.", "More control, more style, and more ways to enjoy every session.")).font(fid(if compact_hero { 11.5 } else { 14.0 }, FONT_SEMI)).color(Color32::from_rgb(218, 236, 250))).wrap());
                            }
                            ui.add_space(if compact_hero { 10.0 } else { 18.0 });
                            ui.horizontal(|ui| {
                                if active {
                                    if pro_button(ui, &format!("{} · {}", tr(lang, "PRO ACTIVO", "PRO ACTIVE"), plan_name(app, lang)), true, accent, accent_text) {
                                        // Already active: focusing the plans below is enough; keep the page calm.
                                    }
                                } else {
                                    if pro_button(ui, &format!("{}  →", tr(lang, "Empezar ahora", "Start now")), true, accent, accent_text) {
                                        action = Some(ProAction::Plan("yearly".to_string()));
                                    }
                                    ui.add_space(8.0);
                                    if !compact_hero && pro_button(ui, tr(lang, "Probar 7 días gratis", "Try 7 days free"), false, accent, accent_text) {
                                        action = Some(ProAction::Trial);
                                    }
                                }
                            });
                        }
                        ui.add_space(14.0);
                        egui::Frame::new().fill(Color32::from_rgb(15, 22, 38)).stroke(Stroke::new(1.0_f32, BORDER)).corner_radius(CornerRadius::same(12)).inner_margin(Margin::symmetric(14, 8)).show(ui, |ui| {
                            ui.set_max_width((content_w - 30.0).max(120.0));
                            ui.add(egui::Label::new(RichText::new(tr(lang, "Página Pro original de Crox · arte propio · planes y beneficios de demostración claramente etiquetados", "Original Crox Pro page · own artwork · clearly labelled demo plans and benefits")).size(11.2).color(MUTED)).wrap());
                        });
                        ui.add_space(24.0);
                        // ---------- Plans ----------
                        ui.label(RichText::new(tr(lang, "Elige tu plan", "Choose your plan")).font(fid(25.0, FONT_BOLD)).color(Color32::WHITE));
                        ui.add_space(4.0);
                        ui.add(egui::Label::new(RichText::new(tr(lang, "Precios de demostración local: no se realizan cobros ni suscripciones reales. Los planes activan ventajas simuladas en la app.", "Local demo prices: no real charges or subscriptions. Plans enable simulated in-app perks.")).font(fid(12.2, FONT_SEMI)).color(MUTED)).wrap());
                        ui.add_space(14.0);
                        let wide_grid = content_w >= 760.0;
                        let gap = 16.0;
                        let card_w = if wide_grid { (content_w - gap * 2.0) / 3.0 } else { content_w };
                        if wide_grid {
                            ui.horizontal_top(|ui| {
                                for (i, plan) in PLANS.iter().enumerate() {
                                    if i > 0 { ui.add_space(gap); }
                                    if let Some(a) = draw_plan_card(ui, plan, card_w, true, active, &active_plan, lang, accent, accent_text) {
                                        action = Some(a);
                                    }
                                }
                            });
                        } else {
                            for plan in PLANS.iter() {
                                if let Some(a) = draw_plan_card(ui, plan, card_w, false, active, &active_plan, lang, accent, accent_text) {
                                    action = Some(a);
                                }
                                ui.add_space(12.0);
                            }
                        }
                        if active {
                            ui.add_space(12.0);
                            if pro_button(ui, tr(lang, "Desactivar demostración Pro", "Deactivate Pro demo"), false, accent, accent_text) { action = Some(ProAction::Deactivate); }
                        }
                        ui.add_space(26.0);
                        // ---------- Featured benefits with original banners ----------
                        ui.label(RichText::new(tr(lang, "Diseñado para jugar a tu manera", "Designed to play your way")).font(fid(25.0, FONT_BOLD)).color(Color32::WHITE));
                        ui.add_space(4.0);
                        ui.add(egui::Label::new(RichText::new(tr(lang, "Funciones que ya viven en Crox 1.6 y que esta página Pro presenta con arte original.", "Features already living in Crox 1.6, presented here with original Pro artwork.")).font(fid(12.2, FONT_SEMI)).color(MUTED)).wrap());
                        ui.add_space(14.0);
                        let featured: [(Option<egui::TextureId>, &str, &str, &str, &str); 9] = [
                            (overlay_tid, "Controles interactivos en la app", "Interactive in-app controls", "Activa, pausa y ajusta cada mod con un clic, atajos F1–F12 y grupos plegables.", "Toggle, pause and tune every mod with clicks, F1–F12 hotkeys and collapsible groups."),
                            (unlimited_tid, "Sin límites de tiempo", "No time limits", "Crox no bloquea por horas los controles locales verificados. La demo Pro añade +5 Boosts de cola.", "Crox does not time-lock verified local controls. The Pro demo adds +5 queue Boosts."),
                            (remote_tid, "App Remote móvil · demo", "Mobile Remote app · demo", "La app remota de Wand inspira esta tarjeta; Crox incluye servidor local LAN con PIN para tu propia red.", "Wand’s remote app inspires this card; Crox ships a local LAN server with PIN for your own network."),
                            (themes_tid, "Temas y sonidos", "Themes and sounds", "13 paletas de color y 4 paquetes de sonido para vestir Crox a tu manera.", "13 color palettes and 4 sound packs to style Crox your way."),
                            (organize_tid, "Organización de mods", "Mod organization", "Fija tus favoritos, pliega grupos por categoría y guarda tus valores y atajos.", "Pin favorites, collapse groups by category and keep your values and hotkeys."),
                            (noads_tid, "Cero anuncios, siempre", "Zero ads, always", "Crox no muestra publicidad ni necesita un plan para quitar anuncios.", "Crox shows no advertising and needs no plan to remove ads."),
                            (nitro_tid, "Discord Nitro · referencia", "Discord Nitro · reference", "Beneficio de Wand Pro; no está incluido ni se simula en Crox. La demo local no vende suscripciones.", "A Wand Pro perk; it is neither included nor simulated in Crox. The local demo sells no subscriptions."),
                            (organize_tid, "Mods guardados de verdad", "Truly saved mods", "Perfil, valores, atajos y votos se guardan en tu equipo entre sesiones.", "Profile, values, hotkeys and votes are saved on your device across sessions."),
                            (hero_tid, "Y mucho más", "And much more", "400 controles reales de 13 juegos, mapas interactivos, 13 paletas y sonido Win32.", "400 real controls for 13 games, interactive maps, 13 palettes and Win32 sound."),
                        ];
                        let featured_cols = if wide_grid { 3 } else { 1 };
                        for (row_idx, chunk) in featured.chunks(featured_cols).enumerate() {
                            ui.horizontal_top(|ui| {
                                for (j, (tid, es_title, en_title, es_desc, en_desc)) in chunk.iter().enumerate() {
                                    if j > 0 { ui.add_space(gap); }
                                    draw_featured_card(ui, *tid, es_title, en_title, es_desc, en_desc, card_w, lang);
                                }
                            });
                            if (row_idx + 1) * featured_cols < featured.len() { ui.add_space(18.0); }
                        }

                        ui.add_space(24.0);
                        ui.label(RichText::new(tr(lang, "Beneficios Pro de un vistazo", "Pro benefits at a glance")).font(fid(20.0, FONT_BOLD)).color(Color32::WHITE));
                        ui.add_space(12.0);
                        let boost_desc_es = format!("Tu saldo: {} Boosts. Activar la demo Pro te regala +5 Boosts para la cola.", boosts);
                        let boost_desc_en = format!("Your balance: {} Boosts. Activating the Pro demo grants +5 queue Boosts.", boosts);
                        let small: [(&str, &str, &str, &str, &str); 8] = [
                            ("01", "Mods guardados", "Saved mods", "Crox recuerda los mods activos, sus valores y atajos entre sesiones.", "Crox remembers active mods, values and hotkeys across sessions."),
                            ("02", "Impulso de juego adicional", "Extra game boosting", &boost_desc_es, &boost_desc_en),
                            ("03", "In-game overlay · HUD local", "In-game overlay · local HUD", "Crox dibuja su HUD sobre la app. No inyecta controles en juegos de terceros.", "Crox draws its HUD over the app window. It does not inject controls into third-party games."),
                            ("04", "Rol especial en Discord · demo", "Special Discord role · demo", "Marcador visual de demostración: la asignación real necesita un backend conectado.", "Visual demo marker: real role assignment needs a connected backend."),
                            ("05", "Soporte prioritario · demo", "Priority support · demo", "Etiqueta de demostración local; no abre tickets externos.", "Local demo badge; it does not open external tickets."),
                            ("06", "Sugerir ideas para mods", "Suggest mod ideas", "La biblioteca ya integra 400 mods reales de 13 juegos de tu Steam; Pulso recoge tus votos.", "The library already bundles 400 real mods for 13 games in your Steam library; Pulse collects your votes."),
                            ("07", "Sin anuncios · siempre", "No ads · always", "Crox no muestra publicidad. No hay anuncios que quitar ni banners que bloquear.", "Crox shows no advertising. There are no ads to remove or banners to block."),
                            ("08", "Datos en tu equipo", "Data on your device", "Perfil, progreso y copias viven en tu carpeta local; sin cuentas ni nube obligatoria.", "Profile, progress and backups live in your local folder; no account or mandatory cloud."),
                        ];
                        let small_w = if wide_grid { (content_w - gap) / 2.0 } else { content_w };
                        for chunk in small.chunks(if wide_grid { 2 } else { 1 }) {
                            ui.horizontal_top(|ui| {
                                for (j, item) in chunk.iter().enumerate() {
                                    if j > 0 { ui.add_space(gap); }
                                    egui::Frame::new().fill(CARD).stroke(Stroke::new(1.0_f32, BORDER)).corner_radius(CornerRadius::same(14)).inner_margin(Margin::same(15)).show(ui, |ui| {
                                        ui.vertical(|ui| {
                                        ui.set_width(small_w - 32.0);
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(item.0).font(fid(13.0, FONT_EXTRA)).color(SKY));
                                            ui.add_space(6.0);
                                            ui.label(RichText::new(tr(lang, item.1, item.2)).font(fid(13.8, FONT_BOLD)).color(Color32::WHITE));
                                        });
                                        ui.add_space(5.0);
                                        ui.add(egui::Label::new(RichText::new(tr(lang, item.3, item.4)).font(fid(11.6, FONT_SEMI)).color(SOFT_TEXT)).wrap());
                                        });
                                    });
                                }
                            });
                            ui.add_space(12.0);
                        }
                        ui.add_space(8.0);
                        ui.add(egui::Label::new(RichText::new("Crox 1.6.0 · Rust + egui · Sin compras reales dentro de la app · Página Pro original, sin arte de Wand.").font(fid(10.8, FONT_SEMI)).color(MUTED)).wrap());
                        ui.add_space(28.0);
                    });
                });
            });
        });

    match action {
        Some(ProAction::Close) => app.show_pro_modal = false,
        Some(ProAction::Deactivate) => {
            app.state.pro_demo_active = false;
            app.state.pro_plan.clear();
            app.mark_dirty();
            app.notify(tr(lang, "Demostración Pro desactivada.", "Pro demo deactivated."), false);
        }
        Some(ProAction::Trial) => activate(app, "trial", lang),
        Some(ProAction::Plan(key)) => activate(app, &key, lang),
        None => {}
    }
}

fn activate(app: &mut CroxApp, key: &str, lang: crox_core::model::Language) {
    let was_active = app.state.pro_demo_active;
    app.state.pro_demo_active = true;
    app.state.pro_plan = key.to_string();
    if !was_active {
        app.state.boost_balance = app.state.boost_balance.saturating_add(5);
    }
    app.mark_dirty();
    let msg = match key {
        "trial" => tr(lang, "Prueba Pro activa (demo local, +5 Boosts).", "Pro trial active (local demo, +5 Boosts).").to_string(),
        "monthly" => tr(lang, "Plan Mensual activo (demo local, +5 Boosts).", "Monthly plan active (local demo, +5 Boosts).").to_string(),
        "quarterly" => tr(lang, "Plan Trimestral activo (demo local, +5 Boosts).", "Quarterly plan active (local demo, +5 Boosts).").to_string(),
        "yearly" => tr(lang, "Plan Anual activo (demo local, +5 Boosts).", "Yearly plan active (local demo, +5 Boosts).").to_string(),
        _ => tr(lang, "Plan Pro activo (demo local).", "Pro plan active (local demo).").to_string(),
    };
    app.notify(msg, false);
}