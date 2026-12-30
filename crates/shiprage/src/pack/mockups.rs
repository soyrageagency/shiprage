//! Brand mockups drawn as vector scenes at 1600 × 1200: business cards, social,
//! signage, stationery and the website. Missing contact data shows as neutral bars,
//! never as invented names or numbers.

use std::fmt::Write;

use super::brand::mix;
use super::color::Rgb;
use super::i18n::L;
use super::pages::{Ctx, strip_scheme};

const OPEN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="1200" viewBox="0 0 1600 1200">"#;

/// (file name, caption, SVG)
pub fn all(c: &Ctx) -> Vec<(&'static str, &'static str, String)> {
    vec![
        ("business-cards", c.label(L::MkCards), cards(c)),
        ("social-media", c.label(L::MkSocial), social(c)),
        ("storefront", c.label(L::MkStore), storefront(c)),
        ("stationery", c.label(L::MkStationery), stationery(c)),
        ("website", c.label(L::MkWebsite), website(c)),
    ]
}

/// Soft contact shadow under a shape.
fn shadow_filter(id: &str, blur: f32, opacity: f32) -> String {
    format!(
        r#"<filter id="{id}" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="{blur}"/><feComponentTransfer><feFuncA type="linear" slope="{opacity}"/></feComponentTransfer></filter>"#
    )
}

/// Studio backdrop: tinted surface with a gentle light falloff.
fn backdrop(id: &str, base: Rgb) -> String {
    let light = mix(base, Rgb(255, 255, 255), 0.18).hex();
    let dark = mix(base, Rgb(0, 0, 0), 0.12).hex();
    format!(
        r#"<radialGradient id="{id}" cx="30%" cy="20%" r="95%"><stop offset="0" stop-color="{light}"/><stop offset="1" stop-color="{dark}"/></radialGradient><rect width="1600" height="1200" fill="url(#{id})"/>"#
    )
}

fn bar(x: f32, y: f32, w: f32, h: f32, fill: Rgb, opacity: f32) -> String {
    format!(
        r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="{}" opacity="{opacity}"/>"#,
        fill.hex(),
        r = h / 2.0
    )
}

/// Contact line or a neutral bar when the field is empty.
fn field(c: &Ctx, x: f32, y: f32, value: &str, size: f32, weight: u16, fill: Rgb, bar_w: f32) -> String {
    if value.trim().is_empty() {
        bar(x, y - size * 0.7, bar_w, size * 0.62, fill, 0.18)
    } else {
        c.m_text(x, y, value, c.m_body(), size, weight, fill, "")
    }
}

/// Business card with bleed, in millimetres.
pub const CARD: (f32, f32) = (91.0, 61.0);

/// Front and back, from the brand's own files or set from its logo and contact data.
pub fn card_art(c: &Ctx) -> anyhow::Result<[String; 2]> {
    if let [front, back] = &c.b.cards[..] {
        return Ok([super::read(front)?, super::read(back)?]);
    }
    anyhow::ensure!(c.b.cards.is_empty(), "`cards` in brand.json needs two files: front and back");
    let (p, k) = (c.p, &c.b.contact);
    let open = r#"<svg xmlns="http://www.w3.org/2000/svg" width="91" height="61" viewBox="0 0 910 610">"#;
    let sheet = |fill: Rgb| format!(r#"{open}<rect width="910" height="610" fill="{}"/>"#, fill.hex());

    // Front: the logo, cropped by the card itself. A small centred logo is what every card has.
    let front = sheet(p.primary) + &c.logo.place_full(Some(p.on(p.primary)), 90.0, 330.0, 560.0, 190.0).0 + "</svg>";

    let (df, dw) = c.m_display();
    let mut back = sheet(p.paper);
    back += &if k.person.is_empty() {
        bar(90.0, 104.0, 330.0, 34.0, p.ink, 0.16)
    } else {
        c.m_text(88.0, 138.0, &k.person, df, 50.0, dw, p.ink, "")
    };
    back += &field(c, 90.0, 176.0, &k.role, 23.0, 400, mix(p.ink, p.paper, 0.35), 200.0);
    let lines: Vec<&String> =
        [&k.phone, &k.email, &k.website, &k.address].into_iter().filter(|v| !v.is_empty()).collect();
    if lines.is_empty() {
        back += &(bar(90.0, 466.0, 210.0, 15.0, p.ink, 0.16) + &bar(90.0, 500.0, 280.0, 15.0, p.ink, 0.16));
    }
    for (i, value) in lines.iter().enumerate() {
        let y = 512.0 - (lines.len() - 1 - i) as f32 * 32.0;
        back += &c.m_text(90.0, y, value, c.m_body(), 23.0, 400, p.ink, "");
    }
    back += &c.logo.place_full(None, 640.0, 452.0, 180.0, 68.0).0;
    Ok([front, back + "</svg>"])
}

/// The card as it is after the cut.
pub fn trimmed(svg: &str) -> String {
    let data = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, svg);
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="850" height="550"><image x="-30" y="-30" width="910" height="610" href="data:image/svg+xml;base64,{data}"/></svg>"#
    )
}

fn cards(c: &Ctx) -> String {
    let p = c.p;
    let mut s = String::from(OPEN);
    s += &backdrop("bgc", mix(p.paper, p.ink, 0.12));
    s += &shadow_filter("shc", 22.0, 0.35);
    let (cw, ch) = (700.0, 420.0);

    // Back: contact side on paper.
    let k = &c.b.contact;
    let mut back = format!(r#"<rect width="{cw}" height="{ch}" rx="10" fill="{}"/>"#, p.paper.hex());
    back += &c.logo.place_full(None, 56.0, 50.0, 220.0, 60.0).0;
    let (df, dw) = c.m_display();
    back += &if k.person.is_empty() {
        bar(56.0, 220.0, 260.0, 26.0, p.ink, 0.16)
    } else {
        c.m_text(56.0, 244.0, &k.person, df, 36.0, dw, p.ink, "")
    };
    back += &field(c, 56.0, 282.0, &k.role, 20.0, 400, mix(p.ink, p.paper, 0.4), 160.0);
    back += &field(c, 56.0, 340.0, &k.phone, 19.0, 500, p.ink, 180.0);
    back += &field(c, 56.0, 370.0, if k.email.is_empty() { &k.website } else { &k.email }, 19.0, 500, p.ink, 240.0);
    let _ = write!(
        s,
        r#"<g transform="translate(250 230) rotate(-7)"><rect x="18" y="34" width="{cw}" height="{ch}" rx="10" fill="black" filter="url(#shc)"/>{back}</g>"#
    );

    // Front: logo reversed on the primary colour.
    let mut front = format!(r#"<rect width="{cw}" height="{ch}" rx="10" fill="{}"/>"#, p.primary.hex());
    front += &c.logo.place_full(Some(p.on(p.primary)), 150.0, 140.0, 400.0, 140.0).0;
    let _ = write!(
        s,
        r#"<g transform="translate(700 560) rotate(5)"><rect x="18" y="34" width="{cw}" height="{ch}" rx="10" fill="black" filter="url(#shc)"/>{front}</g>"#
    );
    s + "</svg>"
}

fn social(c: &Ctx) -> String {
    let p = c.p;
    let on = p.on(p.primary);
    let mut s = String::from(OPEN);
    s += &backdrop("bgs", mix(p.accent, p.paper, 0.55));
    s += &shadow_filter("shs", 30.0, 0.4);
    let (df, dw) = c.m_display();

    // Phone with a profile and one post.
    let (px, py, pw, ph) = (250.0, 60.0, 560.0, 1080.0);
    let _ = write!(
        s,
        r#"<rect x="{}" y="{}" width="{pw}" height="{ph}" rx="80" fill="black" filter="url(#shs)"/>"#,
        px + 10.0,
        py + 40.0
    );
    let _ = write!(s, r#"<rect x="{px}" y="{py}" width="{pw}" height="{ph}" rx="80" fill="rgb(18,18,20)"/>"#);
    let (sx, sy, sw) = (px + 22.0, py + 22.0, pw - 44.0);
    let _ = write!(s, r##"<rect x="{sx}" y="{sy}" width="{sw}" height="{}" rx="60" fill="white"/>"##, ph - 44.0);
    let _ = write!(s, r#"<circle cx="{}" cy="{}" r="36" fill="{}"/>"#, sx + 70.0, sy + 120.0, p.primary.hex());
    s += &c.logo.place(&c.logo.icon, Some(on), sx + 48.0, sy + 98.0, 44.0, 44.0);
    s += &c.m_text(sx + 122.0, sy + 116.0, &c.b.name, c.m_body(), 24.0, 700, Rgb(17, 17, 17), "");
    s += &bar(sx + 122.0, sy + 130.0, 140.0, 14.0, Rgb(17, 17, 17), 0.15);
    let post_y = sy + 186.0;
    let _ = write!(s, r#"<rect x="{sx}" y="{post_y}" width="{sw}" height="{sw}" fill="{}"/>"#, p.primary.hex());
    let line = if c.b.tagline.is_empty() { c.b.name.clone() } else { c.b.tagline.clone() };
    s += &c.m_para(sx + 44.0, post_y + 120.0, sw - 88.0, &line, df, 50.0, dw, 1.1, on).0;
    s += &c.logo.place_full(Some(on), sx + 44.0, post_y + sw - 90.0, 160.0, 46.0).0;
    for i in 0..3 {
        let _ = write!(
            s,
            r##"<circle cx="{}" cy="{}" r="15" fill="none" stroke="rgb(17,17,17)" stroke-width="3"/>"##,
            sx + 50.0 + i as f32 * 52.0,
            post_y + sw + 50.0
        );
    }
    s += &bar(sx + 36.0, post_y + sw + 96.0, sw - 120.0, 16.0, Rgb(17, 17, 17), 0.14);
    s += &bar(sx + 36.0, post_y + sw + 126.0, sw - 220.0, 16.0, Rgb(17, 17, 17), 0.1);

    // Story card beside it.
    let mut story = format!(r#"<rect width="400" height="711" rx="28" fill="{}"/>"#, p.ink.hex());
    story += &c.logo.place(&c.logo.icon, Some(p.on(p.ink)), 110.0, 210.0, 180.0, 180.0);
    story += &c.m_text(200.0, 480.0, &c.b.name, df, 34.0, dw, p.on(p.ink), r#"text-anchor="middle""#);
    story += &bar(40.0, 30.0, 320.0, 6.0, p.on(p.ink), 0.5);
    let _ = write!(
        s,
        r#"<g transform="translate(940 250) rotate(4)"><rect x="12" y="40" width="400" height="711" rx="28" fill="black" filter="url(#shs)"/>{story}</g>"#
    );
    s + "</svg>"
}

fn storefront(c: &Ctx) -> String {
    let p = c.p;
    let mut s = String::from(OPEN);
    let wall = mix(p.paper, p.ink, 0.06);
    let _ = write!(
        s,
        r#"<linearGradient id="wall" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient><rect width="1600" height="1200" fill="url(#wall)"/>"#,
        mix(wall, Rgb(255, 255, 255), 0.2).hex(),
        mix(wall, Rgb(0, 0, 0), 0.08).hex()
    );
    s += &shadow_filter("shf", 16.0, 0.35);
    // Fascia.
    let _ = write!(
        s,
        r##"<rect x="180" y="250" width="1240" height="210" fill="black" filter="url(#shf)" transform="translate(0 18)"/>"##
    );
    let _ = write!(s, r#"<rect x="180" y="250" width="1240" height="210" fill="{}"/>"#, p.primary.hex());
    s += &c.logo.place_full(Some(p.on(p.primary)), 420.0, 295.0, 760.0, 120.0).0;
    // Glazing with mullions and a door.
    let glass = mix(p.ink, Rgb(0, 0, 0), 0.25);
    let _ = write!(
        s,
        r#"<linearGradient id="gl" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{a}"/><stop offset="0.55" stop-color="{b}"/><stop offset="1" stop-color="{a}"/></linearGradient><rect x="180" y="460" width="1240" height="640" fill="url(#gl)"/>"#,
        a = glass.hex(),
        b = mix(glass, Rgb(255, 255, 255), 0.12).hex()
    );
    for x in [520.0, 860.0, 1100.0] {
        let _ = write!(
            s,
            r#"<rect x="{x}" y="460" width="14" height="640" fill="{}"/>"#,
            mix(p.ink, Rgb(0, 0, 0), 0.4).hex()
        );
    }
    let _ = write!(
        s,
        r#"<rect x="874" y="560" width="226" height="540" fill="none" stroke="{}" stroke-width="8"/>"#,
        mix(p.ink, Rgb(0, 0, 0), 0.4).hex()
    );
    let _ = write!(s, r#"<rect x="1066" y="790" width="10" height="90" rx="5" fill="{}"/>"#, p.paper.hex());
    // Window decal: the symbol, small, in paper colour.
    s += &format!(r#"<g opacity="0.85">{}</g>"#, c.logo.place(&c.logo.icon, Some(p.paper), 300.0, 640.0, 120.0, 120.0));
    // Hanging blade sign.
    let _ = write!(s, r#"<rect x="1440" y="300" width="120" height="10" fill="{}"/>"#, p.ink.hex());
    let _ = write!(
        s,
        r#"<circle cx="1500" cy="420" r="96" fill="{}" stroke="{}" stroke-width="6"/>"#,
        p.paper.hex(),
        p.ink.hex()
    );
    s += &c.logo.place(&c.logo.icon, Some(p.logo), 1450.0, 370.0, 100.0, 100.0);
    // Pavement.
    let _ =
        write!(s, r#"<rect x="0" y="1100" width="1600" height="100" fill="{}"/>"#, mix(wall, Rgb(0, 0, 0), 0.25).hex());
    s + "</svg>"
}

fn stationery(c: &Ctx) -> String {
    let p = c.p;
    let k = &c.b.contact;
    let mut s = String::from(OPEN);
    s += &backdrop("bgt", mix(p.paper, p.ink, 0.16));
    s += &shadow_filter("sht", 20.0, 0.3);
    let white = mix(p.paper, Rgb(255, 255, 255), 0.6);
    let grey = mix(p.ink, white, 0.4);

    // Envelope behind.
    let mut env = format!(r#"<rect width="760" height="380" fill="{}"/>"#, white.hex());
    env += &c.logo.place_full(None, 40.0, 36.0, 170.0, 44.0).0;
    env += &format!(
        r#"<path d="M0 0 L380 200 L760 0" fill="none" stroke="{}" stroke-width="2" opacity="0.25"/>"#,
        grey.hex()
    );
    let _ = write!(
        s,
        r##"<g transform="translate(760 180) rotate(8)"><rect x="14" y="30" width="760" height="380" fill="black" filter="url(#sht)"/>{env}</g>"##
    );

    // Letterhead.
    let (lw, lh) = (620.0, 877.0);
    let mut sheet = format!(r#"<rect width="{lw}" height="{lh}" fill="{}"/>"#, white.hex());
    sheet += &c.logo.place_full(None, 56.0, 56.0, 190.0, 52.0).0;
    sheet += &bar(56.0, 190.0, 160.0, 12.0, grey, 0.35);
    for (i, w) in [500.0, 480.0, 508.0, 420.0, 0.0, 500.0, 490.0, 360.0].iter().enumerate() {
        if *w > 0.0 {
            sheet += &bar(56.0, 260.0 + i as f32 * 30.0, *w, 10.0, grey, 0.22);
        }
    }
    let _ = write!(
        sheet,
        r#"<rect x="56" y="{}" width="{}" height="2" fill="{}"/>"#,
        lh - 96.0,
        lw - 112.0,
        p.primary.hex()
    );
    let foot = [k.address.as_str(), k.phone.as_str(), if k.website.is_empty() { &k.email } else { &k.website }];
    let mut x = 56.0;
    for f in foot {
        sheet += &field(c, x, lh - 60.0, f, 12.0, 500, grey, 120.0);
        x += 180.0;
    }
    let _ = write!(
        s,
        r##"<g transform="translate(300 170) rotate(-4)"><rect x="16" y="34" width="{lw}" height="{lh}" fill="black" filter="url(#sht)"/>{sheet}</g>"##
    );

    // A card on top.
    let mut card = format!(r#"<rect width="350" height="210" rx="6" fill="{}"/>"#, p.primary.hex());
    card += &c.logo.place_full(Some(p.on(p.primary)), 60.0, 70.0, 230.0, 70.0).0;
    let _ = write!(
        s,
        r##"<g transform="translate(1000 760) rotate(-12)"><rect x="10" y="22" width="350" height="210" rx="6" fill="black" filter="url(#sht)"/>{card}</g>"##
    );
    s + "</svg>"
}

fn website(c: &Ctx) -> String {
    let p = c.p;
    let mut s = String::from(OPEN);
    s += &backdrop("bgw", mix(p.primary, p.paper, 0.75));
    s += &shadow_filter("shw", 34.0, 0.35);
    let (x, y, w, h) = (120.0, 140.0, 1360.0, 920.0);
    let _ = write!(
        s,
        r##"<rect x="{}" y="{}" width="{w}" height="{h}" rx="22" fill="black" filter="url(#shw)"/>"##,
        x + 10.0,
        y + 40.0
    );
    let _ = write!(s, r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="22" fill="{}"/>"#, p.paper.hex());
    // Window bar with neutral dots and the address.
    let chrome = mix(p.paper, p.ink, 0.08);
    let _ = write!(
        s,
        r#"<path d="M{x} {y2} V{yr} a22 22 0 0 1 22 -22 H{xr} a22 22 0 0 1 22 22 V{y2} Z" fill="{}"/>"#,
        chrome.hex(),
        y2 = y + 62.0,
        yr = y + 22.0,
        xr = x + w - 22.0
    );
    for i in 0..3 {
        let _ = write!(
            s,
            r#"<circle cx="{}" cy="{}" r="8" fill="{}"/>"#,
            x + 36.0 + i as f32 * 28.0,
            y + 31.0,
            mix(p.ink, p.paper, 0.6).hex()
        );
    }
    // No website yet: leave the address bar empty instead of making up a domain.
    let domain = strip_scheme(&c.b.contact.website);
    let _ = write!(
        s,
        r#"<rect x="{}" y="{}" width="440" height="34" rx="17" fill="{}"/>"#,
        x + w / 2.0 - 220.0,
        y + 14.0,
        p.paper.hex()
    );
    s += &c.m_text(
        x + w / 2.0,
        y + 37.0,
        &domain,
        c.m_body(),
        15.0,
        500,
        mix(p.ink, p.paper, 0.35),
        r#"text-anchor="middle""#,
    );

    // Navigation.
    let top = y + 62.0;
    s += &c.logo.place_full(None, x + 60.0, top + 34.0, 180.0, 44.0).0;
    for i in 0..3 {
        s += &bar(x + w - 570.0 + i as f32 * 110.0, top + 52.0, 76.0, 10.0, p.ink, 0.3);
    }
    let _ = write!(
        s,
        r#"<rect x="{}" y="{}" width="150" height="46" rx="23" fill="{}"/>"#,
        x + w - 210.0,
        top + 34.0,
        p.primary.hex()
    );
    s += &arrow(x + w - 135.0, top + 57.0, p.on(p.primary));

    // Hero copy and button.
    let (df, dw) = c.m_display();
    let headline = if c.b.tagline.is_empty() { c.b.name.clone() } else { c.b.tagline.clone() };
    let (hero, hy) = c.m_para(x + 60.0, top + 250.0, 640.0, &headline, df, 72.0, dw, 1.05, p.ink);
    s += &hero;
    let sub = if c.b.essence.is_empty() { String::new() } else { c.b.essence.clone() };
    let (sub, sy) = c.m_para(x + 60.0, hy + 20.0, 560.0, &sub, c.m_body(), 22.0, 400, 1.45, mix(p.ink, p.paper, 0.3));
    s += &sub;
    let by = sy.min(top + 740.0) + 20.0;
    let label = c.b.cta.trim();
    let bw = if label.is_empty() { 120.0 } else { c.r.text_width(label, c.m_body(), 20.0, 600) + 120.0 };
    let _ =
        write!(s, r#"<rect x="{}" y="{by}" width="{bw}" height="64" rx="32" fill="{}"/>"#, x + 60.0, p.primary.hex());
    if label.is_empty() {
        s += &arrow(x + 120.0, by + 32.0, p.on(p.primary));
    } else {
        s += &c.m_text(x + 96.0, by + 39.0, label, c.m_body(), 20.0, 600, p.on(p.primary), "");
        s += &arrow(x + 60.0 + bw - 46.0, by + 32.0, p.on(p.primary));
    }

    // Image area: brand gradient with the symbol.
    let (ix, iy, iw, ih) = (x + 780.0, top + 130.0, 520.0, 660.0);
    let _ = write!(
        s,
        r#"<linearGradient id="hero" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient><rect x="{ix}" y="{iy}" width="{iw}" height="{ih}" rx="18" fill="url(#hero)"/>"#,
        p.primary.hex(),
        mix(p.primary, p.accent, 0.7).hex()
    );
    s += &format!(
        r#"<g opacity="0.22">{}</g>"#,
        c.logo.place(&c.logo.icon, Some(p.on(p.primary)), ix + 90.0, iy + 160.0, iw - 180.0, iw - 180.0)
    );
    s + "</svg>"
}

fn arrow(cx: f32, cy: f32, fill: Rgb) -> String {
    format!(
        r#"<path d="M{a} {cy} H{b} M{c} {d} L{b} {cy} L{c} {e}" fill="none" stroke="{}" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round"/>"#,
        fill.hex(),
        a = cx - 14.0,
        b = cx + 14.0,
        c = cx + 4.0,
        d = cy - 10.0,
        e = cy + 10.0
    )
}
