#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightingEffect {
    Static,
    ReactionSingleKeyOn,
    ReactionSingleKeyOff,
    StarsTwinkle,
    RainDrops,
    Colorful,
    Breathing,
    Neon,
    Spectrum,
    Rainbow,
    Prismo,
    Circle,
    ReactionEscapeBeam,
    ReactionShockwave,
    ReactionExplosion,
    Escape,
    SineWave,
    Wave,
    Shuttle,
    Customize,
}

impl LightingEffect {
    pub const fn id(self) -> u8 {
        match self {
            Self::Static => 0x01,
            Self::ReactionSingleKeyOn => 0x02,
            Self::ReactionSingleKeyOff => 0x03,
            Self::StarsTwinkle => 0x04,
            Self::RainDrops => 0x05,
            Self::Colorful => 0x06,
            Self::Breathing => 0x07,
            Self::Neon => 0x08,
            Self::Spectrum => 0x09,
            Self::Rainbow => 0x0a,
            Self::Prismo => 0x0b,
            Self::Circle => 0x0c,
            Self::ReactionEscapeBeam => 0x0d,
            Self::ReactionShockwave => 0x0e,
            Self::ReactionExplosion => 0x0f,
            Self::Escape => 0x10,
            Self::SineWave => 0x11,
            Self::Wave => 0x12,
            Self::Shuttle => 0x13,
            Self::Customize => 0x80,
        }
    }

    pub const fn capabilities(self) -> EffectCapabilities {
        use LightingEffect::*;

        match self {
            Static => EffectCapabilities {
                single_color: true,
                multicolor: MulticolorSupport::Toggleable,
                direction: DirectionSupport::Unsupported,
                speed: false,
                brightness: true,
            },

            ReactionSingleKeyOn | ReactionSingleKeyOff | StarsTwinkle | RainDrops | Breathing
            | Spectrum | Circle | ReactionEscapeBeam | ReactionShockwave | ReactionExplosion
            | SineWave | Shuttle => EffectCapabilities {
                single_color: true,
                multicolor: MulticolorSupport::Toggleable,
                direction: DirectionSupport::Unsupported,
                speed: true,
                brightness: true,
            },

            Colorful | Neon => EffectCapabilities {
                single_color: false,
                multicolor: MulticolorSupport::Inherent,
                direction: DirectionSupport::Unsupported,
                speed: true,
                brightness: true,
            },

            Rainbow => EffectCapabilities {
                single_color: true,
                multicolor: MulticolorSupport::Toggleable,
                direction: DirectionSupport::Vertical,
                speed: true,
                brightness: true,
            },

            Prismo => EffectCapabilities {
                single_color: true,
                multicolor: MulticolorSupport::Toggleable,
                direction: DirectionSupport::Horizontal,
                speed: true,
                brightness: true,
            },

            Escape | Wave => EffectCapabilities {
                single_color: true,
                multicolor: MulticolorSupport::Toggleable,
                direction: DirectionSupport::Horizontal,
                speed: true,
                brightness: true,
            },

            Customize => EffectCapabilities {
                single_color: false,
                multicolor: MulticolorSupport::Unsupported,
                direction: DirectionSupport::Unsupported,
                speed: false,
                brightness: true,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RgbColor {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl RgbColor {
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }

    pub const WHITE: Self = Self::new(255, 255, 255);
    pub const RED: Self = Self::new(255, 0, 0);
    pub const GREEN: Self = Self::new(0, 255, 0);
    pub const BLUE: Self = Self::new(0, 0, 255);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Brightness(u8);

impl Brightness {
    pub const MIN: u8 = 1;
    pub const MAX: u8 = 16;

    pub const fn new(value: u8) -> Option<Self> {
        if value >= Self::MIN && value <= Self::MAX {
            Some(Self(value))
        } else {
            None
        }
    }

    pub const fn value(self) -> u8 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Speed(u8);

impl Speed {
    pub const MIN: u8 = 1;
    pub const MAX: u8 = 16;

    pub const fn new(value: u8) -> Option<Self> {
        if value >= Self::MIN && value <= Self::MAX {
            Some(Self(value))
        } else {
            None
        }
    }

    pub const fn value(self) -> u8 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightingDirection {
    Right,
    Left,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectionSupport {
    Unsupported,
    Vertical,
    Horizontal,
}

impl DirectionSupport {
    pub const fn supports(self, direction: LightingDirection) -> bool {
        match (self, direction) {
            (Self::Vertical, LightingDirection::Up | LightingDirection::Down) => true,
            (Self::Horizontal, LightingDirection::Left | LightingDirection::Right) => true,
            (Self::Unsupported, _) => false,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MulticolorSupport {
    Unsupported,
    Toggleable,
    Inherent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LightingConfig {
    pub effect: LightingEffect,
    pub color: Option<RgbColor>,
    pub brightness: Brightness,
    pub speed: Option<Speed>,
    pub direction: Option<LightingDirection>,
    pub multicolor: bool,
}

impl LightingConfig {
    pub const fn new(effect: LightingEffect, brightness: Brightness) -> Self {
        Self {
            effect,
            color: None,
            brightness,
            speed: None,
            direction: None,
            multicolor: false,
        }
    }

    pub const fn with_color(mut self, color: RgbColor) -> Self {
        self.color = Some(color);
        self
    }

    pub const fn with_speed(mut self, speed: Speed) -> Self {
        self.speed = Some(speed);
        self
    }

    pub const fn with_direction(mut self, direction: LightingDirection) -> Self {
        self.direction = Some(direction);
        self
    }

    pub const fn with_multicolor(mut self, enabled: bool) -> Self {
        self.multicolor = enabled;
        self
    }

    pub fn validate(&self) -> Result<(), LightingConfigError> {
        let capabilities = self.effect.capabilities();

        if self.color.is_some() && !capabilities.single_color {
            return Err(LightingConfigError::UnsupportedColor);
        }

        if self.speed.is_some() && !capabilities.speed {
            return Err(LightingConfigError::UnsupportedSpeed);
        }

        if let Some(direction) = self.direction {
            if !capabilities.direction.supports(direction) {
                return Err(LightingConfigError::UnsupportedDirection);
            }
        }

        if self.multicolor && capabilities.multicolor != MulticolorSupport::Toggleable {
            return Err(LightingConfigError::MulticolorOptionUnavailable);
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightingConfigError {
    UnsupportedColor,
    UnsupportedSpeed,
    UnsupportedDirection,
    MulticolorOptionUnavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectCapabilities {
    pub single_color: bool,
    pub multicolor: MulticolorSupport,
    pub direction: DirectionSupport,
    pub speed: bool,
    pub brightness: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lighting_effect_ids_are_correct() {
        assert_eq!(LightingEffect::Static.id(), 0x01);
        assert_eq!(LightingEffect::Breathing.id(), 0x07);
        assert_eq!(LightingEffect::Rainbow.id(), 0x0A);
        assert_eq!(LightingEffect::Prismo.id(), 0x0B);
        assert_eq!(LightingEffect::Customize.id(), 0x80);
    }

    #[test]
    fn brightness_accepts_valid_values() {
        assert!(Brightness::new(1).is_some());
        assert!(Brightness::new(16).is_some());
        assert!(Brightness::new(0).is_none());
        assert!(Brightness::new(17).is_none());
    }

    #[test]
    fn speed_accepts_valid_values() {
        assert!(Speed::new(1).is_some());
        assert!(Speed::new(16).is_some());
        assert!(Speed::new(0).is_none());
        assert!(Speed::new(17).is_none());
    }

    #[test]
    fn neon_does_not_support_single_color() {
        let capabilities = LightingEffect::Neon.capabilities();

        assert!(!capabilities.single_color);
        assert_eq!(capabilities.multicolor, MulticolorSupport::Inherent);
        assert!(capabilities.speed);
        assert!(capabilities.brightness);
    }

    #[test]
    fn neon_rejects_multicolor_checkbox() {
        let config = LightingConfig::new(LightingEffect::Neon, Brightness::new(16).unwrap())
            .with_multicolor(true);

        assert_eq!(
            config.validate(),
            Err(LightingConfigError::MulticolorOptionUnavailable)
        );
    }

    #[test]
    fn neon_accepts_multicolor_checkbox() {
        let config = LightingConfig::new(LightingEffect::Neon, Brightness::new(16).unwrap())
            .with_multicolor(false);

        assert_eq!(config.validate(), Ok(()));
    }

    #[test]
    fn rainbow_supports_direction() {
        let capabilities = LightingEffect::Rainbow.capabilities();

        assert_eq!(capabilities.direction, DirectionSupport::Vertical);
        assert!(capabilities.speed);
        assert!(capabilities.brightness);
    }

    #[test]
    fn static_does_not_support_speed_or_direction() {
        let capabilities = LightingEffect::Static.capabilities();

        assert!(!capabilities.speed);
        assert_eq!(capabilities.direction, DirectionSupport::Unsupported);
        assert!(capabilities.brightness);
    }

    #[test]
    fn static_accepts_multicolor_checkbox() {
        let config = LightingConfig::new(LightingEffect::Static, Brightness::new(16).unwrap())
            .with_multicolor(true);

        assert_eq!(config.validate(), Ok(()));
    }

    #[test]
    fn rainbow_accepts_up_direction() {
        let config = LightingConfig::new(LightingEffect::Rainbow, Brightness::new(16).unwrap())
            .with_direction(LightingDirection::Up);

        assert_eq!(config.validate(), Ok(()));
    }

    #[test]
    fn rainbow_rejects_left_direction() {
        let config = LightingConfig::new(LightingEffect::Rainbow, Brightness::new(16).unwrap())
            .with_direction(LightingDirection::Left);

        assert_eq!(
            config.validate(),
            Err(LightingConfigError::UnsupportedDirection)
        );
    }

    #[test]
    fn static_rejects_animation_speed() {
        let config = LightingConfig::new(LightingEffect::Static, Brightness::new(16).unwrap())
            .with_speed(Speed::new(8).unwrap());

        assert_eq!(
            config.validate(),
            Err(LightingConfigError::UnsupportedSpeed)
        );
    }

    #[test]
    fn neon_rejects_manual_color() {
        let config = LightingConfig::new(LightingEffect::Neon, Brightness::new(16).unwrap())
            .with_color(RgbColor::WHITE);

        assert_eq!(
            config.validate(),
            Err(LightingConfigError::UnsupportedColor)
        );
    }

    #[test]
    fn customize_rejects_multicolor_checkbox() {
        let config = LightingConfig::new(LightingEffect::Customize, Brightness::new(16).unwrap())
            .with_multicolor(true);

        assert_eq!(
            config.validate(),
            Err(LightingConfigError::MulticolorOptionUnavailable)
        );
    }

    #[test]
    fn vertical_support_accepts_up_and_down() {
        assert!(DirectionSupport::Vertical.supports(LightingDirection::Up));
        assert!(DirectionSupport::Vertical.supports(LightingDirection::Down));
    }

    #[test]
    fn vertical_support_rejects_left_and_right() {
        assert!(!DirectionSupport::Vertical.supports(LightingDirection::Left));
        assert!(!DirectionSupport::Vertical.supports(LightingDirection::Right));
    }

    #[test]
    fn horizontal_support_accepts_left_and_right() {
        assert!(DirectionSupport::Horizontal.supports(LightingDirection::Left));
        assert!(DirectionSupport::Horizontal.supports(LightingDirection::Right));
    }

    #[test]
    fn horizontal_support_rejects_up_and_down() {
        assert!(!DirectionSupport::Horizontal.supports(LightingDirection::Up));
        assert!(!DirectionSupport::Horizontal.supports(LightingDirection::Down));
    }

    #[test]
    fn unsupported_rejects_all_directions() {
        assert!(!DirectionSupport::Unsupported.supports(LightingDirection::Up));
        assert!(!DirectionSupport::Unsupported.supports(LightingDirection::Down));
        assert!(!DirectionSupport::Unsupported.supports(LightingDirection::Left));
        assert!(!DirectionSupport::Unsupported.supports(LightingDirection::Right));
    }
}
