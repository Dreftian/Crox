import { useEffect, useMemo, useRef, useState } from 'react'

const GAMES = [
  { name: 'Monster Hunter Wilds', short: 'MH Wilds', mods: 59, appid: 2246340 },
  { name: 'FINAL FANTASY VII REBIRTH', short: 'FF VII Rebirth', mods: 58, appid: 2909400 },
  { name: 'Resident Evil 4', short: 'RE4', mods: 57, appid: 2050650 },
  { name: 'Lost Soul Aside', short: 'Lost Soul', mods: 39, appid: 3378960 },
  { name: 'The Last of Us Part II Remastered', short: 'TLOU II', mods: 31, appid: 2531310 },
  { name: 'Resident Evil Requiem', short: 'RE Requiem', mods: 29, appid: 3764200 },
  { name: 'FINAL FANTASY XVI', short: 'FF XVI', mods: 26, appid: 2515020 },
  { name: 'Resident Evil Village', short: 'RE Village', mods: 23, appid: 1196590 },
  { name: 'Marvel’s Spider-Man 2', short: 'Spider-Man 2', mods: 22, appid: 2651280 },
  { name: 'Marvel’s Spider-Man: Miles Morales', short: 'Miles Morales', mods: 22, appid: 1817190 },
  { name: 'Solo Leveling: ARISE OVERDRIVE', short: 'Solo Leveling', mods: 19, appid: 2373990 },
  { name: 'Resident Evil Revelations 2', short: 'RE Revelations 2', mods: 8, appid: 287290 },
  { name: 'Mafia: Definitive Edition', short: 'Mafia DE', mods: 7, appid: 1030840 },
]

const TICKER = [...GAMES, ...GAMES]

const FEATURES = [
  { tag: 'Biblioteca viva', title: 'Tus juegos instalados, no una lista fija', text: 'Crox lee los manifiestos reales de Steam y Epic Games. Si instalas un juego aparece; si lo desinstalas, desaparece. 15 juegos detectados en este PC, 13 con trainers reales.', className: 'feature-wide' },
  { tag: 'Mods reales', title: '400 controles extraídos de 13 trainers', text: 'Toggles, sliders, contadores, atajos y descripciones en español. Mismos nombres y opciones que ves en Wand 12.82.0, ahora dentro de una interfaz Rust nativa.', className: '' },
  { tag: 'Búsqueda', title: 'Paleta instantánea con teclado', text: 'Pulsa Buscar, escribe y muévete con ↑ ↓. Enter abre la ficha; Esc cierra. Resultados en vivo por título, plataforma o género.', className: '' },
  { tag: 'Configuración', title: '7 secciones fieles a Wand', text: 'General, Personalización, Momentos destacados, Historial, Accesibilidad, Mi cuenta y Notificaciones. Pantalla completa en escritorio y chips deslizables en móvil.', className: '' },
  { tag: 'Responsive', title: 'De 440 px a 4K sin romper nada', text: 'Barra lateral completa, intermedia o rail de iconos. Héroes fluidos, ficha de una columna en compacto y configuración adaptativa. Pruébalo con CROX_WINDOW_SIZE=480x640.', className: 'feature-wide feature-visual' },
]

const GALLERY = [
  { cat: 'Inicio', img: 'home.jpg', title: 'Inicio inmersivo', desc: 'Héroes, Mis juegos, Más populares, Novedades, Explorar tendencias, Aspectos destacados y Colecciones.' },
  { cat: 'Inicio', img: 'discover.jpg', title: 'Descubre más abajo', desc: 'Aspectos destacados populares con tarjetas de vídeo y colecciones al estilo Wand.' },
  { cat: 'Búsqueda', img: 'search.jpg', title: 'Paleta de búsqueda', desc: 'Resultados instantáneos con iconos, selección por teclado y navegación directa.' },
  { cat: 'Ficha', img: 'game.jpg', title: 'Resident Evil Requiem · 29 mods', desc: 'Portada 3:4, fondo del juego, grupos reales, toggles, steppers, atajos y descripciones.' },
  { cat: 'Ajustes', img: 'settings.jpg', title: 'Configuración General', desc: 'Overlay fullscreen, rail de 308 px y contenido de 710 px como en Wand.' },
  { cat: 'Ajustes', img: 'personalization.jpg', title: 'Personalización', desc: '13 temas, sonidos, atajos, nueva superposición y automatizaciones.' },
  { cat: 'Ajustes', img: 'accessibility.jpg', title: 'Accesibilidad', desc: 'Punto de enfoque, tamaño, color, opacidad, movimiento reducido y texto grande.' },
  { cat: 'Responsive', img: 'home-1600.jpg', title: '1600 × 900', desc: 'Barra completa, 3 héroes y 6 tarjetas por fila.' },
  { cat: 'Responsive', img: 'home-1024.jpg', title: '1024 × 700', desc: 'Rail de iconos de 76 px y topbar compacta.' },
  { cat: 'Responsive', img: 'home-480.jpg', title: '480 × 640 · inicio', desc: 'Un héroe grande y tarjetas fluidas sin solapes.' },
  { cat: 'Responsive', img: 'game-480.jpg', title: '480 × 640 · ficha', desc: 'Una columna, controles táctiles y toasts legibles.' },
  { cat: 'Ajustes', img: 'menu.jpg', title: 'Menú de perfil', desc: 'Mi perfil, Ayuda, Conectar a Steam, Discord, Recompensas, Compartir y Configuración.' },
 { cat: 'Novedades 1.6', img: 'v16-splash.jpg', title: 'Splash original Crox 1.6', desc: 'Auroras, partículas, lema «Tu juego, tus reglas.» y barra de carga. Sin marca de Wand.' },
 { cat: 'Novedades 1.6', img: 'v16-maps.jpg', title: 'Mapas · galería con arte', desc: '15 juegos detectados, filtros, orden, búsqueda y tarjetas con cartografía original embebida.' },
 { cat: 'Novedades 1.6', img: 'v16-explorer.jpg', title: 'Mapas · explorador táctico RE4', desc: '438 pines, progreso de descubrimiento, checklist por categorías, zoom, arrastre y búsqueda.' },
 { cat: 'Novedades 1.6', img: 'v16-highlights.jpg', title: 'Mejores momentos', desc: 'Comunidad de ejemplo, funciones de captura, favoritos, búsqueda, cuadrícula/lista y copia JSON real.' },
 { cat: 'Novedades 1.6', img: 'v16-pulse.jpg', title: 'Pulse · Boosts y recompensas', desc: 'Vota con Boosts locales, reclama la recompensa diaria y consulta la racha. Sin backend.' },
 { cat: 'Novedades 1.6', img: 'v16-pro.jpg', title: 'Crox Pro · página original', desc: '9 tarjetas ilustradas, 8 beneficios y 3 planes demo locales. Sin cobros reales.' },
 { cat: 'Novedades 1.6', img: 'v16-home.jpg', title: 'Inicio 1.6', desc: 'Biblioteca dinámica, héroes, filas de juegos y acceso a todas las vistas nuevas.' },
  { cat: 'Novedades 1.7', img: 'v17-hooks.jpg', title: 'Motor de hooks x86', desc: 'RE Revelations 2: Sin Recargar, Objetos ilimitados, Matar Rápido y Puntos de Habilidad con stubs x86, rollback y verificación de bytes en proceso real.' },
  { cat: 'Novedades 1.7', img: 'v17-general.jpg', title: 'Ajustes reales de Windows', desc: 'Inicio automático en HKCU Run, arranque minimizado con --minimized, minimizar al cerrar y textos honestos sobre canales y Discord.' },
]

const PLANS = [
  { key: 'monthly', name: 'Mensual', price: '5,99 USD', period: 'al mes', save: '', popular: false },
  { key: 'quarterly', name: 'Trimestral', price: '14,99 USD', period: 'cada 3 meses', save: 'Ahorra un 16 %', popular: false },
  { key: 'yearly', name: 'Anual', price: '39,99 USD', period: 'al año', save: 'Ahorra un 44 %', popular: true },
]

function Counter({ to, suffix = '' }) {
  const ref = useRef(null)
  const [value, setValue] = useState(0)
  useEffect(() => {
    const el = ref.current; if (!el) return;
    let frame = 0; let started = false;
    const run = () => { const t0 = performance.now(); const duration = 1300; const tick = (now) => { const p = Math.min(1, (now - t0) / duration); setValue(Math.round(to * (1 - Math.pow(1 - p, 3)))); if (p < 1) frame = requestAnimationFrame(tick); }; frame = requestAnimationFrame(tick); };
    if (!('IntersectionObserver' in window)) { setValue(to); return; }
    const io = new IntersectionObserver((entries) => { entries.forEach((e) => { if (e.isIntersecting && !started) { started = true; run(); io.disconnect(); } }); }, { threshold: 0.4 });
    io.observe(el); return () => { io.disconnect(); cancelAnimationFrame(frame); };
  }, [to]);
  return <span ref={ref}>{value}{suffix}</span>;
}

function Reveal({ children, delay = 0, className = '' }) {
  const ref = useRef(null);
  const [shown, setShown] = useState(false);
  useEffect(() => {
    const el = ref.current; if (!el) return;
    if (!('IntersectionObserver' in window)) { setShown(true); return; }
    const io = new IntersectionObserver((entries) => { entries.forEach((e) => { if (e.isIntersecting) { setShown(true); io.disconnect(); } }); }, { threshold: 0.1, rootMargin: '0px 0px -36px 0px' });
    io.observe(el); return () => io.disconnect();
  }, []);
  return <div ref={ref} className={`reveal ${shown ? 'is-in' : ''} ${className}`} style={{ transitionDelay: `${delay}ms` }}>{children}</div>;
}

function Logo({ compact = false }) {
  return (
    <a className="logo" href="#inicio" aria-label="Crox inicio">
      <img src="./brand/crox-wordmark.png" alt="CROX" className="logo-img" />
      {!compact && <span className="logo-tag">1.4</span>}
    </a>
  );
}

function Hero() {
  const [tilt, setTilt] = useState({ rx: 0, ry: 0 });
  const onMove = (e) => {
    const box = e.currentTarget.getBoundingClientRect();
    const px = (e.clientX - box.left) / box.width - 0.5; const py = (e.clientY - box.top) / box.height - 0.5;
    setTilt({ rx: py * -5, ry: px * 7 });
  };
  return (
    <section className="hero" id="inicio">
      <div className="aurora aurora-a" /><div className="aurora aurora-b" /><div className="aurora aurora-c" />
      <div className="grid-overlay" />
      <div className="container hero-grid">
        <div className="hero-copy">
          <div className="eyebrow fade-up"><span className="pulse-dot" /> v1.16.1 · Windows x64 · 100 % Rust nativo</div>
          <h1 className="fade-up d1">Tus juegos.<br /><span className="grad-text">Tus mods.</span><br />Sin límites.</h1>
          <p className="hero-lead fade-up d2">Crox es un launcher de mods y biblioteca de juegos escrito en Rust con egui. Diseño fiel a Wand, motor de memoria real y hooks x86 en RE Revelations 2, intérprete Lua 5.4 aislado, 400 controles de 13 juegos, splash original, Maps con galería y explorador, Mejores momentos, Pulse, Crox Pro ampliado y una interfaz que respira de 440 px a 4K. Sin Electron.</p>
          <div className="hero-cta fade-up d3">
            <a className="btn btn-primary" href="#descargas">Descargar Crox 1.16.1 <span aria-hidden="true">↓</span></a>
            <a className="btn btn-ghost" href="https://github.com/Dreftian/Crox" target="_blank" rel="noreferrer">Ver código en GitHub <span aria-hidden="true">↗</span></a>
          </div>
          <div className="hero-meta fade-up d4"><span>Instalador ~15 MB</span><i /><span>Sin Electron</span><i /><span>Portable disponible</span><i /><span>Open source</span></div>
        </div>
        <div className="hero-art fade-up d2" onMouseMove={onMove} onMouseLeave={() => setTilt({ rx: 0, ry: 0 })}>
          <div className="app-glow" />
          <div className="app-frame" style={{ transform: `perspective(1500px) rotateX(${tilt.rx}deg) rotateY(${tilt.ry}deg)` }}>
            <div className="app-chrome"><span className="dot red" /><span className="dot yellow" /><span className="dot green" /><span className="chrome-title">Crox.exe — Crox 1.16.1</span><span className="chrome-chip">Rust + egui</span></div>
            <img src="./media/home.jpg" alt="Inicio de Crox 1.4 con la biblioteca de juegos" className="app-shot" />
          </div>
          <div className="float-card float-search"><div className="fc-head"><span className="fc-icon">⌕</span><span>Buscar</span><span className="fc-hint">↑ ↓ para navegar</span></div><div className="fc-row active"><img src="./media/icons/2050650.jpg" alt="" /><span>Resident Evil 4</span><kbd>↵</kbd></div><div className="fc-row"><img src="./media/icons/3764200.jpg" alt="" /><span>Resident Evil Requiem</span></div><div className="fc-row"><img src="./media/icons/2531310.jpg" alt="" /><span>The Last of Us Part II</span></div></div>
          <div className="float-card float-mod"><div className="fm-top"><span className="fm-badge">MOD REAL</span><span className="fm-counter">29</span></div><div className="fm-title">Salud ilimitada</div><div className="fm-switch"><span className="knob" /> ON</div><div className="fm-note">Sincronizado desde el trainer de Resident Evil Requiem</div></div>
          <div className="float-card float-pro"><span className="pro-orb" /><div><strong>CROX PRO</strong><small>Página original · planes demo</small></div></div>
        </div>
      </div>
      <div className="ticker-wrap" aria-hidden="true"><div className="ticker">
        {TICKER.map((g, i) => <div className="ticker-item" key={`${g.appid}-${i}`}><img src={`./media/icons/${g.appid}.jpg`} alt="" /><span>{g.short}</span><em>{g.mods} mods</em></div>)}
      </div></div>
    </section>
  );
}

function Nav() {
  const [scrolled, setScrolled] = useState(false);
  const [open, setOpen] = useState(false);
  useEffect(() => { const on = () => setScrolled(window.scrollY > 24); on(); window.addEventListener('scroll', on, { passive: true }); return () => window.removeEventListener('scroll', on); }, []);
  const links = [['#caracteristicas', 'Características'], ['#mods', '400 mods'], ['#pro', 'Crox Pro'], ['#galeria', 'Galería'], ['#arquitectura', 'Arquitectura'], ['#descargas', 'Descargar']];
  return (
    <header className={`nav ${scrolled ? 'is-scrolled' : ''}`}>
      <div className="container nav-inner">
        <Logo />
        <nav className={`nav-links ${open ? 'is-open' : ''}`}>
          {links.map(([href, label]) => <a key={href} href={href} onClick={() => setOpen(false)}>{label}</a>)}
          <a className="nav-gh" href="https://github.com/Dreftian/Crox" target="_blank" rel="noreferrer">GitHub ↗</a>
        </nav>
        <div className="nav-actions">
          <a className="btn btn-lime btn-small" href="#descargas">Descargar</a>
          <button className="nav-burger" aria-label="Abrir menú" aria-expanded={open} onClick={() => setOpen(!open)}><span /><span /><span /></button>
        </div>
      </div>
    </header>
  );
}

function Stats() {
  return (
    <section className="stats-section">
      <div className="container stats-grid">
        <Reveal><div className="stat"><strong><Counter to={400} /></strong><span>mods reales integrados</span></div></Reveal>
        <Reveal delay={80}><div className="stat"><strong><Counter to={13} /></strong><span>trainers extraídos de Wand 12.82</span></div></Reveal>
        <Reveal delay={160}><div className="stat"><strong><Counter to={13} /></strong><span>temas visuales + 4 sonidos</span></div></Reveal>
        <Reveal delay={240}><div className="stat"><strong><Counter to={440} suffix="–4K" /></strong><span>ancho responsive real</span></div></Reveal>
      </div>
    </section>
  );
}

function Features() {
  return (
    <section className="section" id="caracteristicas">
      <div className="container">
        <Reveal><div className="section-head"><span className="kicker">01 · La experiencia</span><h2>Una app de escritorio que se siente <span className="grad-text">viva</span>.</h2><p>Cada rincón está pensado para que configurar tus mods sea rápido, bonito y sin fricción. Estos son los bloques que ya funcionan en Crox 1.4.</p></div></Reveal>
        <div className="bento">
          <Reveal className="bento-item feature-wide"><article className="card feature-card"><div className="feature-copy"><span className="pill">Biblioteca viva</span><h3>Tus juegos instalados, no una lista fija</h3><p>{FEATURES[0].text}</p><ul className="ticks"><li>Steam + Epic Games · detección cada 6 s</li><li>Portadas 3:4 y arte oficial embebido</li><li>Se instala o desinstala: Crox se actualiza solo</li></ul></div><div className="feature-media library-wrap"><img src="./media/library.jpg" alt="Colección de portadas oficiales de los 13 juegos integrados" loading="lazy" /><div className="media-badge"><strong>13</strong><span>juegos con trainer real</span></div></div></article></Reveal>
          <Reveal delay={60}><article className="card feature-card feature-column"><span className="pill lime">Motor de mods</span><h3>400 controles, todos reales</h3><p>246 toggles, 68 sliders, 65 contadores, 10 botones y más. Organizados por categorías originales: Jugador, Armas, Enemigos, Inventario, Física, Estadísticas y Juego.</p><div className="mini-stats"><div><strong>29</strong><span>RE Requiem</span></div><div><strong>57</strong><span>RE4</span></div><div><strong>59</strong><span>MH Wilds</span></div></div></article></Reveal>
          <Reveal delay={120}><article className="card feature-card feature-column"><span className="pill cyan">Paleta de búsqueda</span><h3>Encuentra tu juego antes de terminar de escribir</h3><p>El buscador dejó de ser un campo de texto: ahora es una paleta flotante con iconos, sección de partidas recientes y navegación completa con teclado.</p><div className="key-row"><kbd>↑</kbd><kbd>↓</kbd><span>navegar</span><kbd>Enter</kbd><span>abrir</span><kbd>Esc</kbd><span>cerrar</span></div></article></Reveal>
          <Reveal delay={80}><article className="card feature-card feature-column"><span className="pill violet">Crox Pro</span><h3>Una página Pro con alma propia</h3><p>Hero cósmico original, planes, ventajas etiquetadas con honestidad, estado local persistente y nuevos Boosts para la cola. Todo dentro de la app, sin compras reales.</p><a className="text-link" href="#pro">Descubrir Crox Pro <span>→</span></a></article></Reveal>
          <Reveal delay={140}><article className="card feature-card feature-column"><span className="pill">Ajustes</span><h3>Configuración que respeta tu pantalla</h3><p>Siete secciones con la misma jerarquía que Wand. Overlay a pantalla completa en escritorio; chips horizontales y filas compactas en ventanas estrechas.</p><div className="settings-dots"><span>General</span><span>Personalización</span><span>Momentos</span><span>Historial</span><span>Accesibilidad</span><span>Cuenta</span><span>Notificaciones</span></div></article></Reveal>
          <Reveal delay={120} className="bento-item feature-wide"><article className="card feature-card feature-resp"><div className="feature-copy"><span className="pill lime">Responsive 440–4K</span><h3>De una columna a tres héroes, sin cascadas ni recortes</h3><p>Tres modos de shell (rail de 76 px, barra intermedia de 224 px y completa de 260 px), tipografía y tarjetas fluidas, ficha compacta de una columna y configuración adaptativa. Verificado en 1600, 1280, 1024, 820, 640 y 480 px.</p><ul className="ticks"><li>Héroe animado con carrusel suave</li><li>Scrollbar propia en barra lateral y ajustes</li><li>Modo de movimiento reducido y texto grande</li></ul></div><div className="resp-stage"><img src="./media/home-1600.jpg" alt="Crox a 1600 píxeles de ancho" loading="lazy" /><img src="./media/home-1024.jpg" alt="Crox a 1024 píxeles" loading="lazy" /><img src="./media/home-480.jpg" alt="Crox a 480 píxeles" loading="lazy" /></div></article></Reveal>
        </div>
      </div>
    </section>
  );
}

function Mods() {
  return (
    <section className="section section-alt" id="mods">
      <div className="container mods-grid">
        <Reveal><div className="mods-copy"><span className="kicker">02 · Mods reales</span><h2>Los controles de Wand, <span className="grad-text">extraídos con rigor</span>.</h2><p>Visitamos los 13 juegos instalados en Wand 12.82.0 y leímos su caché local. El resultado: los blueprints reales de cada trainer, con sus nombres, tipos, rangos, atajos y descripciones en español. Crox integra esos controles y, en Resident Evil Revelations 2, ya conecta siete de sus ocho mods con motor propio.</p><div className="disclaimer"><strong>Honestidad primero. </strong>En RE Revelations 2 (Steam v5.00 x86) Crox 1.7 aplica Salud, BP y Oro escribiendo y verificando la memoria; Sin Recargar, Objetos ilimitados, Matar Rápido y Puntos de Habilidad instalan hooks x86 con rollback probado en un proceso real. El efecto de esos cuatro hooks en gameplay sigue pendiente de validar. Mega XP y los otros 392 controles de 12 juegos siguen siendo metadatos locales; la interfaz bloquea su activación sin parche verificado. No se usan DLL ajenas ni se elude el backend de Wand/WeMod.</div><a className="btn btn-ghost" href="https://github.com/Dreftian/Crox/blob/main/crates/crox-core/data/trainers_real.json" target="_blank" rel="noreferrer">Ver dataset (13 trainers · 400 mods) <span>↗</span></a></div></Reveal>
        <Reveal delay={120}><div className="mods-panel card"><div className="mp-head"><div><span className="mp-kicker">Dataset integrado</span><h3>Mods por juego</h3></div><span className="mp-total">400</span></div><div className="game-bars">{GAMES.map((g) => <div className="game-bar" key={g.appid}><img src={`./media/icons/${g.appid}.jpg`} alt="" /><span className="gb-name">{g.name}</span><div className="gb-track"><i style={{ width: `${(g.mods / 59) * 100}%` }} /></div><b>{g.mods}</b></div>)}</div></div></Reveal>
      </div>
    </section>
  );
}

function ProSection() {
  const [plan, setPlan] = useState('yearly');
  return (
    <section className="section pro-section" id="pro">
      <div className="pro-glow" />
      <div className="container">
        <Reveal><div className="pro-hero card"><img src="./media/pro_hero.jpg" alt="Arte cósmico original de Crox Pro" className="pro-hero-bg" /><div className="pro-hero-inner"><span className="pro-badge">CROX PRO</span><h2>Haz que tus juegos<br /><span>sean más épicos</span>.</h2><p>Más control, más estilo y más formas de disfrutar cada partida. Una página Pro original dentro de Crox, con arte propio y opciones que puedes probar ahora mismo en la app.</p><div className="pro-hero-tags"><span>✦ Página fullscreen</span><span>✦ 9 ilustraciones originales</span><span>✦ Estado local persistente</span></div></div></div></Reveal>
        <div className="pro-banners">
          {[['pro_overlay.jpg', 'Controles interactivos', 'Activa, pausa y ajusta cada mod con un clic, atajos F1–F12 y grupos plegables.'], ['pro_remote.jpg', 'App Remote móvil', 'Controla tus mods desde el móvil en la misma Wi-Fi con PIN de emparejamiento.'], ['pro_themes.jpg', 'Temas y sonidos', '13 paletas de color y 4 paquetes de sonido para vestir Crox a tu manera.']].map(([img, title, text], i) => <Reveal key={title} delay={i * 90}><article className="card pro-banner"><img src={`./media/${img}`} alt={`Ilustración original: ${title}`} loading="lazy" /><div><h3>{title}</h3><p>{text}</p></div></article></Reveal>)}
        </div>
        <Reveal><div className="plans-head"><span className="kicker">Elige tu plan</span><h3>Planes de demostración local</h3><p>Precios y ventajas simuladas dentro de la app. No se realizan cobros ni suscripciones reales; todo se guarda en tu equipo.</p></div></Reveal>
        <div className="plans-grid">
          {PLANS.map((p, i) => <Reveal key={p.key} delay={i * 80}><button className={`plan-card ${plan === p.key ? 'is-selected' : ''} ${p.popular ? 'is-popular' : ''}`} onClick={() => setPlan(p.key)} aria-pressed={plan === p.key}><div className="plan-top"><span className="plan-name">{p.name}</span>{p.popular && <span className="plan-pop">MÁS POPULAR</span>}{plan === p.key && !p.popular && <span className="plan-chosen">ELEGIDO</span>}</div><div className="plan-price"><strong>{p.price}</strong><span>{p.period}</span></div><div className="plan-save">{p.save || '\u00a0'}</div><span className="plan-btn">{plan === p.key ? 'Plan seleccionado ✓' : 'Elegir plan'}</span></button></Reveal>)}
        </div>
        <Reveal><div className="pro-benefits">{[['01', 'Mods guardados', 'Crox recuerda los mods activos, sus valores y atajos entre sesiones.'], ['02', 'Impulso de juego adicional', 'Activar la demo Pro regala +5 Boosts para la cola de perfiles.'], ['03', 'In-game overlay · HUD local', 'Crox dibuja su HUD sobre la app. No inyecta controles en juegos de terceros.'], ['04', 'Rol de Discord · demo', 'Marcador visual de demostración: la asignación real necesita backend.'], ['05', 'Soporte prioritario · demo', 'Etiqueta local de demostración; no abre tickets externos.'], ['06', 'Sugerir ideas para mods', 'La biblioteca ya integra 400 mods reales de 13 juegos.']].map(([n, t, d]) => <div key={n} className="pro-benefit"><span>{n}</span><div><strong>{t}</strong><p>{d}</p></div></div>)}</div></Reveal>
      </div>
    </section>
  );
}

function Gallery() {
  const cats = useMemo(() => ['Todo', ...Array.from(new Set(GALLERY.map((g) => g.cat)))], []);
  const [cat, setCat] = useState('Todo');
  const [active, setActive] = useState(null);
  const items = cat === 'Todo' ? GALLERY : GALLERY.filter((g) => g.cat === cat);
  useEffect(() => {
    const onKey = (e) => { if (e.key === 'Escape') setActive(null); };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);
  return (
    <section className="section" id="galeria">
      <div className="container">
        <Reveal><div className="section-head"><span className="kicker">03 · Galería</span><h2>Así se ve <span className="grad-text">Crox 1.16.1</span> por dentro.</h2><p>Capturas reales de la aplicación de escritorio en ejecución. Haz clic en cualquier imagen para ampliarla.</p></div></Reveal>
        <Reveal><div className="filters" role="tablist" aria-label="Filtrar galería">{cats.map((c) => <button key={c} role="tab" aria-selected={cat === c} className={cat === c ? 'is-active' : ''} onClick={() => setCat(c)}>{c}</button>)}</div></Reveal>
        <div className="gallery-grid">
          {items.map((g, i) => <Reveal key={g.img} delay={(i % 3) * 70}><button className={`shot ${g.cat === 'Responsive' && g.img.includes('480') ? 'shot-tall' : ''}`} onClick={() => setActive(g)}><div className="shot-img"><img src={`./media/${g.img}`} alt={g.title} loading="lazy" /></div><div className="shot-info"><span>{g.cat}</span><strong>{g.title}</strong><p>{g.desc}</p></div></button></Reveal>)}
        </div>
      </div>
      {active && <div className="lightbox" role="dialog" aria-modal="true" aria-label={active.title} onClick={() => setActive(null)}><div className="lightbox-panel" onClick={(e) => e.stopPropagation()}><button className="lightbox-close" onClick={() => setActive(null)} aria-label="Cerrar">×</button><img src={`./media/${active.img}`} alt={active.title} /><div className="lightbox-caption"><span>{active.cat}</span><h3>{active.title}</h3><p>{active.desc}</p></div></div></div>}
    </section>
  );
}

function Architecture() {
  return (
    <section className="section section-alt" id="arquitectura">
      <div className="container">
        <Reveal><div className="section-head"><span className="kicker">04 · Arquitectura</span><h2>Rust de verdad, <span className="grad-text">sin capas de Electron</span>.</h2><p>El workspace se divide en tres crates con responsabilidades claras. La app nativa usa eframe/egui y renderiza directamente; esta portada es la única pieza JSX (React + Vite) y se compila a estático.</p></div></Reveal>
        <div className="arch-grid">
          <Reveal><div className="crate-card card"><span className="crate-tag">crates/crox-core</span><h3>Dominio y datos</h3><p>Modelo de estado y ajustes, 13 paletas, i18n, catálogo, persistencia JSON atómica, extracción del dataset real de trainers y sus 400 controles.</p><ul><li><code>model.rs</code> · AppState, ModEntry, AppSettings</li><li><code>real_trainers.rs</code> · dataset tipado + merge idempotente</li><li><code>catalog.rs</code> · plantilla y conexión con la biblioteca</li><li><code>storage.rs</code> · %APPDATA%\Crox\state.json</li></ul></div></Reveal>
          <Reveal delay={80}><div className="crate-card card"><span className="crate-tag">crates/crox-process</span><h3>Bibliotecas reales</h3><p>Descubrimiento de Steam y Epic Games en el equipo, lectura de manifiestos, detección de procesos y control seguro de sesiones.</p><ul><li><code>steam.rs</code> · manifiestos .acf y appmanifest</li><li><code>epic.rs</code> · .item + LauncherInstalled.dat</li><li>Tests con fixtures sintéticos</li><li>Sin inyección ni elevación</li></ul></div></Reveal>
          <Reveal delay={160}><div className="crate-card card"><span className="crate-tag">crates/crox-desktop</span><h3>Interfaz nativa</h3><p>Escena completa en egui: topbar, sidebar responsive, inicio, ficha, ajustes, paleta, Pro, mapas, clips, cola y HUD. 16 módulos organizados por función.</p><ul><li><code>ui/home.rs · topbar.rs · sidebar.rs</code></li><li><code>ui/game_detail.rs · settings.rs · pro.rs</code></li><li><code>ui/maps.rs · clips.rs · library.rs · queue.rs</code></li><li><code>art.rs</code> · texturas embebidas (cero descargas en runtime)</li></ul></div></Reveal>
        </div>
        <Reveal><div className="code-window card"><div className="code-bar"><span className="dot red" /><span className="dot yellow" /><span className="dot green" /><span>crates/crox-core/src/real_trainers.rs</span><span className="code-lang">Rust</span></div><pre><code><span className="c-key">pub fn</span> <span className="c-fn">merge_real_mods_into_game</span>(game: &amp;mut Game, steam_app_id: u32) -&gt; bool {'{'}<br />{'    '}<span className="c-key">let</span> Some(real) = real_mods_for_steam_app(steam_app_id) <span className="c-key">else</span> {'{'} <span className="c-key">return</span> false; {'}'};<br />{'    '}<span className="c-comment">// conserva toggles, valores y mods personalizados por uuid / nombre</span><br />{'    '}game.mods = real; <span className="c-key">true</span><br />{'}'}<br /><br /><span className="c-comment">// 13 trainers · 400 controles · 156 con descripción en español</span></code></pre></div></Reveal>
        <div className="metrics">{[['18', 'tests automáticos en verde'], ['0', 'warnings de compilación'], ['10.2 MB', 'binario release nativo'], ['3', 'crates Rust + 1 web JSX']].map(([n, label], i) => <Reveal key={label} delay={i * 70}><div className="metric"><strong>{n}</strong><span>{label}</span></div></Reveal>)}</div>
      </div>
    </section>
  );
}

function Download() {
  return (
    <section className="section download-section" id="descargas">
      <div className="download-glow" />
      <div className="container">
        <Reveal><div className="download-card card"><div className="dl-copy"><span className="kicker">05 · Descarga</span><h2>Lleva Crox 1.16.1 a tu <span className="grad-text">escritorio</span>.</h2><p>Instalador NSIS con acceso directo, protocolo <code>crox://</code> y desinstalador limpio, o archivo portable. Windows 10/11 de 64 bits. No necesita permisos de administrador.</p><div className="hero-cta"><a className="btn btn-primary" href="https://github.com/Dreftian/Crox/releases/download/v1.16.1/Crox-Setup-1.16.1.exe">Descargar instalador 1.16.1 <span>↓</span></a><a className="btn btn-ghost" href="https://github.com/Dreftian/Crox/releases/download/v1.16.1/Crox-1.16.1-portable-win64.zip">ZIP portable <span>↗</span></a></div><p className="dl-note">Los artefactos se publican en GitHub Releases. La app se instala en <code>%LOCALAPPDATA%\Crox</code>; tus datos viven en <code>%APPDATA%\Crox\state.json</code>.</p></div><div className="dl-side"><div className="dl-row"><span>Versión</span><strong>1.16.1</strong></div><div className="dl-row"><span>Plataforma</span><strong>Windows x64</strong></div><div className="dl-row"><span>Runtime</span><strong>Rust + egui</strong></div><div className="dl-row"><span>Instalador</span><strong>~15 MB</strong></div><a className="btn btn-ghost" href="https://github.com/Dreftian/Crox" target="_blank" rel="noreferrer">Repositorio Dreftian/Crox <span>↗</span></a></div></div></Reveal>
      </div>
    </section>
  );
}

function Footer() {
  return (
    <footer className="footer">
      <div className="container footer-grid">
        <div><Logo /><p>Crox es un proyecto independiente escrito en Rust. No está afiliado a Wand, WeMod ni a los editores de los juegos mostrados.</p></div>
        <div className="foot-links"><a href="https://github.com/Dreftian/Crox">GitHub</a><a href="https://github.com/Dreftian/Crox/blob/main/LICENSE">Licencia MIT</a><a href="https://github.com/Dreftian/Crox/blob/main/docs/ARCHITECTURE.md">Arquitectura</a><a href="https://github.com/Dreftian/Crox/blob/main/docs/DATA_PROVENANCE.md">Procedencia de datos</a></div>
      </div>
      <div className="container footer-bottom"><span>© 2026 Dreftian · Crox 1.16.1</span><span>Arte de juegos © sus respectivos editores · Fuentes Inter (OFL)</span></div>
    </footer>
  );
}

export default function App() {
  return (<div className="site"><Nav /><main><Hero /><Stats /><Features /><Mods /><ProSection /><Gallery /><Architecture /><Download /></main><Footer /></div>);
}
