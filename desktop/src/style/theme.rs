/**************************************************************************************************
 * @file theme.rs
 * @authors Lucien
 * @brief
 * @n the app module provides the main application structure and logic.
 * @n It manages the application state, including the current page, sidebar mode,
 * @n body and footer pages, and window size.
 * @n It also handles user interactions and updates the view accordingly.
 * 
 * @version 0.1.0
 * @date 2025-06-24
 * 
 * @copyright
 * @n Copyright (c) 2021 by Loyss Studio., Division All rights reserved.
 * @n http://www.loyss.cn
 * 
**************************************************************************************************/





/**************************************************************************************************
 * Import External Packages
**************************************************************************************************/
use serde::{Serialize, Deserialize};
use iced::{
    color, Color,
    application::{DefaultStyle, Appearance},
};


/**************************************************************************************************
 * Theme enum
**************************************************************************************************/
#[derive(Serialize, Deserialize, Copy, Clone, PartialEq, Debug, Default)]
pub enum Theme {
    #[default]
    Light,
    Dark,
    // Custom(ExtraStyles)
}


/**************************************************************************************************
 * Theme structure
**************************************************************************************************/
impl Theme {
    pub fn palette(&self) -> &Palette {
        match self {
            Theme::Dark => &Palette::DARK,
            Theme::Light => &Palette::LIGHT,
            // Theme::Custom(ExtraStyles) => {
            //     // 从配置文件中加载自定义主题
            //     Self::custom_theme(ExtraStyles)
            // }
        }
    }
}

/**************************************************************************************************
 * DefaultStyle trait
**************************************************************************************************/
impl DefaultStyle for Theme {
    fn default_style(&self) -> Appearance {
        let palette = self.palette();

        Appearance {
            background_color: palette.background_base_fill_color_active,
            text_color: palette.text_base_fill_active,
        }
    }
}


/**************************************************************************************************
 * Display trait
**************************************************************************************************/
impl std::fmt::Display for Theme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
      write!(f, "{:?}", self)
    }
}


/**************************************************************************************************
 * Color macro
**************************************************************************************************/
macro_rules! from_argb {
    ($hex:expr) => {{
        let hex = $hex as u32;

        let a = ((hex & 0xff000000) >> 24) as f32 / 255.0;
        let r = (hex & 0x00ff0000) >> 16;
        let g = (hex & 0x0000ff00) >> 8;
        let b = (hex & 0x000000ff);

        color!(r, g, b, a)
    }};
}


/**************************************************************************************************
 * Palette structure
**************************************************************************************************/
pub struct Palette {
    // 自定义颜色
    pub background_base_fill_color_active: Color,

    // 按钮
    pub button_base_fill_active: Color,
    pub button_base_fill_pressed: Color,
    pub button_base_fill_hovered: Color,
    pub button_base_fill_disabled: Color,

    pub button_alert_fill_active: Color,
    pub button_alert_fill_pressed: Color,
    pub button_alert_fill_hovered: Color,
    pub button_alert_fill_disabled: Color,

    pub button_base_border_active: Color,
    pub button_base_border_pressed: Color,
    pub button_base_border_hovered: Color,
    pub button_base_border_disabled: Color,

    // pub button_body_border_active: Color,
    // pub button_body_border_pressed: Color,
    // pub button_body_border_hovered: Color,
    // pub button_body_border_disabled: Color,

    pub button_alert_border_active: Color,
    pub button_alert_border_pressed: Color,
    pub button_alert_border_hovered: Color,
    pub button_alert_border_disabled: Color,

    // 文字
    pub text_base_fill_active: Color,
    pub text_base_fill_hovered: Color,
    pub text_base_fill_pressed: Color,
    pub text_base_fill_disabled: Color,
    
    pub text_alert_fill_active: Color,
    pub text_alert_fill_hovered: Color,
    pub text_alert_fill_pressed: Color,
    pub text_alert_fill_disabled: Color,

    pub card_base_fill_active: Color,
    pub card_alert_fill_active: Color,

    pub icon_base_fill_active: Color,
    pub icon_alert_fill_active: Color,


}

impl Palette {
    pub const DARK: Self = Self {
        background_base_fill_color_active: from_argb!(0xFF1A1A1A),

        button_base_fill_active: from_argb!(0xFF3A3A3A),
        button_base_fill_pressed: from_argb!(0xFF2C2C2C),
        button_base_fill_hovered: from_argb!(0xFF3A3A3A),
        button_base_fill_disabled: from_argb!(0xFF1A1A1A),

        button_alert_fill_active: from_argb!(0xFFE0E0E0),
        button_alert_fill_pressed: from_argb!(0xFFD0D0D0),
        button_alert_fill_hovered: from_argb!(0xFFC0C0C0),
        button_alert_fill_disabled: from_argb!(0xFFB0B0B0),

        button_base_border_active: from_argb!(0xFFB0B0B0),
        button_base_border_pressed: from_argb!(0xFFB0B0B0),
        button_base_border_hovered: from_argb!(0xFFB0B0B0),
        button_base_border_disabled: from_argb!(0xFFB0B0B0),

        button_alert_border_active: from_argb!(0xFFB00020),
        button_alert_border_pressed: from_argb!(0xFF9A0018),
        button_alert_border_hovered: from_argb!(0xFFB00020),
        button_alert_border_disabled: from_argb!(0xFF7A0010),

        text_base_fill_active: from_argb!(0x00000000),
        text_base_fill_hovered: from_argb!(0x00000000),
        text_base_fill_pressed: from_argb!(0x00000000),
        text_base_fill_disabled: from_argb!(0x00000000),

        text_alert_fill_active: from_argb!(0xFFFFFFFF),
        text_alert_fill_hovered: from_argb!(0xFFFFFFFF),
        text_alert_fill_pressed: from_argb!(0xFFFFFFFF),
        text_alert_fill_disabled: from_argb!(0xFFFFFFFF),

        card_base_fill_active: from_argb!(0xFF2A2A2A),
        card_alert_fill_active: from_argb!(0xFFB00020),

        icon_base_fill_active: from_argb!(0x00000000),
        icon_alert_fill_active: from_argb!(0xFFFFFFFF),
        _ => from_argb!(0xFFFFFFFF),
    };

    pub const LIGHT: Self = Self {
        background_base_fill_color_active: from_argb!(0xFFFFFFFF),

        button_base_fill_active: from_argb!(0xFF3A3A3A),
        button_base_fill_pressed: from_argb!(0xFF2C2C2C),
        button_base_fill_hovered: from_argb!(0xFF3A3A3A),
        button_base_fill_disabled: from_argb!(0xFF1A1A1A),

        button_alert_fill_active: from_argb!(0xFFE0E0E0),
        button_alert_fill_pressed: from_argb!(0xFFD0D0D0),
        button_alert_fill_hovered: from_argb!(0xFFC0C0C0),
        button_alert_fill_disabled: from_argb!(0xFFB0B0B0),

        button_base_border_active: from_argb!(0xFFB0B0B0),
        button_base_border_pressed: from_argb!(0xFFB0B0B0),
        button_base_border_hovered: from_argb!(0xFFB0B0B0),
        button_base_border_disabled: from_argb!(0xFFB0B0B0),

        button_alert_border_active: from_argb!(0xFFB00020),
        button_alert_border_pressed: from_argb!(0xFF9A0018),
        button_alert_border_hovered: from_argb!(0xFFB00020),
        button_alert_border_disabled: from_argb!(0xFF7A0010),

        text_base_fill_active: from_argb!(0x00000000),
        text_base_fill_hovered: from_argb!(0x00000000),
        text_base_fill_pressed: from_argb!(0x00000000),
        text_base_fill_disabled: from_argb!(0x00000000),

        text_alert_fill_active: from_argb!(0xFFFFFFFF),
        text_alert_fill_hovered: from_argb!(0xFFFFFFFF),
        text_alert_fill_pressed: from_argb!(0xFFFFFFFF),
        text_alert_fill_disabled: from_argb!(0xFFFFFFFF),

        card_base_fill_active: from_argb!(0xFF2A2A2A),
        card_alert_fill_active: from_argb!(0xFFB00020),

        icon_base_fill_active: from_argb!(0x00000000),

        _ => from_argb!(0xFFFFFFFF),
    };
}
