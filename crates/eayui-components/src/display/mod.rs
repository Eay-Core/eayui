//! Display components: [`Badge`], [`Card`], [`StatTile`], [`AlertBanner`], and [`ProgressBar`].

mod alert_progress;
mod badge_stat;
mod card;
mod card_parts;
#[cfg(test)]
mod tests;

pub use alert_progress::{
    AlertBanner, AlertBannerStyle, ProgressBar, ProgressBarStyle, ResolvedAlertBannerStyle,
    ResolvedProgressBarStyle, indeterminate_offset, resolve_alert_banner_style,
    resolve_progress_bar_style,
};
pub use badge_stat::{
    Badge, BadgeStyle, BadgeVariant, ResolvedBadgeStyle, ResolvedStatTileStyle, StatTile,
    StatTileStyle, resolve_badge_style, resolve_stat_tile_style,
};
pub use card::Card;
pub use card_parts::{
    CardAction, CardContent, CardDescription, CardDirection, CardFooter, CardHeader, CardSize,
    CardStyle, CardTitle, ResolvedCardStyle, resolve_card_style,
};
