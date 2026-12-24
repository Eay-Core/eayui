//! `Pricing` section blocks (`indices 280..=287`):
//! - `Toggles and calculators` — Billing Toggle, Seat Slider, Usage Calculator, Currency Switcher
//! - `Plans and tiers` — Recommended Tier, Single Plan, Enterprise Tiers
//! - `Comparison` — Feature Matrix

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use crate::blocks::navbar::{flag, key, pick, set, toggle};
use eayui_components::{Icon, IconKind, ui};
use eayui_core::{
    CursorStyle, EayTheme, NodeId, Rgba, UiArena, auto_drag_action, auto_step_action,
};

#[path = "pricing_plans.rs"]
mod plans;

#[path = "pricing_calc.rs"]
mod calc;

const WIDGETS: &[&str] = &["card", "button", "badge", "slider", "toggle"];
const FAQS: &[(&str, &str)] = &[
    (
        "How are the prices animated?",
        "Each displayed amount goes through `arena.animate_spring(key, target)`, so switching billing period, currency or seat count rolls the number to its new value instead of jumping. Reduced motion snaps it instantly.",
    ),
    STD_FAQ_THEME,
    STD_FAQ_RESPONSIVE,
];

macro_rules! pr {
    ($idx:expr, $slug:expr, $short:expr, $title:expr, $sub:expr, $sum:expr) => {
        BlockEntry {
            index: $idx,
            slug: $slug,
            short_name: $short,
            title: $title,
            category: BlockCategory::Pricing,
            subgroup: $sub,
            summary: $sum,
            overview: $sum,
            widgets: WIDGETS,
            faqs: FAQS,
        }
    };
}

/// Catalog entries owned by this file.
#[rustfmt::skip]
pub(super) const ENTRIES: &[BlockEntry] = &[
    pr!(280, "pricing-billing-toggle", "Billing Toggle", "Monthly / Yearly Pricing", "Toggles and calculators",
        "Monthly / yearly switch with a save-20% badge; prices roll to their new value."),
    pr!(281, "pricing-seat-slider", "Seat Slider", "Seat Slider Pricing", "Toggles and calculators",
        "Drag to pick a team size; volume discounts kick in at 25 and 50 seats."),
    pr!(282, "pricing-usage-calculator", "Usage Calculator", "Usage-Based Pricing Calculator", "Toggles and calculators",
        "Steppers for requests, storage and seats with a live itemised monthly estimate."),
    pr!(283, "pricing-currency", "Currency Switcher", "Currency Switcher Pricing", "Toggles and calculators",
        "Three tiers priced in USD, EUR or IDR with locale-style number grouping."),
    pr!(284, "pricing-recommended", "Recommended Tier", "Recommended Tier Pricing", "Plans and tiers",
        "Three tiers with a highlighted most-popular plan, hover lift and selectable cards."),
    pr!(285, "pricing-single-plan", "Single Plan", "Single Plan Pricing", "Plans and tiers",
        "One plan, every feature listed, with an optional priority-support add-on."),
    pr!(286, "pricing-enterprise", "Enterprise Tiers", "Enterprise Contact Pricing", "Plans and tiers",
        "Two self-serve tiers beside an enterprise card that confirms a sales request in place."),
    pr!(287, "pricing-feature-matrix", "Feature Matrix", "Compact Feature Matrix", "Comparison",
        "Dense plan comparison with an only-differences filter and a highlighted column."),
];

/// Renders Pricing block `index` at preview width `w` (`None` if not owned here).
pub(super) fn render(app: &DocsApp, arena: &mut UiArena, index: usize, w: f32) -> Option<NodeId> {
    let t = &app.theme;
    let narrow = w < 640.0;
    let body = match index {
        280 => billing_toggle(arena, t, index, narrow),
        281 => calc::seat_slider(arena, t, index),
        282 => calc::usage_calculator(arena, t, index, narrow),
        283 => currency(arena, t, index, narrow),
        284 => plans::recommended(arena, t, index, narrow),
        285 => plans::single(arena, t, index, narrow),
        286 => plans::enterprise(arena, t, index, narrow),
        287 => plans::matrix(arena, t, index),
        _ => return None,
    };
    Some(ui!(arena, t =>
        Column(
            w_full,
            rounded: t.radius.lg,
            border: (1.0, t.colors.border),
            bg: t.colors.canvas,
            clip,
            children: [body],
        )
    ))
}

// ── Shared data & helpers ───────────────────────────────────────────────────

/// `(name, monthly USD, blurb, features)`.
type Tier = (&'static str, f32, &'static str, [&'static str; 4]);

const TIERS: [Tier; 3] = [
    (
        "Starter",
        9.0,
        "For solo builders",
        [
            "1 project",
            "5 GB storage",
            "Community support",
            "Basic analytics",
        ],
    ),
    (
        "Team",
        29.0,
        "For growing teams",
        [
            "Unlimited projects",
            "100 GB storage",
            "Email support",
            "Shared dashboards",
        ],
    ),
    (
        "Scale",
        79.0,
        "For many teams",
        [
            "Everything in Team",
            "1 TB storage",
            "SSO and audit log",
            "Priority support",
        ],
    ),
];

/// Groups the integer part of `n` with `sep` every three digits.
fn grouped(n: u64, sep: char) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(ch);
    }
    out
}

/// Formats a USD `amount` in currency `cur` (`0` USD, `1` EUR, `2` IDR).
fn money(amount_usd: f32, cur: usize) -> String {
    match cur {
        1 => format!("€{}", grouped((amount_usd * 0.92).round() as u64, '.')),
        // Rupiah prices are rounded to the nearest thousand.
        2 => format!(
            "Rp {}",
            grouped(
                ((amount_usd * 16_200.0) / 1000.0).round() as u64 * 1000,
                '.'
            )
        ),
        _ => format!("${}", grouped(amount_usd.round() as u64, ',')),
    }
}

/// Segmented switch writing `slot`.
fn seg(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    slot: u64,
    labels: &[&str],
    active: usize,
) -> NodeId {
    let c = &t.colors;
    ui!(arena, t =>
        Row(
            p: 3.0,
            rounded: t.radius.full,
            bg: c.elevated,
            children: [
                for (i, l) in labels.iter().enumerate() {
                    let on = i == active;
                    Row(
                        px: 14.0,
                        py: 5.0,
                        rounded: t.radius.full,
                        cursor: CursorStyle::Pointer,
                        on_click: set(index, slot, i),
                        if on { bg: c.surface, border: (1.0, c.border), shadow_sm },
                        child: Text(
                            *l,
                            color: if on { c.text } else { c.text_muted },
                            size: 12.5,
                            weight: Medium,
                            no_wrap,
                        ),
                    )
                }
            ],
        )
    )
}

/// Small rounded label.
fn tag(arena: &mut UiArena, t: &EayTheme, label: &str, fg: Rgba, bg: Rgba) -> NodeId {
    ui!(arena, t =>
        Row(
            px: 8.0,
            py: 2.0,
            rounded: t.radius.full,
            bg: bg,
            child: Text(label, color: fg, size: 11.0, weight: Medium, no_wrap),
        )
    )
}

/// Inputs for [`tier_card`].
struct Card<'a> {
    name: &'a str,
    price: String,
    period: &'a str,
    blurb: &'a str,
    features: &'a [&'a str],
    highlight: bool,
    badge: Option<&'a str>,
    cta: &'a str,
    action: Option<eayui_core::Action>,
}

/// Tier card; `highlight` adds an accent ring and filled CTA.
fn tier_card(arena: &mut UiArena, t: &EayTheme, card: Card<'_>) -> NodeId {
    let c = &t.colors;
    let name = ui!(arena, t => Text(card.name, color: c.text, size: 14.0, weight: SemiBold));
    let (fg, bg) = if card.highlight {
        (c.on_accent, c.accent)
    } else {
        (c.text, c.elevated)
    };
    ui!(arena, t =>
        Column(
            grow: 1.0,
            basis_0,
            min_w: 0.0,
            gap: 8.0,
            p: 18.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (
                if card.highlight { 1.5 } else { 1.0 },
                if card.highlight { c.accent } else { c.border },
            ),
            children: [
                match card.badge {
                    Some(b) => Row(
                        w_full,
                        items_center,
                        justify_between,
                        children: [
                            name,
                            tag(arena, t, b, c.on_accent, c.accent),
                        ],
                    ),
                    None => name,
                }
                Text(card.blurb, color: c.text_muted, size: 12.5),
                Row(
                    items_end,
                    gap: 4.0,
                    children: [
                        Text(card.price, color: c.text, size: 28.0, weight: SemiBold, no_wrap),
                        Text(card.period, color: c.text_muted, size: 12.0),
                    ],
                ),
                for f in card.features {
                    Row(
                        items_center,
                        gap: 7.0,
                        children: [
                            Icon(IconKind::Check, size: 13.0, color: c.success),
                            Text(*f, color: c.text_secondary, size: 12.5),
                        ],
                    )
                }
                Container(h: 4.0),
                Row(
                    w_full,
                    justify_center,
                    py: 8.0,
                    rounded: t.radius.md,
                    bg: bg,
                    if let Some(a) = card.action {
                        cursor: CursorStyle::Pointer,
                        press_scale: 0.98,
                        on_click: a,
                    },
                    child: Text(card.cta, color: fg, size: 13.0, weight: Medium, no_wrap),
                ),
            ],
        )
    )
}

/// Row of cards that stacks on narrow previews.
fn cards_row(arena: &mut UiArena, cards: Vec<NodeId>, narrow: bool) -> NodeId {
    ui!(arena =>
        Container(
            w_full,
            gap: 12.0,
            if narrow { col } else { row, items_stretch },
            children: [..cards],
        )
    )
}

/// Padded section with an optional centred header.
fn section(
    arena: &mut UiArena,
    t: &EayTheme,
    title: &str,
    sub: &str,
    mut kids: Vec<NodeId>,
) -> NodeId {
    let c = &t.colors;
    let header = ui!(arena, t =>
        Column(
            w_full,
            items_center,
            gap: 6.0,
            children: [
                Text(title, color: c.text, size: 22.0, weight: SemiBold),
                Text(sub, color: c.text_muted, size: 13.5),
            ],
        )
    );
    kids.insert(0, header);
    ui!(arena, t => Column(w_full, items_center, p: 24.0, gap: 16.0, children: [..kids]))
}

// ── Toggles and calculators ────────────────────────────────────────────────

fn billing_toggle(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    let c = &t.colors;
    let yearly = pick(arena, index, 0, 2, 0) == 1;
    let top = ui!(arena, t =>
        Row(
            items_center,
            gap: 10.0,
            children: [
                seg(arena, t, index, 0, &["Monthly", "Yearly"], usize::from(yearly)),
                tag(arena, t, "Save 20%", c.success, c.success.with_alpha(0.14)),
            ],
        )
    );
    let cards: Vec<NodeId> = TIERS
        .iter()
        .enumerate()
        .map(|(i, (name, monthly, blurb, feats))| {
            let target = if yearly { monthly * 0.8 } else { *monthly };
            let shown = arena.animate_spring(key(index, 20 + i as u64), target);
            tier_card(
                arena,
                t,
                Card {
                    name,
                    price: format!("${shown:.0}"),
                    period: if yearly {
                        "/mo, billed yearly"
                    } else {
                        "/month"
                    },
                    blurb,
                    features: feats,
                    highlight: i == 1,
                    badge: (i == 1).then_some("Popular"),
                    cta: "Choose plan",
                    action: Some(set(index, 1, i + 1)),
                },
            )
        })
        .collect();
    let row = cards_row(arena, cards, narrow);
    section(
        arena,
        t,
        "Simple pricing that grows with you",
        "Switch to yearly billing and keep two months free.",
        vec![top, row],
    )
}

fn currency(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    let cur = pick(arena, index, 0, 3, 0);
    let switch = seg(arena, t, index, 0, &["USD", "EUR", "IDR"], cur);
    let cards: Vec<NodeId> = TIERS
        .iter()
        .enumerate()
        .map(|(i, (name, monthly, blurb, feats))| {
            tier_card(
                arena,
                t,
                Card {
                    name,
                    price: money(*monthly, cur),
                    period: "/month",
                    blurb,
                    features: &feats[..3],
                    highlight: i == 1,
                    badge: None,
                    cta: "Start trial",
                    action: Some(set(index, 1, i + 1)),
                },
            )
        })
        .collect();
    let row = cards_row(arena, cards, narrow);
    section(
        arena,
        t,
        "Priced for where you are",
        "Local currency, taxes calculated at checkout.",
        vec![switch, row],
    )
}

#[cfg(test)]
mod tests {
    use super::{ENTRIES, grouped, money};

    #[test]
    fn money_groups_digits_per_currency() {
        assert_eq!(grouped(1_234_567, ','), "1,234,567");
        assert_eq!(grouped(999, '.'), "999");
        assert_eq!(money(29.0, 0), "$29");
        assert_eq!(money(29.0, 1), "€27");
        assert_eq!(money(29.0, 2), "Rp 470.000");
        assert_eq!(ENTRIES.len(), 8);
    }
}
