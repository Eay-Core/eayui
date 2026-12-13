//! Modal and inspector drawer overlays for the financial dashboard example.

use eayui_components::{
    AlertBanner, Badge, BadgeTone, Button, ButtonVariant, ControlSize, Modal, Separator,
    SplitDrawer, TextInput, format_number, ui,
};
use eayui_core::{EayTheme, NodeId, UiArena};

use crate::{
    ACT_CLOSE_DRAWER, ACT_CLOSE_TRANSFER, ACT_CONFIRM_TRANSFER, ACT_FOCUS_AMOUNT,
    ACT_FOCUS_RECIPIENT, ACT_SETTLE_ENTRY, ACT_TX_CAT_BASE, ACT_TX_MODE_DEPOSIT, ACT_TX_MODE_SEND,
    ACT_VOID_ENTRY, FinancialApp, FocusTarget, SCROLL_DRAWER, TX_CATEGORIES,
};

pub(crate) fn transfer_modal(
    app: &FinancialApp,
    arena: &mut UiArena,
    t: &EayTheme,
) -> Option<NodeId> {
    if !app.transfer_open {
        return None;
    }
    let c = &t.colors;
    let is_dep = app.transfer_is_deposit;

    let form = ui!(arena, t =>
        Column(
            w_full,
            gap: t.space.md,
            children: [
                Row(
                    gap: t.space.xs,
                    children: [
                        Button(
                            "Send Outflow",
                            variant: if !is_dep { ButtonVariant::Primary } else { ButtonVariant::Outline },
                            size: ControlSize::Sm,
                            on_click: ACT_TX_MODE_SEND,
                        ),
                        Button(
                            "Record Deposit",
                            variant: if is_dep { ButtonVariant::Primary } else { ButtonVariant::Outline },
                            size: ControlSize::Sm,
                            on_click: ACT_TX_MODE_DEPOSIT,
                        ),
                    ],
                ),
                if let Some(err) = &app.form_error {
                    AlertBanner("Validation Error", err.as_str(), tone: BadgeTone::Danger)
                }
                TextInput(
                    app.recipient.as_str(),
                    label: if is_dep { "Payer / Source" } else { "Recipient" },
                    placeholder: if is_dep { "Client or institution name" } else { "Counterparty name" },
                    focused: app.focus == FocusTarget::Recipient,
                    on_click: ACT_FOCUS_RECIPIENT,
                ),
                TextInput(
                    app.amount.as_str(),
                    label: "Amount (USD)",
                    placeholder: "1250",
                    hint: format!("Available operating cash: ${}", format_number(app.balance_usd, 2, true)),
                    focused: app.focus == FocusTarget::Amount,
                    on_click: ACT_FOCUS_AMOUNT,
                ),
                if !is_dep {
                    Column(
                        w_full,
                        gap: 6.0,
                        children: [
                            Text("Department Category", size: t.type_scale.caption, color: c.text_secondary, weight: Medium),
                            Row(
                                wrap,
                                gap: t.space.xs,
                                children: [
                                    for (i, cat) in TX_CATEGORIES.into_iter().enumerate() {
                                        Button(
                                            cat,
                                            variant: if app.transfer_cat_idx == i { ButtonVariant::Primary } else { ButtonVariant::Outline },
                                            size: ControlSize::Sm,
                                            on_click: ACT_TX_CAT_BASE + i as u64,
                                        )
                                    }
                                ],
                            ),
                        ],
                    )
                }
                Text("Tip: press Tab to switch fields, Enter to confirm, Esc to cancel.", size: t.type_scale.caption, color: c.text_muted),
            ],
        )
    );

    let cancel = Button::new("Cancel")
        .variant(ButtonVariant::Ghost)
        .on_click(ACT_CLOSE_TRANSFER)
        .build(arena, t);
    let confirm = Button::new(if is_dep {
        "Confirm Deposit"
    } else {
        "Confirm Transfer"
    })
    .variant(ButtonVariant::Primary)
    .on_click(ACT_CONFIRM_TRANSFER)
    .build(arena, t);

    Some(
        Modal::new(
            if is_dep {
                "Record Treasury Deposit"
            } else {
                "New Treasury Transfer"
            },
            ACT_CLOSE_TRANSFER,
        )
        .description(if is_dep {
            "Adds funds to Operating Cash and appends a settled Revenue entry."
        } else {
            "Deducts from Operating Cash and appends a pending Ledger entry."
        })
        .child(form)
        .footer_action(cancel)
        .footer_action(confirm)
        .build(arena, t),
    )
}

pub(crate) fn transaction_drawer(
    app: &FinancialApp,
    arena: &mut UiArena,
    t: &EayTheme,
) -> Option<NodeId> {
    let target_id = app.inspected_entry_id?;
    let entry = app.entries.iter().find(|e| e.id == target_id)?;
    let c = &t.colors;
    let is_pending = entry.status == "Pending";
    let is_inflow = entry.signed_amount >= 0.0;

    let body = ui!(arena, t =>
        Column(
            w_full,
            gap: t.space.md,
            children: [
                Row(
                    w_full,
                    justify_between,
                    items_center,
                    children: [
                        Text(entry.formatted_amount(), size: 26.0, weight: Bold, family: Mono, color: if is_inflow { c.success } else { c.text }),
                        Badge(entry.status, tone: if is_pending { BadgeTone::Warning } else { BadgeTone::Success }),
                    ],
                ),
                Separator::horizontal(),
                kv_row(arena, t, "Counterparty", entry.counterparty.as_str()),
                kv_row(arena, t, "Date", entry.date),
                kv_row(arena, t, "Category", entry.category),
                kv_row(arena, t, "Direction", if is_inflow { "Inflow (Credit)" } else { "Outflow (Debit)" }),
                kv_row(arena, t, "Reference ID", format!("TX-{:06}", entry.id).as_str()),
                Separator::horizontal(),
                if is_pending {
                    AlertBanner(
                        "Pending Settlement",
                        "Approve this entry to mark it as Settled in the general ledger.",
                        tone: BadgeTone::Warning,
                    )
                }
                Row(
                    w_full,
                    gap: t.space.sm,
                    children: [
                        if is_pending {
                            Button("Approve & Settle", variant: ButtonVariant::Primary, on_click: ACT_SETTLE_ENTRY)
                        }
                        Button("Void & Refund", variant: ButtonVariant::Danger, on_click: ACT_VOID_ENTRY),
                    ],
                ),
            ],
        )
    );

    Some(
        SplitDrawer::new("Transaction Receipt", ACT_CLOSE_DRAWER)
            .subtitle("Inspect, settle, or void ledger entry")
            .scroll_y(SCROLL_DRAWER)
            .child(body)
            .build(arena, t),
    )
}

fn kv_row(arena: &mut UiArena, t: &EayTheme, label: &str, value: &str) -> NodeId {
    let c = &t.colors;
    ui!(arena, t =>
        Row(
            w_full,
            justify_between,
            items_center,
            children: [
                Text(label, size: t.type_scale.small, color: c.text_muted),
                Text(value, size: t.type_scale.small, weight: Medium, color: c.text),
            ],
        )
    )
}
