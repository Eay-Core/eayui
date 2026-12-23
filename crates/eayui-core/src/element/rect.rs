/// Axis-aligned rectangle in logical pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect {
    /// Left edge X coordinate.
    pub x: f32,
    /// Top edge Y coordinate.
    pub y: f32,
    /// Rectangle width.
    pub width: f32,
    /// Rectangle height.
    pub height: f32,
}

impl Rect {
    /// Returns `true` if `(px, py)` lies inside or on the boundary of `self`.
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.width && py >= self.y && py <= self.y + self.height
    }

    /// Returns the overlapping region between `self` and `other`.
    pub fn intersect(&self, other: &Rect) -> Rect {
        let x1 = self.x.max(other.x);
        let y1 = self.y.max(other.y);
        let x2 = (self.x + self.width).min(other.x + other.width);
        let y2 = (self.y + self.height).min(other.y + other.height);
        Rect {
            x: x1,
            y: y1,
            width: (x2 - x1).max(0.0),
            height: (y2 - y1).max(0.0),
        }
    }

    /// Converts this logical rect into a clamped physical `[x, y, width, height]` scissor rect.
    pub fn to_physical_scissor(
        &self,
        scale_factor: f32,
        fb_width: u32,
        fb_height: u32,
    ) -> [u32; 4] {
        let scale = scale_factor.max(0.1);
        let x0 = (self.x * scale).floor().max(0.0) as u32;
        let y0 = (self.y * scale).floor().max(0.0) as u32;
        let x1 = ((self.x + self.width) * scale).ceil().max(0.0) as u32;
        let y1 = ((self.y + self.height) * scale).ceil().max(0.0) as u32;

        let clamped_x0 = x0.min(fb_width);
        let clamped_y0 = y0.min(fb_height);
        let clamped_x1 = x1.min(fb_width).max(clamped_x0);
        let clamped_y1 = y1.min(fb_height).max(clamped_y0);

        [
            clamped_x0,
            clamped_y0,
            clamped_x1 - clamped_x0,
            clamped_y1 - clamped_y0,
        ]
    }
}
