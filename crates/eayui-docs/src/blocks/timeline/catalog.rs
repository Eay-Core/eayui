//! Catalog metadata for all 70 Timeline showcase blocks (`indices 100..=169`)
//! across 9 nested subgroups:
//! - Rails and connectors (14)
//! - Layouts and spines (8)
//! - Time lenses (7)
//! - Horizontal axes (6)
//! - Lanes and plans (6)
//! - Nested and interactive lists (7)
//! - Media and data (8)
//! - Developer logs (9)
//! - Trust and operations (5)

use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};

const TIMELINE_WIDGETS: &[&str] = &["timeline", "badge", "button", "progress-bar", "status"];
const TIMELINE_FAQS: &[(&str, &str)] = &[
    (
        "How does spring motion work in these Timeline blocks?",
        "Every Timeline block uses GPU spring-damped selection, collapsible detail drawers via `arena.collapsible_box`, and `AnimatedSwitcher` filter transitions that automatically honor the global `1× | 0.25× | Off` motion controls.",
    ),
    STD_FAQ_THEME,
    STD_FAQ_RESPONSIVE,
];

macro_rules! tl {
    ($idx:expr, $slug:expr, $short:expr, $title:expr, $sub:expr, $sum:expr) => {
        BlockEntry {
            index: $idx,
            slug: $slug,
            short_name: $short,
            title: $title,
            category: BlockCategory::Timeline,
            subgroup: Some($sub),
            summary: $sum,
            overview: $sum,
            widgets: TIMELINE_WIDGETS,
            faqs: TIMELINE_FAQS,
        }
    };
}

/// All 70 Timeline blocks in canonical subgroup display order.
// One `tl!` per line keeps this table scannable (rustfmt would make it 600+ lines).
#[rustfmt::skip]
pub(super) const ENTRIES: &[BlockEntry] = &[
    // ── 1. Rails and connectors (14) ─────────────────────────────────────────
    tl!(100, "timeline-compact-list", "Compact List", "Compact List Timeline", "Rails and connectors",
        "High-density vertical timeline rail for compact sidebars, notifications, and quick audit streams."),
    tl!(101, "timeline-condensed", "Condensed", "Condensed Timeline", "Rails and connectors",
        "Tightly spaced milestone rows with inline timestamps and collapsible event detail previews."),
    tl!(102, "timeline-dashed-line", "Dashed Line", "Dashed Line Timeline", "Rails and connectors",
        "Segmented dashed connector rail highlighting upcoming, speculative, or draft schedule milestones."),
    tl!(103, "timeline-dotted-path", "Dotted Path", "Dotted Path Timeline", "Rails and connectors",
        "Fine dotted waypoint connector linking sequential release checkpoints with interactive focus."),
    tl!(104, "timeline-double-line", "Double Line", "Double Line Timeline", "Rails and connectors",
        "Parallel twin-track metallic rail illustrating synchronized dual-stream engineering tracks."),
    tl!(105, "timeline-gradient-connector", "Gradient Connector", "Gradient Connector Timeline", "Rails and connectors",
        "Continuous GPU multi-stop gradient spine transitioning from accent to info and success across stages."),
    tl!(106, "timeline-icon-markers", "Icon Markers", "Icon Markers Timeline", "Rails and connectors",
        "Circular GPU SDF icon medallions anchored along a crisp connector rail for instant visual scanning."),
    tl!(107, "timeline-left-aligned", "Left Aligned", "Left Aligned Timeline", "Rails and connectors",
        "Dedicated left timestamp gutter aligned cleanly beside a continuous vertical rail and event cards."),
    tl!(108, "timeline-minimal-line", "Minimal Line", "Minimal Line Timeline", "Rails and connectors",
        "Ultra-clean 1px hairline spine with understated typography and distraction-free event summaries."),
    tl!(109, "timeline-numbered-steps", "Numbered Steps", "Numbered Steps Timeline", "Rails and connectors",
        "Sequential numbered badge markers with active step highlighting and interactive progress stepping."),
    tl!(110, "timeline-single-line", "Single Line", "Single Line Timeline", "Rails and connectors",
        "Single-row scannable event strips joining dot, title, tag, and timestamp on one horizontal baseline."),
    tl!(111, "timeline-status-indicators", "Status Indicators", "Status Indicators Timeline", "Rails and connectors",
        "Semantic live status rings (online, warning, danger, idle) paired with operational state filters."),
    tl!(112, "timeline-thick-rail", "Thick Rail", "Thick Rail Timeline", "Rails and connectors",
        "Bold 5px rounded progress spine that fills dynamically with spring physics as milestones complete."),
    tl!(113, "timeline-vertical-dots", "Vertical Dots", "Vertical Dots Timeline", "Rails and connectors",
        "Rhythmic vertical dot chain without solid lines for airy editorial and changelog presentations."),

    // ── 2. Layouts and spines (8) ────────────────────────────────────────────
    tl!(114, "timeline-alternating-split", "Alternating Split", "Alternating Split Timeline", "Layouts and spines",
        "Symmetric alternating cards branching left and right off a central vertical spine."),
    tl!(115, "timeline-centered-spine", "Centered Spine", "Centered Spine Timeline", "Layouts and spines",
        "Centered milestone nodes flanked by balanced date badges and contextual event summaries."),
    tl!(116, "timeline-right-aligned", "Right Aligned", "Right Aligned Timeline", "Layouts and spines",
        "Right-anchored vertical spine designed for inspector panels and split-screen detail drawers."),
    tl!(117, "timeline-card-spine", "Card Spine", "Elevated Card Spine", "Layouts and spines",
        "Rich bordered event cards bridged by a tactile accent connector with expandable metadata."),
    tl!(118, "timeline-sticky-year-spine", "Sticky Year Spine", "Year-Anchored Spine", "Layouts and spines",
        "Multi-year milestone spine with interactive year jump pills and spring-switched release cohorts."),
    tl!(119, "timeline-two-column-compare", "Two-Column Compare", "Dual-Track Comparison Spine", "Layouts and spines",
        "Side-by-side parallel tracks comparing Planned vs Actual delivery across a shared central spine."),
    tl!(120, "timeline-editorial-zigzag", "Editorial Zig-Zag", "Editorial Zig-Zag Story", "Layouts and spines",
        "Storytelling timeline alternating hero copy blocks with visual highlight panels down the page."),
    tl!(121, "timeline-milestone-pillars", "Milestone Pillars", "Milestone Pillars Layout", "Layouts and spines",
        "Structured multi-pillar phase layout pairing major launch anchors with nested deliverables."),

    // ── 3. Time lenses (7) ───────────────────────────────────────────────────
    tl!(122, "timeline-day-agenda", "Day Agenda", "Day Agenda Time Lens", "Time lenses",
        "Hourly workday timeline with live current-time marker and selectable time-block focus."),
    tl!(123, "timeline-weekly-pulse", "Weekly Pulse", "Weekly Pulse Time Lens", "Time lenses",
        "7-day interactive day selector paired with daily activity bursts and sprint throughput."),
    tl!(124, "timeline-monthly-roadmap", "Monthly Roadmap", "Monthly Roadmap Lens", "Time lenses",
        "Month-by-month product delivery timeline with interactive quarter tabs and completion meters."),
    tl!(125, "timeline-quarterly-releases", "Quarterly Releases", "Quarterly Releases Lens", "Time lenses",
        "Q1–Q4 release cycle viewer with spring-switched quarterly themes and feature readiness tags."),
    tl!(126, "timeline-yearly-archive", "Yearly Archive", "Yearly Archive Lens", "Time lenses",
        "Company & open-source history timeline spanning multiple years with milestone filtering."),
    tl!(127, "timeline-relative-activity", "Relative Activity", "Relative Time Feed", "Time lenses",
        "Human-friendly relative timestamps (Just now, 12m ago, Yesterday) with live scope filters."),
    tl!(128, "timeline-countdown-milestones", "Countdown Milestones", "Launch Countdown Timeline", "Time lenses",
        "Upcoming release checkpoints paired with target dates, countdown readiness bars, and owners."),

    // ── 4. Horizontal axes (6) ───────────────────────────────────────────────
    tl!(129, "timeline-horizontal-stepper", "Horizontal Stepper", "Horizontal Stepper Axis", "Horizontal axes",
        "Interactive horizontal step rail with spring-animated progress fill and Prev/Next navigation."),
    tl!(130, "timeline-release-pipeline", "Release Pipeline", "Horizontal Release Pipeline", "Horizontal axes",
        "Multi-stage horizontal deployment axis (Plan → Build → Verify → Canary → Prod) with live stage selection."),
    tl!(131, "timeline-scrollable-era-track", "Scrollable Era Track", "Era Track Horizontal Axis", "Horizontal axes",
        "Chronological era cards aligned along a horizontal timeline axis with interactive era selector."),
    tl!(132, "timeline-progress-rail", "Progress Rail", "Horizontal Progress Rail", "Horizontal axes",
        "Continuous completion rail with milestone ticks and live percentage readout as steps advance."),
    tl!(133, "timeline-milestone-bar", "Milestone Bar", "Segmented Milestone Bar", "Horizontal axes",
        "Segmented horizontal timeline bar comparing completed, active, and scheduled phase durations."),
    tl!(134, "timeline-compact-scrubber", "Compact Scrubber", "Compact Time Scrubber", "Horizontal axes",
        "Slim horizontal scrubber ticks for jumping smoothly between snapshots and historical checkpoints."),

    // ── 5. Lanes and plans (6) ───────────────────────────────────────────────
    tl!(135, "timeline-swimlane-roadmap", "Swimlane Roadmap", "Multi-Team Swimlane Roadmap", "Lanes and plans",
        "Parallel horizontal swimlanes for Core Engine, Design System, and Cloud Ops across release weeks."),
    tl!(136, "timeline-multi-team-gantt", "Multi-Team Gantt", "Multi-Team Gantt Plan", "Lanes and plans",
        "Interactive timeline bars showing overlapping team tracks, durations, and active milestone focus."),
    tl!(137, "timeline-sprint-release-plan", "Sprint Release Plan", "Sprint Release Plan", "Lanes and plans",
        "Two-week sprint lanes pairing engineering tracks with story point progress and risk indicators."),
    tl!(138, "timeline-product-quarters", "Product Quarters", "Quarterly Product Lanes", "Lanes and plans",
        "Strategic roadmap lanes grouped by Now, Next, and Later horizons with interactive lane filtering."),
    tl!(139, "timeline-dependency-track", "Dependency Track", "Dependency Chain Track", "Lanes and plans",
        "Visual upstream-to-downstream milestone lanes highlighting critical-path blockers and handoffs."),
    tl!(140, "timeline-launch-checklist", "Launch Checklist", "Interactive Launch Plan", "Lanes and plans",
        "Checkable pre-launch milestone lanes with live readiness progress bar and sign-off status."),

    // ── 6. Nested and interactive lists (7) ──────────────────────────────────
    tl!(141, "timeline-expandable-threads", "Expandable Threads", "Expandable Thread Timeline", "Nested and interactive lists",
        "Spring-collapsible timeline rows that expand inline to reveal nested sub-events and notes."),
    tl!(142, "timeline-filterable-activity", "Filterable Activity", "Filterable Activity Stream", "Nested and interactive lists",
        "Faceted activity timeline with instant All / Deploys / Security / Billing filter chips."),
    tl!(143, "timeline-checkable-runbook", "Checkable Runbook", "Interactive Runbook Checklist", "Nested and interactive lists",
        "Step-by-step operational runbook timeline where operators check off live steps with progress sync."),
    tl!(144, "timeline-commented-feed", "Commented Feed", "Commented Activity Feed", "Nested and interactive lists",
        "Collaborative event stream pairing timeline milestones with inline team replies and reaction toggles."),
    tl!(145, "timeline-grouped-by-date", "Grouped by Date", "Date-Grouped Event List", "Nested and interactive lists",
        "Chronological feed partitioned into collapsible Today, Yesterday, and Earlier This Week buckets."),
    tl!(146, "timeline-collapsible-phases", "Collapsible Phases", "Collapsible Phase Tree", "Nested and interactive lists",
        "Multi-phase project timeline where each parent phase smoothly folds and unfolds nested tasks."),
    tl!(147, "timeline-interactive-diff-feed", "Interactive Diff Feed", "Interactive Revision Feed", "Nested and interactive lists",
        "Audit feed where clicking any revision expands the before/after configuration diff inline."),

    // ── 7. Media and data (8) ────────────────────────────────────────────────
    tl!(148, "timeline-release-screenshots", "Release Screenshots", "Visual Release Changelog", "Media and data",
        "Product update timeline pairing version milestones with vibrant visual preview frames."),
    tl!(149, "timeline-changelog-gallery", "Changelog Gallery", "Changelog Media Gallery", "Media and data",
        "Multi-card visual release showcase with version filters and feature spotlight previews."),
    tl!(150, "timeline-metrics-kpis", "Metrics & KPIs", "Metrics & KPI Milestone Feed", "Media and data",
        "Performance timeline embedding live throughput deltas, latency bars, and KPI spark tiles."),
    tl!(151, "timeline-video-chapters", "Video Chapters", "Interactive Video Chapters", "Media and data",
        "Timestamped video chapter timeline with clickable chapter jump and live playback progress bar."),
    tl!(152, "timeline-podcast-track", "Podcast Track", "Audio & Podcast Markers", "Media and data",
        "Episode segment timeline with interactive waveform bars, speaker badges, and play/pause toggle."),
    tl!(153, "timeline-document-revisions", "Document Revisions", "Document Version History", "Media and data",
        "Editorial version timeline showing snapshots, author avatars, word-count deltas, and restore action."),
    tl!(154, "timeline-design-iterations", "Design Iterations", "Design Iteration Log", "Media and data",
        "Visual design review timeline tracking v1 → v4 explorations with palette swatches and critique notes."),
    tl!(155, "timeline-analytics-events", "Analytics Events", "User Funnel Event Trace", "Media and data",
        "Session-level analytics timeline displaying conversion drop-offs, latencies, and event payloads."),

    // ── 8. Developer logs (9) ────────────────────────────────────────────────
    tl!(156, "timeline-git-commit-graph", "Git Commit Graph", "Git Commit Graph Timeline", "Developer logs",
        "Branch-aware commit history with monospace SHAs, branch badges, and clickable commit inspection."),
    tl!(157, "timeline-cicd-pipeline", "CI/CD Pipeline", "CI/CD Job Execution Log", "Developer logs",
        "Real-time build & deploy stage log with pass/running/queued indicators and duration badges."),
    tl!(158, "timeline-deploy-history", "Deploy History", "Production Deploy History", "Developer logs",
        "Environment deployment log with live active badge, commit links, and one-click rollback simulation."),
    tl!(159, "timeline-incident-postmortem", "Incident Postmortem", "Incident Response Timeline", "Developer logs",
        "Minute-by-minute SRE incident chronology from alert trigger through mitigation and root cause."),
    tl!(160, "timeline-pull-request-flow", "Pull Request Flow", "Pull Request Review Flow", "Developer logs",
        "GitHub-style PR timeline uniting commits, CI checks, review approvals, and squash merge."),
    tl!(161, "timeline-api-webhook-log", "API Webhook Log", "Webhook Delivery Trace", "Developer logs",
        "HTTP webhook delivery log with 2xx/4xx/5xx status filters, retry backoff steps, and payload inspect."),
    tl!(162, "timeline-build-trace", "Build Trace", "Compiler & Bundle Trace", "Developer logs",
        "Waterfall timing timeline breaking down Cargo compile, wasm-bindgen, and asset optimization steps."),
    tl!(163, "timeline-migration-log", "Migration Log", "Schema Migration History", "Developer logs",
        "Database migration timeline tracking applied versions, checksums, execution ms, and dry-run status."),
    tl!(164, "timeline-audit-trail", "Audit Trail", "Security Audit Trail", "Developer logs",
        "Tamper-evident security log showing actor, IP, RBAC action, and severity filter pills."),

    // ── 9. Trust and operations (5) ──────────────────────────────────────────
    tl!(165, "timeline-order-tracking", "Order Tracking", "Shipment & Order Tracking", "Trust and operations",
        "Consumer-grade parcel delivery tracker with interactive milestone stepper and carrier checkpoints."),
    tl!(166, "timeline-incident-status-page", "Incident Status Page", "Public Status Timeline", "Trust and operations",
        "Customer-facing status page timeline with Investigating, Identified, Monitoring, and Resolved updates."),
    tl!(167, "timeline-sla-uptime-log", "SLA Uptime Log", "SLA & Uptime Reliability Log", "Trust and operations",
        "90-day uptime bar strip paired with regional incident logs and 99.98% SLA compliance readout."),
    tl!(168, "timeline-verification-kyc", "Verification & KYC", "Identity Verification Steps", "Trust and operations",
        "Guided trust & KYC onboarding timeline tracking document capture, biometric match, and approval."),
    tl!(169, "timeline-compliance-audit", "Compliance Audit", "SOC 2 & ISO Compliance Log", "Trust and operations",
        "Enterprise governance timeline logging automated evidence collection, auditor sign-offs, and renewals."),
];
