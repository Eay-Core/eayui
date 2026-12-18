//! Compile-time bundled AI Agent Skill files, CLI install profiles, and starter prompts.

use eayui_components::IconKind;

/// One bundled file inside the `eayui` Agent Skill package.
pub(crate) struct SkillFile {
    /// Short display label in the file explorer sidebar.
    pub(crate) label: &'static str,
    /// Repository-relative path.
    pub(crate) path: &'static str,
    /// Category tag shown next to the file.
    pub(crate) badge: &'static str,
    /// One-line summary of when an AI agent loads this file.
    pub(crate) summary: &'static str,
    /// Leading icon in the file list.
    pub(crate) icon: IconKind,
    /// Full Markdown content embedded directly at compile time.
    pub(crate) content: &'static str,
}

/// Multi-agent CLI installation profile shown in the install switcher.
pub(crate) struct AgentInstallTab {
    /// Short tab label.
    pub(crate) label: &'static str,
    /// Target tools covered by this profile.
    pub(crate) subtitle: &'static str,
    /// Exact copy-ready shell command.
    pub(crate) command: &'static str,
    /// Follow-up verification or file destination hint.
    pub(crate) note: &'static str,
}

/// Copyable prompt template developers can paste into their coding agent.
pub(crate) struct StarterPrompt {
    /// Prompt card title.
    pub(crate) title: &'static str,
    /// Short tag indicating the workflow.
    pub(crate) tag: &'static str,
    /// Full prompt text copied to clipboard.
    pub(crate) prompt: &'static str,
}

/// All 10 bundled skill and agent instruction files compiled from the workspace.
pub(crate) const SKILL_FILES: &[SkillFile] = &[
    SkillFile {
        label: "SKILL.md",
        path: "skills/eayui/SKILL.md",
        badge: "Entry",
        summary: "Core mental model, minimal ui! app, theme tokens, and non-negotiable guardrails.",
        icon: IconKind::Sparkles,
        content: include_str!("../../../../skills/eayui/SKILL.md"),
    },
    SkillFile {
        label: "ui-macro.md",
        path: "skills/eayui/references/ui-macro.md",
        badge: "DSL",
        summary: "Complete Flutter-style ui! macro grammar, shorthands, if/for/match, and Flexbox.",
        icon: IconKind::Code,
        content: include_str!("../../../../skills/eayui/references/ui-macro.md"),
    },
    SkillFile {
        label: "box-decoration.md",
        path: "skills/eayui/references/box-decoration.md",
        badge: "Style",
        summary: "Universal GPU BoxDecoration: gradients, shadows, per-corner radii, blur, LiquidGlass.",
        icon: IconKind::Palette,
        content: include_str!("../../../../skills/eayui/references/box-decoration.md"),
    },
    SkillFile {
        label: "components.md",
        path: "skills/eayui/references/components.md",
        badge: "Catalog",
        summary: "Indexed catalog of all eayui-components widgets across every category & block.",
        icon: IconKind::Blocks,
        content: include_str!("../../../../skills/eayui/references/components.md"),
    },
    SkillFile {
        label: "component-cookbook.md",
        path: "skills/eayui/references/component-cookbook.md",
        badge: "Recipes",
        summary: "Copy-pasteable Rust patterns for forms, tables, charts, overlays, and workspaces.",
        icon: IconKind::BookOpen,
        content: include_str!("../../../../skills/eayui/references/component-cookbook.md"),
    },
    SkillFile {
        label: "responsive.md",
        path: "skills/eayui/references/responsive.md",
        badge: "Layout",
        summary: "Breakpoint tiers (Xs..Xl), Responsive<T> values, and container viewport overrides.",
        icon: IconKind::Monitor,
        content: include_str!("../../../../skills/eayui/references/responsive.md"),
    },
    SkillFile {
        label: "motion.md",
        path: "skills/eayui/references/motion.md",
        badge: "Motion",
        summary: "120 FPS springs, easing curves, AnimatedSwitcher, presence, and reduced-motion.",
        icon: IconKind::Orbit,
        content: include_str!("../../../../skills/eayui/references/motion.md"),
    },
    SkillFile {
        label: "contributing.md",
        path: "skills/eayui/references/contributing.md",
        badge: "Rules",
        summary: "Workspace crate layout, 600 LOC cap, #![deny(missing_docs)], and WGSL uniform rules.",
        icon: IconKind::Shield,
        content: include_str!("../../../../skills/eayui/references/contributing.md"),
    },
    SkillFile {
        label: "AGENTS.md",
        path: "AGENTS.md",
        badge: "Root",
        summary: "Universal agent entrypoint automatically read by Codex, Cursor, Windsurf, and Copilot.",
        icon: IconKind::Terminal,
        content: include_str!("../../../../AGENTS.md"),
    },
    SkillFile {
        label: "CLAUDE.md",
        path: "CLAUDE.md",
        badge: "Claude",
        summary: "Claude Code project memory pointing directly to skills/eayui/SKILL.md and xtask checks.",
        icon: IconKind::BrainCircuit,
        content: include_str!("../../../../CLAUDE.md"),
    },
];

/// Installation commands tailored for each major AI coding agent ecosystem.
pub(crate) const AGENT_INSTALL_TABS: &[AgentInstallTab] = &[
    AgentInstallTab {
        label: "All Agents",
        subtitle: "Universal skills.sh installer — auto-detects Claude Code, Cursor, Codex, Gemini CLI & Windsurf",
        command: "npx skills add eay-core/eayui --skill eayui",
        note: "Installs skills/eayui/SKILL.md plus all 7 progressive-disclosure reference files in one command.",
    },
    AgentInstallTab {
        label: "Claude Code",
        subtitle: "Installs directly into .claude/skills/eayui for Claude Code sessions",
        command: "npx skills add eay-core/eayui --skill eayui --agent claude-code",
        note: "Claude Code auto-loads SKILL.md on demand when you mention eayui, ui!, or BoxDecoration.",
    },
    AgentInstallTab {
        label: "Cursor",
        subtitle: "Installs into .cursor/skills/eayui for Cursor Agent & Composer",
        command: "npx skills add eay-core/eayui --skill eayui --agent cursor",
        note: "Pair with AGENTS.md at repo root so Cursor applies <= 600 LOC and theme-token conventions.",
    },
    AgentInstallTab {
        label: "Codex & Gemini",
        subtitle: "Open Agent Skills standard for OpenAI Codex CLI & Gemini CLI",
        command: "npx skills add eay-core/eayui --skill eayui --agent codex gemini-cli",
        note: "Works identically across ~/.codex/skills and ~/.gemini/skills using progressive disclosure.",
    },
    AgentInstallTab {
        label: "Manual / Git",
        subtitle: "Zero Node.js required — fetch directly into your repository's skills/ directory",
        command: "git clone --depth 1 --filter=blob:none --sparse https://github.com/Eay-Core/eayui.git /tmp/eayui-skill && git -C /tmp/eayui-skill sparse-checkout set skills/eayui && mkdir -p skills && cp -r /tmp/eayui-skill/skills/eayui skills/",
        note: "Commits skills/eayui/ directly in your project so every teammate and CI agent shares the exact version.",
    },
];

/// Ready-to-paste prompts that leverage the installed `eayui` Agent Skill.
pub(crate) const STARTER_PROMPTS: &[StarterPrompt] = &[
    StarterPrompt {
        title: "Build a SaaS Dashboard",
        tag: "AppShell + Charts",
        prompt: "Using the eayui skill, create a responsive SaaS analytics dashboard in pure Rust with AppShell, NamedTheme::Ocean, KPI stat cards using BoxDecoration, an AreaChart, and a sortable DataTable. Use the ui! macro DSL and EayTheme tokens only.",
    },
    StarterPrompt {
        title: "Liquid Glass Workspace",
        tag: "v0.18 Glass + Dock",
        prompt: "Using the eayui skill, build a Liquid Glass desktop workspace with DockPanel, floating LiquidGlass inspector panels, Breakpoint-responsive columns (arena.is_compact()), and animated theme switching with zero HTML/CSS.",
    },
    StarterPrompt {
        title: "Add a Custom GPU Widget",
        tag: "Builder + UiMount",
        prompt: "Using the eayui skill and contributing.md rules, design a reusable eayui-components widget with fluent Builder API, UiMount support, EayTheme tokens, #![deny(missing_docs)], and native + wasm32 parity under 600 LOC.",
    },
    StarterPrompt {
        title: "AI Agent Chat Thread",
        tag: "Streaming + Typeset",
        prompt: "Using the eayui skill, compose an AI coding agent chat UI with streaming Typeset Markdown, collapsible Chain of Thought steps, tool call CodeBlock cards, and a Prompt Input bar with model & effort pickers.",
    },
];
